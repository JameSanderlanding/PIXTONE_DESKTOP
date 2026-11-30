//! Мультимедийные клавиши Windows (кнопка на наушниках).
//!
//! Глобальные горячие клавиши регистрируются через `RegisterHotKey`, а
//! `GetMessageW` в отдельном потоке ловит нажатия, даже когда окно
//! приложения не в фокусе.
//!
//! Кнопка на наушниках обычно шлёт только «play/pause». Одиночное нажатие —
//! пауза, двойное — следующий трек, тройное — предыдущий. Различить их
//! можно только по времени, поэтому сырые нажатия копятся в очереди, а
//! решение принимает `TapTracker` в потоке интерфейса.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// Сырое событие от клавиш.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RawKey {
    /// Нажата кнопка play/pause (на наушниках).
    PlayPause,
    /// Явная кнопка «следующий трек» на клавиатуре.
    Next,
    /// Явная кнопка «предыдущий трек» на клавиатуре.
    Previous,
}

/// Готовое действие.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaKey {
    PlayPause,
    Next,
    Previous,
}

/// Сколько ждём второе нажатие, прежде чем считать первое одиночным.
const DOUBLE_TAP_MS: u128 = 380;
/// Окно, в течение которого третье нажатие считается тройным.
const TRIPLE_TAP_MS: u128 = 650;

static EVENTS: OnceLock<Mutex<Receiver<RawKey>>> = OnceLock::new();
static RUNNING: AtomicBool = AtomicBool::new(false);

/// Запускает слушатель (один раз за процесс).
pub fn start() -> bool {
    if RUNNING.load(Ordering::Relaxed) {
        return true;
    }
    let (tx, rx) = channel();
    let spawned = std::thread::Builder::new()
        .name("pixton-media-keys".into())
        .spawn(move || listen(tx))
        .is_ok();
    if !spawned {
        return false;
    }
    let _ = EVENTS.set(Mutex::new(rx));
    for _ in 0..50 {
        if RUNNING.load(Ordering::Relaxed) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    RUNNING.load(Ordering::Relaxed)
}

/// Забирает накопившиеся сырые события (не блокируя).
pub fn poll() -> Vec<RawKey> {
    let Some(rx) = EVENTS.get() else {
        return Vec::new();
    };
    let Ok(rx) = rx.lock() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    while let Ok(event) = rx.try_recv() {
        out.push(event);
    }
    out
}

#[cfg(windows)]
fn listen(tx: Sender<RawKey>) {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        RegisterHotKey, VK_MEDIA_NEXT_TRACK, VK_MEDIA_PLAY_PAUSE, VK_MEDIA_PREV_TRACK,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

    const PLAY_ID: i32 = 0xA101;
    const NEXT_ID: i32 = 0xA102;
    const PREV_ID: i32 = 0xA103;
    // MOD_NOREPEAT = 0x4000: не повторять при удержании клавиши.
    const NO_REPEAT: u32 = 0x4000;

    let registered = unsafe {
        RegisterHotKey(
            std::ptr::null_mut(),
            PLAY_ID,
            NO_REPEAT,
            VK_MEDIA_PLAY_PAUSE as u32,
        ) != 0
    };
    if !registered {
        // Клавишу занял другой плеер — тихо выходим, ничего не ломаем.
        return;
    }
    unsafe {
        let _ = RegisterHotKey(
            std::ptr::null_mut(),
            NEXT_ID,
            NO_REPEAT,
            VK_MEDIA_NEXT_TRACK as u32,
        );
        let _ = RegisterHotKey(
            std::ptr::null_mut(),
            PREV_ID,
            NO_REPEAT,
            VK_MEDIA_PREV_TRACK as u32,
        );
    }
    RUNNING.store(true, Ordering::Relaxed);

    loop {
        let mut msg: MSG = unsafe { std::mem::zeroed() };
        let result = unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) };
        if result <= 0 {
            break;
        }
        if msg.message != WM_HOTKEY {
            continue;
        }
        let event = match msg.wParam as i32 {
            PLAY_ID => Some(RawKey::PlayPause),
            NEXT_ID => Some(RawKey::Next),
            PREV_ID => Some(RawKey::Previous),
            _ => None,
        };
        if let Some(event) = event {
            if tx.send(event).is_err() {
                break;
            }
        }
    }
}

