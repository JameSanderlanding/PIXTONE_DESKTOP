//! Декодер для форматов, которые ломает rodio 0.19: MP4/M4A/AAC.
//! Причина — `ReadSeekSource::byte_len()` возвращает `None`, а MP4-демуксер
//! symphonia требует известную длину файла и паникует с SeekError.
//! Здесь файл оборачивается в собственный `MediaSource` с реальной длиной.

use rodio::source::{SeekError, Source};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::time::Duration;
use symphonia::core::audio::{SampleBuffer, SignalSpec};
use symphonia::core::codecs::{Decoder, DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error as SymError;
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo};
use symphonia::core::io::{MediaSource, MediaSourceStream};
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

const MAX_DECODE_RETRIES: usize = 3;

struct FileSource {
    file: File,
    len: u64,
}

impl Read for FileSource {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.file.read(buf)
    }
}

impl Seek for FileSource {
    fn seek(&mut self, pos: SeekFrom) -> std::io::Result<u64> {
        self.file.seek(pos)
    }
}

impl MediaSource for FileSource {
    fn is_seekable(&self) -> bool {
        true
    }

    fn byte_len(&self) -> Option<u64> {
        Some(self.len)
    }
}

pub struct SymphoniaSource {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn Decoder>,
    track_id: u32,
    spec: SignalSpec,
    buffer: SampleBuffer<i16>,
    offset: usize,
    total: Option<Duration>,
}

impl SymphoniaSource {
    pub fn open(path: &Path) -> Result<Self, String> {
        let file = File::open(path).map_err(|e| format!("Файл не найден: {e}"))?;
        let len = file.metadata().map(|m| m.len()).unwrap_or(0);
        let mss = MediaSourceStream::new(
            Box::new(FileSource { file, len }) as Box<dyn MediaSource>,
            Default::default(),
        );
        let mut hint = Hint::new();
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            hint.with_extension(ext);
        }
        let probed = symphonia::default::get_probe()
            .format(
                &hint,
                mss,
                &FormatOptions {
                    enable_gapless: true,
                    ..Default::default()
                },
                &MetadataOptions::default(),
            )
            .map_err(|e| format!("Не удалось открыть трек: {e}"))?;
        let mut format = probed.format;
        let track_id = format
            .tracks()
            .iter()
            .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
            .map(|t| t.id)
            .ok_or_else(|| "Не удалось открыть трек: нет аудиодорожки".to_string())?;
        let track = format
            .tracks()
            .iter()
            .find(|t| t.id == track_id)
            .ok_or_else(|| "Не удалось открыть трек: нет аудиодорожки".to_string())?;
        let mut decoder = symphonia::default::get_codecs()
            .make(&track.codec_params, &DecoderOptions::default())
            .map_err(|e| format!("Не удалось открыть трек: {e}"))?;
        let total = track
            .codec_params
            .n_frames
            .zip(track.codec_params.sample_rate)
            .and_then(|(frames, rate)| {
                if rate == 0 {
                    None
                } else {
                    Some(Duration::from_millis(
                        frames.saturating_mul(1000) / rate as u64,
                    ))
                }
            });

        let mut decode_errors = 0;
        let decoded = loop {
            let packet = match format.next_packet() {
                Ok(packet) => packet,
                Err(e) => return Err(format!("Не удалось прочитать трек: {e}")),
            };
            if packet.track_id() != track_id {
                continue;
            }
            match decoder.decode(&packet) {
                Ok(decoded) => break decoded,
                Err(SymError::DecodeError(_)) => {
                    decode_errors += 1;
                    if decode_errors > MAX_DECODE_RETRIES {
                        return Err("Не удалось декодировать трек".to_string());
                    }
                }
                Err(e) => return Err(format!("Не удалось декодировать трек: {e}")),
            }
        };

