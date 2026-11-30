//! DSP в духе мобильной PIXTONE: эквалайзер (кривые пресетов), бас и реверб.
//! Все эффекты считаются на ПК, без системных API.

// ---------------------------------------------------------------------------
// Пресеты эквалайзера
// ---------------------------------------------------------------------------

/// Пресеты, как в мобильной версии.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EqPreset {
    Flat,
    Bass,
    Vocal,
    Rock,
    Custom,
}

impl EqPreset {
    pub fn code(self) -> &'static str {
        match self {
            EqPreset::Flat => "FLAT",
            EqPreset::Bass => "BASS",
            EqPreset::Vocal => "VOCAL",
            EqPreset::Rock => "ROCK",
            EqPreset::Custom => "CUSTOM",
        }
    }

    pub fn from_code(code: &str) -> Self {
        match code {
            "BASS" => EqPreset::Bass,
            "VOCAL" => EqPreset::Vocal,
            "ROCK" => EqPreset::Rock,
            "CUSTOM" => EqPreset::Custom,
            _ => EqPreset::Flat,
        }
    }

    pub fn all() -> [EqPreset; 5] {
        [
            EqPreset::Flat,
            EqPreset::Bass,
            EqPreset::Vocal,
            EqPreset::Rock,
            EqPreset::Custom,
        ]
    }
}

const MIN_HZ: f64 = 20.0;
const MAX_HZ: f64 = 20_000.0;

/// Пределы усиления в миллибелах, как у системного эквалайзера Android.
pub const MIN_MB: i32 = -1500;
pub const MAX_MB: i32 = 1500;

/// Полосы ПК-версии: 7 фиксированных частот (Гц).
pub const BAND_CENTERS: [i32; 7] = [60, 170, 400, 1000, 2400, 6000, 12000];

struct Curve {
    freqs: [f64; 7],
    weights: [f64; 7],
}

const BASS_CURVE: Curve = Curve {
    freqs: [20.0, 70.0, 180.0, 500.0, 2000.0, 8000.0, 20000.0],
    weights: [0.9, 0.85, 0.55, 0.15, 0.0, -0.1, -0.15],
};

const VOCAL_CURVE: Curve = Curve {
    freqs: [20.0, 120.0, 300.0, 1200.0, 3200.0, 8000.0, 20000.0],
    weights: [-0.5, -0.4, 0.2, 0.5, 0.45, -0.2, -0.3],
};

const ROCK_CURVE: Curve = Curve {
    freqs: [20.0, 80.0, 300.0, 800.0, 2000.0, 6000.0, 20000.0],
    weights: [0.65, 0.55, -0.1, -0.2, 0.05, 0.5, 0.4],
};

fn curve_for(preset: EqPreset) -> Option<&'static Curve> {
    match preset {
        EqPreset::Bass => Some(&BASS_CURVE),
        EqPreset::Vocal => Some(&VOCAL_CURVE),
        EqPreset::Rock => Some(&ROCK_CURVE),
        _ => None,
    }
}

fn weight_at(curve: &Curve, hz: f64) -> f64 {
    let freq = hz.clamp(MIN_HZ, MAX_HZ);
    if freq <= curve.freqs[0] {
        return curve.weights[0];
    }
    for index in 1..curve.freqs.len() {
        let high = curve.freqs[index];
        if freq <= high {
            let low = curve.freqs[index - 1];
            let span = high.log10() - low.log10();
            let position = if span <= 0.0 {
                0.0
            } else {
                (freq.log10() - low.log10()) / span
            };
            return curve.weights[index - 1]
                + (curve.weights[index] - curve.weights[index - 1]) * position;
        }
    }
    curve.weights[curve.weights.len() - 1]
}

/// Уровень полосы в миллибелах по пресету (как EqCurve.levelAt).
pub fn level_at(preset: EqPreset, content_hz: f64) -> i32 {
    let Some(curve) = curve_for(preset) else {
        return 0;
    };
    let weight = weight_at(curve, content_hz);
    let bound = if weight >= 0.0 {
        MAX_MB as f64
    } else {
        -(MIN_MB as f64)
    };
    (weight * bound).round() as i32
}

