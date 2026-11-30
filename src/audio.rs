use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::dsp::{preset_gains, EqPreset, FxChain};
use crate::eq_source::FxSource;

pub struct Player {
    stream: Option<OutputStream>,
    handle: Option<OutputStreamHandle>,
    sink: Option<Sink>,
    /// Имя устройства, к которому привязан текущий поток. Если система
    /// переключила вывод (вынули наушники), имя изменится и поток пересоздаётся.
    device_name: Option<String>,
    pub current_id: Option<i64>,
    pub duration_ms: i64,
    pub volume: f32,
    pub speed: f32,
    pub error: Option<String>,
    pub eq_preset: EqPreset,
    pub eq_bands: Vec<i32>,
    pub bass_enabled: bool,
    pub bass_strength: i32,
    pub reverb_enabled: bool,
    pub reverb_room: i32,
    pub reverb_damp: i32,
    pub reverb_wet: i32,
    fx: Arc<Mutex<FxChain>>,
}


/// Имя текущего устройства вывода по умолчанию, если система его сообщает.
fn default_device_name() -> Option<String> {
    use cpal::traits::{DeviceTrait, HostTrait};
    let host = cpal::default_host();
    host.default_output_device()
        .and_then(|device| device.name().ok())
}

impl Player {
    pub fn new(volume: f32, speed: f32) -> Self {
        Self {
            stream: None,
            handle: None,
            sink: None,
            device_name: None,
            current_id: None,
            duration_ms: 0,
            volume: volume.clamp(0.0, 1.0),
            speed: speed.clamp(0.5, 1.5),
            error: None,
            eq_preset: EqPreset::Flat,
            eq_bands: vec![0; crate::dsp::BAND_CENTERS.len()],
            bass_enabled: false,
            bass_strength: 0,
            reverb_enabled: false,
            reverb_room: 70,
            reverb_damp: 40,
            reverb_wet: 30,
            fx: Arc::new(Mutex::new(FxChain::new(44_100, 2))),
        }
    }

    /// Текущие усиления полос (мБ). Эквалайзер включён всегда.
    pub fn eq_gains(&self) -> Vec<i32> {
        if self.eq_preset == EqPreset::Custom {
            let mut bands = self.eq_bands.clone();
            bands.resize(crate::dsp::BAND_CENTERS.len(), 0);
            bands
        } else {
            preset_gains(self.eq_preset, self.speed)
        }
    }

    /// Пересчитывает все эффекты в цепочке по текущим настройкам.
    fn apply_fx(&self) {
        if let Ok(mut chain) = self.fx.lock() {
            chain.set_eq_gains(self.eq_gains());
            chain.set_bass(self.bass_enabled, self.bass_strength);
            chain.set_reverb(
                self.reverb_enabled,
                self.reverb_room,
                self.reverb_damp,
                self.reverb_wet,
            );
        }
    }

    pub fn set_eq_preset(&mut self, preset: EqPreset) {
        self.eq_preset = preset;
        self.apply_fx();
    }

    pub fn set_eq_band(&mut self, index: usize, level_mb: i32) {
        if index >= crate::dsp::BAND_CENTERS.len() {
            return;
        }
        self.eq_bands.resize(crate::dsp::BAND_CENTERS.len(), 0);
        self.eq_bands[index] = level_mb.clamp(crate::dsp::MIN_MB, crate::dsp::MAX_MB);
        // Ручная правка полосы переводит эквалайзер в режим «свой».
        self.eq_preset = EqPreset::Custom;
        self.apply_fx();
    }

    pub fn set_bass(&mut self, enabled: bool, strength: i32) {
        self.bass_enabled = enabled;
        self.bass_strength = strength.clamp(0, 1000);
        self.apply_fx();
    }

    pub fn set_reverb(&mut self, enabled: bool, room: i32, damp: i32, wet: i32) {
        self.reverb_enabled = enabled;
        self.reverb_room = room.clamp(0, 100);
        self.reverb_damp = damp.clamp(0, 100);
        self.reverb_wet = wet.clamp(0, 100);
        self.apply_fx();
    }

    fn ensure_stream(&mut self) -> bool {
        if self.handle.is_some() {
            return true;
        }
        match OutputStream::try_default() {
            Ok((stream, handle)) => {
                self.stream = Some(stream);
                self.handle = Some(handle);
                self.device_name = default_device_name();
                true
            }
            Err(err) => {
                self.error = Some(format!("Аудиоустройство недоступно: {err}"));
                false
            }
        }
    }

    /// Пересоздаёт поток, если система переключила устройство вывода
    /// (например, вынули наушники). Возвращает true, если поток сменился.
    fn refresh_stream_if_device_changed(&mut self) -> bool {
        let Some(current) = self.device_name.clone() else {
            return false;
        };
        let Some(current_device) = default_device_name() else {
            return false;
        };
        if current == current_device {
            return false;
        }
        // Устройство сменилось — старый поток привязан к исчезнувшему
        // устройству и больше не звучит. Пересоздаём его.
        self.stream = None;
        self.handle = None;
        self.sink = None;
        self.device_name = None;
        true
    }