/// Различает одиночное, двойное и тройное нажатие кнопки play/pause.
#[derive(Default)]
pub struct TapTracker {
    count: u32,
    last: Option<Instant>,
    pending_single: bool,
}

impl TapTracker {
    /// Регистрирует нажатие. Двойное и тройное определяются сразу,
    /// одиночное откладывается до [`Self::flush`].
    pub fn tap(&mut self) -> Option<MediaKey> {
        let now = Instant::now();
        if self
            .last
            .map(|t| now.duration_since(t).as_millis() > TRIPLE_TAP_MS)
            .unwrap_or(true)
        {
            self.count = 0;
        }
        self.count += 1;
        self.last = Some(now);
        match self.count {
            2 => {
                // Второе нажатие: отменяем ожидание одиночного, но счётчик
                // не сбрасываем — третье нажатие должно дать «предыдущий».
                self.pending_single = false;
                Some(MediaKey::Next)
            }
            3 => {
                self.pending_single = false;
                self.count = 0;
                Some(MediaKey::Previous)
            }
            _ => {
                self.pending_single = true;
                None
            }
        }
    }

    /// Если одиночное нажатие «провисело» дольше окна двойного — отдаём его.
    pub fn flush(&mut self) -> Option<MediaKey> {
        if !self.pending_single {
            return None;
        }
        let Some(last) = self.last else {
            self.pending_single = false;
            return None;
        };
        if last.elapsed().as_millis() >= DOUBLE_TAP_MS {
            self.pending_single = false;
            self.count = 0;
            Some(MediaKey::PlayPause)
        } else {
            None
        }
    }

    /// Сколько ещё ждать до срабатывания одиночного нажатия.
    pub fn wait(&self) -> Option<Duration> {
        if !self.pending_single {
            return None;
        }
        let last = self.last?;
        let elapsed = last.elapsed().as_millis();
        if elapsed >= DOUBLE_TAP_MS {
            Some(Duration::ZERO)
        } else {
            Some(Duration::from_millis((DOUBLE_TAP_MS - elapsed) as u64))
        }
    }
}

#[cfg(not(windows))]
fn listen(_tx: Sender<RawKey>) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_tap_resolves_on_flush() {
        let mut tracker = TapTracker::default();
        // Одиночное нажатие сразу действия не даёт.
        assert_eq!(tracker.tap(), None);
        // Пока окно двойного не истекло — тоже нет.
        assert_eq!(tracker.flush(), None);
        assert!(tracker.wait().is_some());
    }

    #[test]
    fn double_tap_is_next_track() {
        let mut tracker = TapTracker::default();
        assert_eq!(tracker.tap(), None);
        // Второе нажатие в пределах окна — сразу «следующий трек».
        assert_eq!(tracker.tap(), Some(MediaKey::Next));
        // После двойного одиночное не должно «догонять».
        assert_eq!(tracker.flush(), None);
    }

    #[test]
    fn triple_tap_is_previous_track() {
        let mut tracker = TapTracker::default();
        assert_eq!(tracker.tap(), None);
        assert_eq!(tracker.tap(), Some(MediaKey::Next));
        // Третье нажатие ещё в окне — предыдущий трек.
        assert_eq!(tracker.tap(), Some(MediaKey::Previous));
    }

    #[test]
    fn flush_returns_single_after_delay() {
        let mut tracker = TapTracker::default();
        assert_eq!(tracker.tap(), None);
        // Ждём больше окна двойного нажатия.
        std::thread::sleep(Duration::from_millis(DOUBLE_TAP_MS as u64 + 30));
        assert_eq!(tracker.flush(), Some(MediaKey::PlayPause));
        // Повторный flush ничего не отдаёт.
        assert_eq!(tracker.flush(), None);
    }
}
