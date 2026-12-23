//! The hosted-frame watch (brasa patch 15): a `--stdin-loop` child that wants to show a frame and
//! cannot says once, in a sentence, which half of the hosting contract is missing.
//!
//! A hosted child draws only on its host's `StudioToApp::Tick`, into images its host allocates,
//! and shows a frame only by `DrawCompleteAndFlip`. A host that gets any of that wrong produces a
//! black panel with no error in it: the socket connects, `CreateWindow` is answered, and nothing
//! follows. The first-draw watch (`first_draw`) does not cover it: it counts beats, so a child
//! that is never ticked is never watched, and it writes to the flight recorder, not to a log.
//!
//! The causes are told apart because their fixes differ ([`Verdict`]). The one that is easiest to
//! miss is `ImagesRefused`: on Windows the handle in `SharedPresentableImage` is the key of a
//! *named* NT texture (`d3d11/resources.rs`), and a host that still sends a legacy
//! `GetSharedHandle` value compiles, connects and ticks correctly.
//!
//! What is legitimately silent and must stay so: a window the host hides, no window made or one
//! the app paused, a lost GPU, and a first frame held for its pipelines and glyphs. An idle child
//! that has shown its frame owes nothing, however long ago its last Tick was: v4 hosts tick on
//! demand.
//!
//! It needs a thread: with no ticks the event loop sleeps, and nothing inside it can notice its own
//! silence. `MAKEPAD_STUDIO_TICK_TIMEOUT_S` sets the patience in seconds (default 5), 0 disables.

use crate::Cx;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

const DEFAULT_TIMEOUT_S: f64 = 5.0;
const POLL: Duration = Duration::from_secs(1);
/// A served Tick at least this long is the child's own delay. Shorter ones do count as waiting: a
/// child that is always busy and never shows anything must still be reported.
const SLOW_FRAME_S: f64 = 1.0;

/// What became of the images the host shares with this child.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Images {
    /// No `StudioToApp::Swapchain` was installed.
    Missing,
    /// One arrived and the GPU backend could not open it.
    Refused,
    /// Installed; none was refused.
    Held,
}

/// Why no frame reaches the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    /// Nothing is owed, or not for long enough.
    Quiet,
    /// No Tick ever arrived.
    NeverTicked,
    /// Ticks arrived before, and none while this frame waited.
    TicksStopped,
    /// Ticks arrive; the images never did.
    ImagesMissing,
    /// Ticks arrive; the images could not be opened.
    ImagesRefused,
    /// Ticks and images are there and no frame was ever finished.
    NeverShown,
    /// Frames were shown before and this one does not get out.
    Stuck,
}

/// The facts the event loop reports. Times are `Cx::monotonic_now` seconds.
struct Watch {
    /// since when a frame has been owed without interruption
    owed_since: Option<f64>,
    last_tick: Option<f64>,
    /// a Tick is being served: its turn has not ended
    serving: bool,
    ticks: u64,
    shown: bool,
    images: Images,
}

impl Watch {
    const fn new() -> Self {
        Self { owed_since: None, last_tick: None, serving: false, ticks: 0, shown: false, images: Images::Missing }
    }

    /// The end of a loop turn. `may_show`: nothing legitimate keeps a frame back.
    /// `dirty`: the app has something new to paint; before its first frame it always does.
    fn turn(&mut self, now: f64, may_show: bool, dirty: bool, images: Images) {
        self.images = images;
        // Ticks that arrive while one is served wait in the socket, unseen: the host's silence
        // counts from the end of this child's own slow frame.
        if std::mem::take(&mut self.serving) {
            let served = now - self.last_tick.replace(now).unwrap_or(now);
            // The time a slow frame took is not time the host made it wait. Without this a cold
            // first draw longer than the timeout is reported as `NeverShown` between its end and
            // its present, a few ms later, and that false report is the only one there is.
            if served >= SLOW_FRAME_S {
                if let Some(since) = &mut self.owed_since {
                    *since += served;
                }
            }
        }
        if may_show && (dirty || !self.shown) {
            // only the first moment counts: stamping every turn would push the deadline away
            self.owed_since.get_or_insert(now);
        } else {
            self.owed_since = None;
        }
    }

    fn tick(&mut self, now: f64) {
        self.last_tick = Some(now);
        self.serving = true;
        self.ticks += 1;
    }

    fn frame_shown(&mut self) {
        self.shown = true;
        self.owed_since = None;
    }