        let spec = *decoded.spec();
        let buffer = make_buffer(decoded, &spec);
        Ok(Self {
            format,
            decoder,
            track_id,
            spec,
            buffer,
            offset: 0,
            total,
        })
    }

    fn refill(&mut self) {
        let mut decode_errors = 0;
        loop {
            let packet = match self.format.next_packet() {
                Ok(packet) => packet,
                Err(_) => {
                    self.buffer = SampleBuffer::<i16>::new(0, self.spec);
                    self.offset = 0;
                    return;
                }
            };
            if packet.track_id() != self.track_id {
                continue;
            }
            match self.decoder.decode(&packet) {
                Ok(decoded) => {
                    self.spec = *decoded.spec();
                    self.buffer = make_buffer(decoded, &self.spec);
                    self.offset = 0;
                    return;
                }
                Err(SymError::DecodeError(_)) => {
                    decode_errors += 1;
                    if decode_errors > MAX_DECODE_RETRIES {
                        self.buffer = SampleBuffer::<i16>::new(0, self.spec);
                        self.offset = 0;
                        return;
                    }
                }
                Err(_) => {
                    self.buffer = SampleBuffer::<i16>::new(0, self.spec);
                    self.offset = 0;
                    return;
                }
            }
        }
    }

    fn refine_position(
        &mut self,
        seeked: symphonia::core::formats::SeekedTo,
    ) -> Result<(), SeekError> {
        let mut samples_to_pass = seeked.required_ts.saturating_sub(seeked.actual_ts);
        let packet = loop {
            let candidate = self
                .format
                .next_packet()
                .map_err(|e| SeekError::Other(Box::new(SeekDetail(format!("{e:?}")))))?;
            if candidate.track_id() != self.track_id {
                continue;
            }
            if candidate.dur() > samples_to_pass {
                break candidate;
            }
            samples_to_pass -= candidate.dur();
        };
        let mut decoded = self.decoder.decode(&packet);
        for _ in 0..MAX_DECODE_RETRIES {
            if decoded.is_err() {
                let packet = self
                    .format
                    .next_packet()
                    .map_err(|e| SeekError::Other(Box::new(SeekDetail(format!("{e:?}")))))?;
                decoded = self.decoder.decode(&packet);
            }
        }
        let decoded =
            decoded.map_err(|e| SeekError::Other(Box::new(SeekDetail(format!("{e:?}")))))?;
        self.spec = *decoded.spec();
        self.buffer = make_buffer(decoded, &self.spec);
        self.offset = samples_to_pass as usize * self.channels() as usize;
        Ok(())
    }
}

fn make_buffer(
    decoded: symphonia::core::audio::AudioBufferRef,
    spec: &SignalSpec,
) -> SampleBuffer<i16> {
    let duration = symphonia::core::units::Duration::from(decoded.capacity() as u64);
    let mut buffer = SampleBuffer::<i16>::new(duration, *spec);
    buffer.copy_interleaved_ref(decoded);
    buffer
}

#[derive(Debug)]
struct SeekDetail(String);

impl std::fmt::Display for SeekDetail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SeekDetail {}

impl Iterator for SymphoniaSource {
    type Item = i16;

    fn next(&mut self) -> Option<i16> {
        if self.offset >= self.buffer.samples().len() {
            self.refill();
            if self.buffer.samples().is_empty() {
                return None;
            }
        }
        let value = self.buffer.samples()[self.offset];
        self.offset += 1;
        Some(value)
    }
}

impl Source for SymphoniaSource {
    fn current_frame_len(&self) -> Option<usize> {
        Some(self.buffer.samples().len())
    }

    fn channels(&self) -> u16 {
        self.spec.channels.count() as u16
    }

    fn sample_rate(&self) -> u32 {
        self.spec.rate
    }

    fn total_duration(&self) -> Option<Duration> {
        self.total
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        let time = pos.as_secs_f64().into();
        let seeked = self
            .format
            .seek(
                SeekMode::Accurate,
                SeekTo::Time {
                    time,
                    track_id: None,
                },
            )
            .map_err(|e| SeekError::Other(Box::new(SeekDetail(format!("{e:?}")))))?;
        self.decoder.reset();
        self.refine_position(seeked)
    }
}
