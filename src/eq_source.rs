//! Источник сэмплов с эффектами: оборачивает rodio `Source`, собирает сэмплы
//! в кадры и прогоняет их через цепочку DSP.

use crate::dsp::FxChain;
use rodio::source::{SeekError, Source};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Общие для UI и потока настройки эффектов.
pub type SharedFx = Arc<Mutex<FxChain>>;

pub struct FxSource<S> {
    inner: S,
    fx: SharedFx,
    channels: u16,
    sample_rate: u32,
    frame: Vec<f64>,
    pending: Vec<i16>,
}

impl<S> FxSource<S> {
    pub fn new(inner: S, fx: SharedFx, channels: u16, sample_rate: u32) -> Self {
        let channels = channels.max(1);
        Self {
            inner,
            fx,
            channels,
            sample_rate,
            frame: vec![0.0; channels as usize],
            pending: Vec::new(),
        }
    }
}

impl<S> Iterator for FxSource<S>
where
    S: Source<Item = i16>,
{
    type Item = i16;

    fn next(&mut self) -> Option<i16> {
        if let Some(sample) = self.pending.pop() {
            return Some(sample);
        }
        // Собираем полный кадр, чтобы реверб работал по каналам.
        for slot in self.frame.iter_mut() {
            let sample = self.inner.next()?;
            *slot = sample as f64 / i16::MAX as f64;
        }
        {
            let mut fx = match self.fx.lock() {
                Ok(fx) => fx,
                Err(poisoned) => poisoned.into_inner(),
            };
            fx.process_frame(&mut self.frame);
        }
        // pending читается с конца — кладём в обратном порядке.
        self.pending.clear();
        for value in self.frame.iter().rev() {
            let clamped = (value.clamp(-1.0, 1.0) * i16::MAX as f64).round() as i16;
            self.pending.push(clamped);
        }
        self.pending.pop()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

impl<S> Source for FxSource<S>
where
    S: Source<Item = i16>,
{
    fn current_frame_len(&self) -> Option<usize> {
        self.inner.current_frame_len()
    }

    fn channels(&self) -> u16 {
        self.channels
    }

    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }

    /// Обязательно пробрасываем перемотку в исходный поток,
    /// иначе rodio считает источник неперематываемым (ползунок и клики по тексту перестают работать).
    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        self.pending.clear();
        self.inner.try_seek(pos)
    }
}