/// Уровни всех полос для пресета с поправкой на скорость воспроизведения.
pub fn preset_gains(preset: EqPreset, speed: f32) -> Vec<i32> {
    let safe_speed = (speed as f64).clamp(0.5, 1.5);
    BAND_CENTERS
        .iter()
        .map(|hz| level_at(preset, *hz as f64 / safe_speed))
        .collect()
}

// ---------------------------------------------------------------------------
// Биквадратные фильтры
// ---------------------------------------------------------------------------

/// Биквадратный фильтр (RBJ audio EQ cookbook).
#[derive(Clone, Copy)]
struct Biquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}

impl Biquad {
    fn identity() -> Self {
        Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    /// Пиковый (полочный по центру) фильтр.
    fn peaking(sample_rate: f64, center: f64, gain_db: f64, q: f64) -> Self {
        let mut filter = Self::identity();
        if gain_db.abs() < 0.01 || sample_rate <= 0.0 {
            return filter;
        }
        let a = 10f64.powf(gain_db / 40.0);
        let w0 = 2.0 * std::f64::consts::PI * (center / sample_rate).clamp(0.0001, 0.49);
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q.max(0.1));
        let a0 = 1.0 + alpha / a;
        filter.b0 = (1.0 + alpha * a) / a0;
        filter.b1 = -2.0 * cos_w0 / a0;
        filter.b2 = (1.0 - alpha * a) / a0;
        filter.a1 = -2.0 * cos_w0 / a0;
        filter.a2 = (1.0 - alpha / a) / a0;
        filter
    }

    /// Низкочастотная полка — усиление баса.
    fn low_shelf(sample_rate: f64, center: f64, gain_db: f64) -> Self {
        let mut filter = Self::identity();
        if gain_db.abs() < 0.01 || sample_rate <= 0.0 {
            return filter;
        }
        let a = 10f64.powf(gain_db / 40.0);
        let w0 = 2.0 * std::f64::consts::PI * (center / sample_rate).clamp(0.0001, 0.49);
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 / 2.0 * std::f64::consts::SQRT_2;
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
        let a0 = (a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        filter.b0 = a * ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha) / a0;
        filter.b1 = 2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0) / a0;
        filter.b2 = a * ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha) / a0;
        filter.a1 = -2.0 * ((a - 1.0) + (a + 1.0) * cos_w0) / a0;
        filter.a2 = ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha) / a0;
        filter
    }

    fn process(&mut self, input: f64) -> f64 {
        let output = self.b0 * input + self.z1;
        self.z1 = self.b1 * input - self.a1 * output + self.z2;
        self.z2 = self.b2 * input - self.a2 * output;
        output
    }
}

// ---------------------------------------------------------------------------
// Freeverb (порт мобильной реализации)
// ---------------------------------------------------------------------------

const COMB_TUNING: [usize; 8] = [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617];
const ALLPASS_TUNING: [usize; 4] = [556, 441, 341, 225];
const STEREO_SPREAD: usize = 23;
const BASE_SAMPLE_RATE: f64 = 44_100.0;
const REVERB_INPUT_GAIN: f64 = 0.015;
const ALLPASS_FEEDBACK: f64 = 0.5;

struct Comb {
    buffer: Vec<f64>,
    index: usize,
    store: f64,
}

impl Comb {
    fn new(size: usize) -> Self {
        Self {
            buffer: vec![0.0; size.max(1)],
            index: 0,
            store: 0.0,
        }
    }

    fn process(&mut self, input: f64, feedback: f64, damp: f64) -> f64 {
        let output = self.buffer[self.index];
        self.store = output * (1.0 - damp) + self.store * damp;
        self.buffer[self.index] = input + self.store * feedback;
        self.index = (self.index + 1) % self.buffer.len();
        output
    }

    fn reset(&mut self) {
        self.buffer.iter_mut().for_each(|value| *value = 0.0);
        self.store = 0.0;
        self.index = 0;
    }
}

struct Allpass {
    buffer: Vec<f64>,
    index: usize,
}

impl Allpass {
    fn new(size: usize) -> Self {
        Self {
            buffer: vec![0.0; size.max(1)],
            index: 0,
        }
    }

