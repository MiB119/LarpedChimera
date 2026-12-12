//! The display and the PC kept awake while a pad is in use.
//!
//! Windows counts keys and the mouse as the user being there, not a game controller: with a pad
//! alone the display's idle timer ran out and the screens went dark in the middle of play. While a
//! host pad has been pressed or held off its rest in the last [`HOLD`], a thread of ours asks for
//! the display and the system (`SetThreadExecutionState`, which is a thread's own request, so one
//! thread makes and ends it); with the pad left alone the request ends and the PC's own timers
//! run as the user set them. `LARP_KEEP_AWAKE=0` leaves it all to Windows.

use std::sync::Once;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

/// How long after the pad's last use the request is kept.
const HOLD: Duration = Duration::from_secs(120);
/// How often the thread looks.
const LOOK: Duration = Duration::from_secs(5);

/// The pad's last use, milliseconds since [`start`] and one more (0: never).
static LAST_USED_MS: AtomicU64 = AtomicU64::new(0);

fn start() -> Instant {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    *START.get_or_init(Instant::now)
}

/// Whether the request stands `now_ms` after the start, the pad last used at `last_ms` (0: never).
fn wanted(last_ms: u64, now_ms: u64) -> bool {
    last_ms != 0 && now_ms.saturating_sub(last_ms - 1) < HOLD.as_millis() as u64
}

/// A host pad is pressed or held off its rest (`gameinput`'s poll, the title's window in front).
pub fn pad_used() {
    let now = start().elapsed().as_millis() as u64 + 1;
    LAST_USED_MS.store(now, Relaxed);
    static THREAD: Once = Once::new();
    THREAD.call_once(|| {
        if !larp_core::switch::on_by_default("LARP_KEEP_AWAKE") {
            tracing::info!("keep awake: left to Windows (LARP_KEEP_AWAKE=0)");
            return;
        }
        let made = std::thread::Builder::new().name("keep awake".into()).spawn(watch);
        match made {
            Ok(_) => tracing::info!("keep awake: the display and the PC stay awake while a pad is in use (LARP_KEEP_AWAKE=0 leaves it to Windows)"),
            Err(e) => tracing::warn!(error = %e, "keep awake: no thread, the display may sleep during pad play"),
        }
    });
}

/// The thread: makes the request while the pad is in use, ends it after.
fn watch() {
    let mut held = false;
    loop {
        let want = wanted(LAST_USED_MS.load(Relaxed), start().elapsed().as_millis() as u64);
        if want != held {
            held = want;
            set(want);
            tracing::debug!(held, "keep awake: request changed");
        }
        std::thread::sleep(LOOK);
    }
}

#[cfg(windows)]
fn set(on: bool) {
    const ES_SYSTEM_REQUIRED: u32 = 0x0000_0001;
    const ES_DISPLAY_REQUIRED: u32 = 0x0000_0002;
    const ES_CONTINUOUS: u32 = 0x8000_0000;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetThreadExecutionState(flags: u32) -> u32;
    }
    let flags = if on { ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED } else { ES_CONTINUOUS };
    // SAFETY: a call with flags alone; the request is this thread's.
    unsafe { SetThreadExecutionState(flags) };
}

#[cfg(not(windows))]
fn set(_on: bool) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_request_stands_for_the_hold_after_the_pads_last_use() {
        // Never used: no request.
        assert!(!wanted(0, 50_000));
        // Used at the very start (stored as 1): the request stands at once.
        assert!(wanted(1, 0));
        // Used 10 s in: stands until the hold has passed, then ends.
        let used = 10_000 + 1;
        assert!(wanted(used, 10_000));
        assert!(wanted(used, 10_000 + HOLD.as_millis() as u64 - 1));
        assert!(!wanted(used, 10_000 + HOLD.as_millis() as u64));
    }
}