    fn verdict(&self, now: f64, timeout: f64) -> Verdict {
        // (a child stuck in its own frame is the UI-hang watch's to report, never the host's fault)
        if self.serving || !self.owed_since.is_some_and(|since| now - since >= timeout) {
            return Verdict::Quiet;
        }
        match self.last_tick {
            None => Verdict::NeverTicked,
            Some(at) if now - at >= timeout => Verdict::TicksStopped,
            Some(_) => match self.images {
                Images::Missing => Verdict::ImagesMissing,
                Images::Refused => Verdict::ImagesRefused,
                Images::Held if self.shown => Verdict::Stuck,
                Images::Held => Verdict::NeverShown,
            },
        }
    }
}

static WATCH: Mutex<Watch> = Mutex::new(Watch::new());

fn watch() -> MutexGuard<'static, Watch> {
    WATCH.lock().unwrap_or_else(|e| e.into_inner())
}

pub(super) fn note_tick() {
    watch().tick(Cx::monotonic_now());
}

/// A frame went out to the host (`DrawCompleteAndFlip`).
pub(crate) fn note_frame_shown() {
    watch().frame_shown();
}

pub(super) fn note_turn(may_show: bool, dirty: bool, images: Images) {
    watch().turn(Cx::monotonic_now(), may_show, dirty, images);
}

/// The patience `MAKEPAD_STUDIO_TICK_TIMEOUT_S` asks for; None: the watch is off.
fn patience(value: Option<&str>) -> Option<f64> {
    let secs = value.and_then(|v| v.trim().parse::<f64>().ok()).filter(|s| s.is_finite()).unwrap_or(DEFAULT_TIMEOUT_S);
    (secs > 0.0).then_some(secs)
}

/// Starts the watch of a hosted child (idempotent). It ends with its one report.
pub(super) fn start() {
    static STARTED: AtomicBool = AtomicBool::new(false);
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    let Some(timeout) = patience(std::env::var("MAKEPAD_STUDIO_TICK_TIMEOUT_S").ok().as_deref()) else { return };
    let _ = std::thread::Builder::new().name("hosted-frame-watch".into()).spawn(move || loop {
        std::thread::sleep(POLL);
        let now = Cx::monotonic_now();
        let (verdict, waited, ticks) = {
            let w = watch();
            (w.verdict(now, timeout), w.owed_since.map_or(0.0, |since| now - since), w.ticks)
        };
        if let Some(cause) = cause(verdict) {
            let message = format!("makepad hosting: a frame has been owed for {waited:.1}s ({ticks} Ticks received). {cause} \
                (MAKEPAD_STUDIO_TICK_TIMEOUT_S=0 silences this check)");
            // On stderr too: with the studio socket up, `error!` goes to the host, which is the
            // party this message is about and may not show its child's log.
            eprintln!("[makepad] ERROR {message}");
            crate::error!("{message}");
            return;
        }
    });
}