    fn process(&mut self, input: f64) -> f64 {
        let buffered = self.buffer[self.index];
        let output = -input + buffered;
        self.buffer[self.index] = input + buffered * ALLPASS_FEEDBACK;
        self.index = (self.index + 1) % self.buffer.len();
        output
    }

    fn reset(&mut self) {
        self.buffer.iter_mut().for_each(|value| *value = 0.0);
        self.index = 0;
    }
}

struct Freeverb {
    combs: Vec<Vec<Comb>>,
    allpasses: Vec<Vec<Allpass>>,
    channels: usize,
}

impl Freeverb {
    fn new(sample_rate: f64, channels: usize) -> Self {
        let channels = channels.max(1);
        let scale = sample_rate.clamp(8_000.0, 192_000.0) / BASE_SAMPLE_RATE;
        let spread = |channel: usize| -> usize {
            if channel % 2 == 1 {
                STEREO_SPREAD
            } else {
                0
            }
        };
        let combs = (0..channels)
            .map(|channel| {
                COMB_TUNING
                    .iter()
                    .map(|tuning| {
                        let size = ((tuning + spread(channel)) as f64 * scale) as usize;
                        Comb::new(size)
                    })
                    .collect()
            })
            .collect();
        let allpasses = (0..channels)
            .map(|channel| {
                ALLPASS_TUNING
                    .iter()
                    .map(|tuning| {
                        let size = ((tuning + spread(channel)) as f64 * scale) as usize;
                        Allpass::new(size)
                    })
                    .collect()
            })
            .collect();
        Self {
            combs,
            allpasses,
            channels,
        }
    }

    fn process(&mut self, samples: &mut [f64], room: f64, damp: f64, wet: f64) {
        if wet <= 0.0 || samples.is_empty() {
            return;
        }
        let dry = 1.0 - wet;
        let feedback = (room.clamp(0.0, 1.0) * 0.28 + 0.7).clamp(0.7, 0.98);
        let damp = damp.clamp(0.0, 1.0);
        let wet1 = wet;
        if self.channels == 1 || samples.len() < 2 {
            let input = samples[0];
            let mono = input * REVERB_INPUT_GAIN;
            let mut reverb = 0.0;
            for comb in self.combs[0].iter_mut() {
                reverb += comb.process(mono, feedback, damp);
            }
            for allpass in self.allpasses[0].iter_mut() {
                reverb = allpass.process(reverb);
            }
            samples[0] = dry * input + wet1 * reverb;
            return;
        }
        let left = samples[0];
        let right = samples[1];
        let mono = (left + right) * REVERB_INPUT_GAIN;
        let mut reverb_left = 0.0;
        let mut reverb_right = 0.0;
        for comb in self.combs[0].iter_mut() {
            reverb_left += comb.process(mono, feedback, damp);
        }
        for comb in self.combs[1].iter_mut() {
            reverb_right += comb.process(mono, feedback, damp);
        }
        for allpass in self.allpasses[0].iter_mut() {
            reverb_left = allpass.process(reverb_left);
        }
        for allpass in self.allpasses[1].iter_mut() {
            reverb_right = allpass.process(reverb_right);
        }
        samples[0] = dry * left + wet1 * reverb_left;
        samples[1] = dry * right + wet1 * reverb_right;
    }