    /// Проверка смены устройства без воспроизведения: возвращает позицию,
    /// которую надо сохранить, если поток сброшен (иначе он обнулится).
    pub fn check_device(&mut self) -> Option<i64> {
        let position = self.position_ms();
        if self.refresh_stream_if_device_changed() {
            Some(position)
        } else {
            None
        }
    }

    /// Перезапускает воспроизведение текущего трека на новом устройстве,
    /// сохраняя позицию и состояние паузы. Вызывается, когда система
    /// переключила вывод (вынули наушники, сменили устройство в настройках).
    pub fn recover_output(&mut self, path: &str, position: i64) -> bool {
        let Some(track_id) = self.current_id else {
            return false;
        };
        let duration = self.duration_ms;
        let was_paused = self
            .sink
            .as_ref()
            .map(|sink| sink.is_paused())
            .unwrap_or(false);
        // Поток уже сброшен проверкой устройства — создаём заново.
        if !self.play(path, track_id, duration, position) {
            return false;
        }
        if was_paused {
            self.pause();
        }
        true
    }

    pub fn play(&mut self, path: &str, track_id: i64, duration_ms: i64, start_ms: i64) -> bool {
        if !self.ensure_stream() {
            return false;
        }
        let file_path = Path::new(path);
        let extension = file_path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let source: Box<dyn Source<Item = i16> + Send> =
            if matches!(extension.as_str(), "mp4" | "m4a" | "m4b" | "aac" | "m4v") {
                match crate::source::SymphoniaSource::open(file_path) {
                    Ok(source) => Box::new(source),
                    Err(err) => {
                        self.error = Some(err);
                        return false;
                    }
                }
            } else {
                let file = match File::open(file_path) {
                    Ok(file) => file,
                    Err(err) => {
                        self.error = Some(format!("Файл не найден: {err}"));
                        return false;
                    }
                };
                match Decoder::new(BufReader::new(file)) {
                    Ok(decoder) => Box::new(decoder),
                    Err(err) => {
                        self.error = Some(format!("Не удалось открыть трек: {err}"));
                        return false;
                    }
                }
            };
        let handle = match self.handle.as_ref() {
            Some(handle) => handle,
            None => return false,
        };
        let sink = match Sink::try_new(handle) {
            Ok(sink) => sink,
            Err(err) => {
                self.error = Some(format!("Не удалось создать поток: {err}"));
                return false;
            }
        };
        sink.set_volume(self.volume);
        sink.set_speed(self.speed);
        let channels = source.channels();
        let sample_rate = source.sample_rate();
        if let Ok(mut chain) = self.fx.lock() {
            *chain = FxChain::new(sample_rate, channels);
        }
        self.apply_fx();
        let source = FxSource::new(source, Arc::clone(&self.fx), channels, sample_rate);
        sink.append(source);
        if start_ms > 0 {
            let _ = sink.try_seek(Duration::from_millis(start_ms as u64));
        }
        sink.play();
        self.sink = Some(sink);
        self.current_id = Some(track_id);
        self.duration_ms = duration_ms;
        self.error = None;
        true
    }

    pub fn set_current(&mut self, id: Option<i64>, duration_ms: i64) {
        self.current_id = id;
        self.duration_ms = duration_ms;
    }

    pub fn toggle(&mut self) {
        if let Some(sink) = &self.sink {
            if sink.is_paused() {
                sink.play();
            } else {
                sink.pause();
            }
        }
    }

    pub fn pause(&self) {
        if let Some(sink) = &self.sink {
            sink.pause();
        }
    }

    pub fn resume(&self) {
        if let Some(sink) = &self.sink {
            sink.play();
        }
    }

    pub fn is_playing(&self) -> bool {
        self.sink
            .as_ref()
            .map(|s| !s.is_paused() && !s.empty())
            .unwrap_or(false)
    }

    pub fn is_empty(&self) -> bool {
        self.sink.as_ref().map(Sink::empty).unwrap_or(true)
    }

    pub fn stop(&mut self) {
        if let Some(sink) = &self.sink {
            sink.stop();
        }
        self.sink = None;
        self.current_id = None;
        self.duration_ms = 0;
    }

    pub fn position_ms(&self) -> i64 {
        let Some(sink) = &self.sink else {
            return 0;
        };
        let pos = sink.get_pos().as_secs_f64() * 1000.0;
        let pos = pos as i64;
        if self.duration_ms > 0 {
            pos.min(self.duration_ms)
        } else {
            pos
        }
    }

    pub fn seek_ms(&self, position_ms: i64) {
        if let Some(sink) = &self.sink {
            let _ = sink.try_seek(Duration::from_millis(position_ms.max(0) as u64));
            // После прыжка сбрасываем состояние фильтров, чтобы не тянуть хвост реверба.
            if let Ok(mut fx) = self.fx.lock() {
                fx.flush_state();
            }
        }
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
        if let Some(sink) = &self.sink {
            sink.set_volume(self.volume);
        }
    }

    pub fn set_speed(&mut self, speed: f32) {
        self.speed = speed.clamp(0.5, 1.5);
        if let Some(sink) = &self.sink {
            sink.set_speed(self.speed);
        }
        // Пресеты следуют за скоростью — кривая сдвигается вместе с тоном.
        if self.eq_preset != EqPreset::Custom {
            self.apply_fx();
        }
    }
}