fn cause(verdict: Verdict) -> Option<&'static str> {
    Some(match verdict {
        Verdict::Quiet => return None,
        Verdict::NeverTicked => "The host never sent StudioToApp::Tick, the only thing a hosted app draws on. \
            Send one per host frame, or at least one per AppToStudio::RequestAnimationFrame.",
        Verdict::TicksStopped => "The host's Ticks stopped while the app was asking for one \
            (AppToStudio::RequestAnimationFrame): the host is frozen, gone, or parked this window without \
            sending HostedVisible { visible: false }.",
        Verdict::ImagesMissing => "Ticks arrive but no StudioToApp::Swapchain was installed, so there is nothing \
            to draw into. Send WindowGeomChange and Swapchain after the app's CreateWindow, for that window_id, \
            and again until the first DrawCompleteAndFlip.",
        #[cfg(target_os = "windows")]
        Verdict::ImagesRefused => "The host's shared images could not be opened. SharedPresentableImage::handle is \
            the key (pid << 32 | serial) of an NT shared texture named Local\\makepad-hal-<pid>-<serial>, made \
            with SHARED_NTHANDLE | SHARED_KEYEDMUTEX on the adapter with the most dedicated video memory; a \
            legacy GetSharedHandle value is not one.",
        #[cfg(not(target_os = "windows"))]
        Verdict::ImagesRefused => "The host's shared images could not be opened; the import error is in this \
            process's log.",
        Verdict::NeverShown => "Ticks and images arrive and no frame was ever finished. Check that the image is \
            at least the window's size times its dpi factor, that the size is not zero, and that the host gives \
            the images back after reading them.",
        Verdict::Stuck => "The app has shown frames before. Most often the window grew and no Swapchain of the new \
            size followed its WindowGeomChange, or the host holds every image.",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: f64 = 5.0;

    /// A child that has owed a frame since `t = 1`, its images in state `images`.
    fn owing(images: Images) -> Watch {
        let mut w = Watch::new();
        w.turn(1.0, true, true, images);
        w
    }

    #[test]
    fn each_missing_half_of_the_contract_has_its_own_verdict() {
        assert_eq!(owing(Images::Missing).verdict(6.0, T), Verdict::NeverTicked);

        let mut w = owing(Images::Held);
        w.tick(1.0);
        w.turn(1.0, true, true, Images::Held);
        assert_eq!(w.verdict(6.0, T), Verdict::TicksStopped);

        for (images, expected) in [
            (Images::Missing, Verdict::ImagesMissing),
            (Images::Refused, Verdict::ImagesRefused),
            (Images::Held, Verdict::NeverShown),
        ] {
            let mut w = owing(images);
            w.tick(5.9);
            w.turn(5.9, true, true, images);
            assert_eq!(w.verdict(6.0, T), expected);
        }

        let mut w = owing(Images::Held);
        w.frame_shown();
        w.turn(10.0, true, true, Images::Held);
        w.tick(14.9);
        w.turn(14.9, true, true, Images::Held);
        assert_eq!(w.verdict(15.0, T), Verdict::Stuck);
    }

    #[test]
    fn a_slow_frame_of_the_child_is_not_blamed_on_the_host() {
        // a cold first draw: the Tick of t = 1 takes 20 s, the host goes on ticking meanwhile
        let mut w = owing(Images::Held);
        w.tick(1.0);
        assert_eq!(w.verdict(15.0, T), Verdict::Quiet);
        w.turn(21.0, true, true, Images::Held);
        // its frame is on the way: neither the host's silence nor "never shown"
        assert_eq!(w.verdict(21.1, T), Verdict::Quiet);
        assert_eq!(w.verdict(26.0, T), Verdict::TicksStopped);
    }

    #[test]
    fn a_child_that_is_always_busy_and_never_shows_is_still_reported() {
        let mut w = owing(Images::Held);
        let mut now = 1.0;
        while now < 6.5 {
            w.tick(now);
            now += 0.5;
            w.turn(now, true, true, Images::Held);
        }
        assert_eq!(w.verdict(now, T), Verdict::NeverShown);
    }

    #[test]
    fn the_timeout_counts_from_the_first_turn_that_owed_the_frame() {
        let mut w = owing(Images::Missing);
        w.turn(5.0, true, true, Images::Missing);
        assert_eq!(w.verdict(5.9, T), Verdict::Quiet);
        assert_eq!(w.verdict(6.0, T), Verdict::NeverTicked);
    }

    #[test]
    fn an_idle_child_that_showed_its_frame_owes_nothing() {
        // v4 hosts tick on demand: hours without a Tick are normal here
        let mut w = owing(Images::Held);
        w.tick(1.5);
        w.frame_shown();
        w.turn(2.0, true, false, Images::Held);
        assert_eq!(w.verdict(10_000.0, T), Verdict::Quiet);
        // and the wait starts when it asks again, not at its last Tick
        w.turn(10_000.0, true, true, Images::Held);
        assert_eq!(w.verdict(10_004.0, T), Verdict::Quiet);
        assert_eq!(w.verdict(10_005.0, T), Verdict::TicksStopped);
    }

    #[test]
    fn what_keeps_a_frame_back_legitimately_restarts_the_wait() {
        let mut w = owing(Images::Missing);
        w.turn(5.0, false, true, Images::Missing); // hidden, or its pipelines still compile
        assert_eq!(w.verdict(100.0, T), Verdict::Quiet);
        w.turn(100.0, true, true, Images::Missing);
        assert_eq!(w.verdict(104.0, T), Verdict::Quiet);
    }

    #[test]
    fn zero_turns_it_off_and_nonsense_keeps_the_default() {
        assert_eq!(patience(None), Some(DEFAULT_TIMEOUT_S));
        assert_eq!(patience(Some("0")), None);
        assert_eq!(patience(Some(" 2.5 ")), Some(2.5));
        assert_eq!(patience(Some("soon")), Some(DEFAULT_TIMEOUT_S));
        assert_eq!(patience(Some("inf")), Some(DEFAULT_TIMEOUT_S));
    }

    #[test]
    fn every_verdict_but_quiet_has_a_cause_to_print() {
        assert!(cause(Verdict::Quiet).is_none());
        for v in [Verdict::NeverTicked, Verdict::TicksStopped, Verdict::ImagesMissing, Verdict::ImagesRefused, Verdict::NeverShown, Verdict::Stuck] {
            assert!(cause(v).is_some());
        }
    }
}