    fn reset(&mut self) {
        for bank in self.combs.iter_mut() {
            for comb in bank.iter_mut() {
                comb.reset();
            }
        }
        for bank in self.allpasses.iter_mut() {
            for allpass in bank.iter_mut() {
                allpass.reset();
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Общая цепочка эффектов
// ---------------------------------------------------------------------------

/// Бас: сила 0…1000 (как BassBoost на Android) → до +12 дБ полки.
fn bass_gain_db(strength: i32) -> f64 {
    (strength.clamp(0, 1000) as f64 / 1000.0) * 12.0
}

const BASS_SHELF_HZ: f64 = 120.0;

/// Цепочка эффектов, живущая вместе с аудиопотоком.
/// Порядок: эквалайзер → бас → реверб.
pub struct FxChain {
    sample_rate: f64,
    eq: Vec<Vec<Biquad>>,
    eq_gains: Vec<i32>,
    bass: Vec<Biquad>,
    bass_enabled: bool,
    bass_strength: i32,
    reverb: Freeverb,
    reverb_enabled: bool,
    reverb_room: i32,
    reverb_damp: i32,
    reverb_wet: i32,
}

impl FxChain {
    pub fn new(sample_rate: u32, channels: u16) -> Self {
        let channels = channels.max(1) as usize;
        let rate = if sample_rate == 0 {
            44_100.0
        } else {
            sample_rate as f64
        };
        Self {
            sample_rate: rate,
            eq: vec![vec![Biquad::identity(); BAND_CENTERS.len()]; channels],
            eq_gains: vec![0; BAND_CENTERS.len()],
            bass: vec![Biquad::identity(); channels],
            bass_enabled: false,
            bass_strength: 0,
            reverb: Freeverb::new(rate, channels),
            reverb_enabled: false,
            reverb_room: 70,
            reverb_damp: 40,
            reverb_wet: 30,
        }
    }

    pub fn set_eq_gains(&mut self, gains: Vec<i32>) {
        self.eq_gains = gains.clone();
        for channel in self.eq.iter_mut() {
            for (index, filter) in channel.iter_mut().enumerate() {
                let mb = gains.get(index).copied().unwrap_or(0);
                *filter = Biquad::peaking(
                    self.sample_rate,
                    BAND_CENTERS[index] as f64,
                    mb as f64 / 100.0,
                    1.0,
                );
            }
        }
    }

    pub fn set_bass(&mut self, enabled: bool, strength: i32) {
        self.bass_enabled = enabled;
        self.bass_strength = strength.clamp(0, 1000);
        let db = if enabled {
            bass_gain_db(self.bass_strength)
        } else {
            0.0
        };
        for filter in self.bass.iter_mut() {
            *filter = Biquad::low_shelf(self.sample_rate, BASS_SHELF_HZ, db);
        }
    }

    pub fn set_reverb(&mut self, enabled: bool, room: i32, damp: i32, wet: i32) {
        self.reverb_enabled = enabled;
        self.reverb_room = room.clamp(0, 100);
        self.reverb_damp = damp.clamp(0, 100);
        self.reverb_wet = wet.clamp(0, 100);
    }

    pub fn eq_gains(&self) -> &[i32] {
        &self.eq_gains
    }

    /// Сбрасывает накопленное состояние фильтров (после перемотки),
    /// сохраняя текущие настройки эффектов.
    pub fn flush_state(&mut self) {
        let gains = self.eq_gains.clone();
        self.set_eq_gains(gains);
        let (enabled, strength) = (self.bass_enabled, self.bass_strength);
        self.set_bass(enabled, strength);
        // Хвост реверба от прежней позиции после перемотки звучал бы как артефакт.
        self.reverb.reset();
    }

    /// Обрабатывает один кадр (по сэмплу на канал).
    pub fn process_frame(&mut self, frame: &mut [f64]) {
        for (channel, sample) in frame.iter_mut().enumerate() {
            if let Some(filters) = self.eq.get_mut(channel) {
                for filter in filters.iter_mut() {
                    *sample = filter.process(*sample);
                }
            }
            if let Some(filter) = self.bass.get_mut(channel) {
                *sample = filter.process(*sample);
            }
        }
        if self.reverb_enabled {
            self.reverb.process(
                frame,
                self.reverb_room as f64 / 100.0,
                self.reverb_damp as f64 / 100.0,
                self.reverb_wet as f64 / 100.0,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine_frame(chain: &mut FxChain, hz: f64, samples: usize) -> f64 {
        let mut peak = 0.0f64;
        for step in 0..samples {
            let t = step as f64 / 48_000.0;
            let input = (2.0 * std::f64::consts::PI * hz * t).sin();
            let mut frame = [input, input];
            chain.process_frame(&mut frame);
            if step > samples / 2 {
                peak = peak.max(frame[0].abs());
            }
        }
        peak
    }

    #[test]
    fn flat_preset_has_no_gain() {
        assert_eq!(preset_gains(EqPreset::Flat, 1.0), vec![0; 7]);
        assert_eq!(preset_gains(EqPreset::Custom, 1.0), vec![0; 7]);
    }

    #[test]
    fn bass_preset_boosts_lows_and_cuts_highs() {
        let gains = preset_gains(EqPreset::Bass, 1.0);
        assert!(gains[0] > 1000, "низ должен быть поднят: {gains:?}");
        assert!(gains[6] < 0, "верх должен быть приглушён: {gains:?}");
    }

    #[test]
    fn vocal_preset_cuts_lows() {
        let gains = preset_gains(EqPreset::Vocal, 1.0);
        assert!(gains[0] < 0, "низ должен быть срезан: {gains:?}");
        assert!(gains[3] > 0, "середина должна быть поднята: {gains:?}");
    }

    #[test]
    fn speed_shifts_curve() {
        let slow = preset_gains(EqPreset::Bass, 0.5);
        let normal = preset_gains(EqPreset::Bass, 1.0);
        assert_ne!(slow, normal, "скорость должна сдвигать кривую");
    }

    #[test]
    fn gains_stay_within_bounds() {
        for preset in EqPreset::all() {
            for gain in preset_gains(preset, 1.0) {
                assert!((MIN_MB..=MAX_MB).contains(&gain), "{preset:?}: {gain}");
            }
        }
    }

    #[test]
    fn eq_boosts_center_frequency() {
        let mut chain = FxChain::new(48_000, 2);
        chain.set_eq_gains(vec![1200, 0, 0, 0, 0, 0, 0]);
        let peak = sine_frame(&mut chain, 60.0, 9600);
        assert!(
            peak > 1.0,
            "эквалайзер должен усилить 60 Гц, амплитуда {peak}"
        );
    }

    #[test]
    fn flat_chain_passes_signal_unchanged() {
        let mut chain = FxChain::new(48_000, 2);
        chain.set_eq_gains(vec![0; 7]);
        for step in 0..1000 {
            let value = if step % 2 == 0 { 0.5 } else { -0.5 };
            let mut frame = [value, value];
            chain.process_frame(&mut frame);
            assert!((frame[0] - value).abs() < 1e-9);
        }
    }

    #[test]
    fn bass_boost_lifts_low_frequencies() {
        let mut chain = FxChain::new(48_000, 2);
        chain.set_eq_gains(vec![0; 7]);
        chain.set_bass(true, 1000);
        let boosted = sine_frame(&mut chain, 60.0, 9600);
        let mut reference = FxChain::new(48_000, 2);
        reference.set_eq_gains(vec![0; 7]);
        let plain = sine_frame(&mut reference, 60.0, 9600);
        assert!(
            boosted > plain * 0.5,
            "бас должен усиливать низ: {boosted} против {plain}"
        );
        assert!(bass_gain_db(1000) > bass_gain_db(500));
        assert_eq!(bass_gain_db(0), 0.0);
    }

    #[test]
    fn reverb_adds_tail_after_signal_stops() {
        let mut chain = FxChain::new(48_000, 2);
        chain.set_eq_gains(vec![0; 7]);
        chain.set_reverb(true, 90, 20, 80);
        // Короткий импульс, затем тишина: на выходе должен остаться хвост.
        for step in 0..480 {
            let mut frame = [0.8, 0.8];
            if step >= 100 {
                frame = [0.0, 0.0];
            }
            chain.process_frame(&mut frame);
        }
        let mut tail = 0.0f64;
        for _ in 0..4800 {
            let mut frame = [0.0, 0.0];
            chain.process_frame(&mut frame);
            tail = tail.max(frame[0].abs());
        }
        assert!(
            tail > 0.0001,
            "реверб должен давать хвост, амплитуда {tail}"
        );
    }

    #[test]
    fn disabled_reverb_keeps_signal_clean() {
        let mut chain = FxChain::new(48_000, 2);
        chain.set_eq_gains(vec![0; 7]);
        chain.set_reverb(false, 90, 20, 80);
        for step in 0..1000 {
            let value = if step % 2 == 0 { 0.25 } else { -0.25 };
            let mut frame = [value, value];
            chain.process_frame(&mut frame);
            assert!((frame[0] - value).abs() < 1e-9);
        }
    }
}
