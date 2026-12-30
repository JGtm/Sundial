//! Sundial: slower or faster days, longer sunsets, a chosen hour, or the clock stopped.
//!
//! Settings in the settings.ini that Native Settings writes, then, for the ones
//! it does not have, in ReglagesMods.ini:
//! - sundial_ralenti: how many times slower time passes, 1 (normal) to 20;
//!   under 1, faster: 0.5 is twice as fast, down to 0.1,
//! - sundial_periode: when it does, 0 day and night, 1 day only, 2 night only,
//! - sundial_coucher: how many times slower still from 18:00 to 21:00, 1 to 10;
//!   3 without the setting, so the mod works with no settings file,
//! - sundial_heure: the hour to set once, when this setting changes (18.5 is
//!   18:30); the mod then puts it back to -1, which leaves the clock alone,
//! - sundial_pause: 1 stops the clock; it wins over the speeds.

pub mod clock;

use std::path::PathBuf;

use clock::{Action, Clock};
use commun::reglages::{Reglages, change, native_settings_file};
use commun::{Arg, Script, call, call_int, log, player_ped, settings_path};

const GET_MILLISECONDS_PER_GAME_MINUTE: u64 = 0x9AFE13AD1B3472ED;
const SET_MILLISECONDS_PER_GAME_MINUTE: u64 = 0xB7253097FB1124C7;
const PAUSE_CLOCK: u64 = 0x6D40C881B2E5A6F3;
const SET_CLOCK_TIME: u64 = 0x04D21127C5AD3A60;
const GET_CLOCK_HOURS: u64 = 0x3D4E6E6637D30DF7;
const GET_CLOCK_MINUTES: u64 = 0x47DC2440B1E9DDCE;

pub const MAX_SLOWDOWN: f32 = 20.0;
/// Ten times faster.
pub const MIN_SLOWDOWN: f32 = 0.1;
pub const MAX_SUNSET: f32 = 10.0;
/// Without the setting: the mod does something as soon as it is installed.
const DEFAULT_SUNSET: f32 = 3.0;

/// How long the hour setting must stay the same before it counts: going through
/// the choices of the menu does not move the sun at each step, and a file read
/// while it is being written changes nothing. Longer than the 2 seconds between
/// two reads of the file.
const HOUR_WAIT: u64 = 3000;

/// The game hours of the day; the others are the night.
const DAY: std::ops::Range<i32> = 6..21;
/// The game hours of the sunset, the end of the day.
const SUNSET: std::ops::Range<i32> = 18..21;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Moment {
    Day,
    Sunset,
    Night,
}

impl Moment {
    fn at(hour: i32) -> Self {
        if SUNSET.contains(&hour) {
            Self::Sunset
        } else if DAY.contains(&hour) {
            Self::Day
        } else {
            Self::Night
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Day => "jour",
            Self::Sunset => "coucher de soleil",
            Self::Night => "nuit",
        }
    }
}

/// Which part of the day `sundial_ralenti` applies to.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Period {
    Both,
    Day,
    Night,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Config {
    ralenti: f32,
    periode: Period,
    coucher: f32,
    pause: bool,
    /// The hour to set, in minutes since midnight.
    heure: Option<i32>,
}

impl Config {
    fn read(r: &Reglages) -> Self {
        Self {
            ralenti: r.number("sundial_ralenti", 1.0, MIN_SLOWDOWN, MAX_SLOWDOWN),
            periode: match r.number("sundial_periode", 0.0, 0.0, 2.0) {
                1.0 => Period::Day,
                2.0 => Period::Night,
                _ => Period::Both,
            },
            coucher: r.number("sundial_coucher", DEFAULT_SUNSET, 1.0, MAX_SUNSET),
            pause: r.bool("sundial_pause", false),
            heure: Some(r.number("sundial_heure", -1.0, 0.0, 23.99))
                .filter(|&hour| hour >= 0.0)
                .map(|hour| (hour * 60.0) as i32),
        }
    }

    /// The slowdown the clock code should work towards: none while stopped.
    fn factor(self, moment: Moment) -> f32 {
        if self.pause {
            return 1.0;
        }
        let slowed = match self.periode {
            Period::Both => true,
            Period::Day => moment != Moment::Night,
            Period::Night => moment == Moment::Night,
        };
        let ralenti = if slowed { self.ralenti } else { 1.0 };
        if moment == Moment::Sunset { ralenti * self.coucher } else { ralenti }
    }
}

/// The hour setting, as last taken into account. The one found when the game
/// starts is an old choice: it is not set.
#[derive(Default)]
struct HourChoice {
    known: Option<Option<i32>>,
    /// A different setting, and when it was first seen.
    new: Option<(Option<i32>, u64)>,
}

impl HourChoice {
    /// A choice left by an earlier game, seen now for the first time.
    fn left_over(&self, heure: Option<i32>) -> bool {
        self.known.is_none() && heure.is_some()
    }

    /// The setting is back to "off": the same hour can be chosen again.
    fn cleared(&mut self) {
        *self = Self { known: Some(None), new: None };
    }

    /// The hour to set now, once per change of the setting.
    fn check(&mut self, heure: Option<i32>, now: u64) -> Option<i32> {
        if *self.known.get_or_insert(heure) == heure {
            self.new = None;
            return None;
        }
        match self.new {
            Some((new, since)) if new == heure => {
                if now.saturating_sub(since) < HOUR_WAIT {
                    return None;
                }
                self.known = Some(heure);
                self.new = None;
                heure
            }
            _ => {
                self.new = Some((heure, now));
                None
            }
        }
    }
}

struct Mod {
    reglages: Reglages,
    /// The choices made in the game's menu, and their file.
    menu: Reglages,
    menu_file: PathBuf,
    cfg: Config,
    clock: Clock,
    hour: HourChoice,
    paused_by_us: bool,
    moment: Moment,
    next_check: u64,
}

impl Mod {
    fn pause(&mut self, on: bool) {
        // Unpause only a clock we paused: the game pauses it too (cutscenes).
        if on || self.paused_by_us {
            call(PAUSE_CLOCK, &[Arg::Bool(on), Arg::Bool(false)]);
            self.paused_by_us = on;
        }
    }

    fn apply(&mut self, action: Action) {
        match action {
            Action::None => {}
            Action::SetMsPerMinute(ms) => {
                call(SET_MILLISECONDS_PER_GAME_MINUTE, &[Arg::Int(ms)]);
            }
            // While stopped, the stop decides; the slowdown's pauses wait.
            Action::Pause(_) if self.cfg.pause => {}
            Action::Pause(on) => self.pause(on),
        }
    }

    /// Puts the hour setting back to "off" in the files, so that the menu does
    /// not show an hour that no longer does anything. If that fails, the hour
    /// is still set only once.
    fn clear_hour(&mut self) {
        let files = [Some(self.menu_file.clone()), settings_path()];
        for path in files.into_iter().flatten() {
            if let Err(error) = change(&path, "sundial_heure", "-1") {
                log(&format!("heure pas remise a -1 : {error}"));
                return;
            }
        }
        self.hour.cleared();
        self.cfg.heure = None;
        self.reglages.read_soon();
        self.menu.read_soon();
    }

    /// Notes the moment of the day. The log lines give the real length of each.
    fn look_at_the_hour(&mut self) {
        let hour = call_int(GET_CLOCK_HOURS, &[]);
        let moment = Moment::at(hour);
        if moment != self.moment {
            self.moment = moment;
            let minute = call_int(GET_CLOCK_MINUTES, &[]);
            log(&format!("moment : {}, heure du jeu {hour:02}:{minute:02}", moment.name()));
        }
    }
}

impl Script for Mod {
    fn tick(&mut self, now: u64) {
        let changed = settings_path().is_some_and(|path| self.reglages.refresh(&path, now));
        // Both are read each time: no short-circuit.
        if self.menu.refresh(&self.menu_file, now) | changed {
            let was_paused = self.cfg.pause;
            self.cfg = Config::read(&self.menu.over(&self.reglages));
            log(&format!(
                "reglages : ralenti x{} ({:?}), coucher de soleil x{}, pause {}, heure {:?}",
                self.cfg.ralenti, self.cfg.periode, self.cfg.coucher, self.cfg.pause, self.cfg.heure
            ));
            if was_paused && !self.cfg.pause {
                self.pause(false);
            }
        }
        if player_ped().is_none() {
            return;
        }
        let left_over = self.hour.left_over(self.cfg.heure);
        if let Some(heure) = self.hour.check(self.cfg.heure, now) {
            let (hour, minute) = (heure / 60, heure % 60);
            log(&format!("heure mise a {hour:02}:{minute:02}"));
            call(SET_CLOCK_TIME, &[Arg::Int(hour), Arg::Int(minute), Arg::Int(0), Arg::Bool(false)]);
            self.clear_hour();
        } else if left_over {
            self.clear_hour();
        }
        let action = self.clock.frame(self.cfg.factor(self.moment), now);
        self.apply(action);
        if now >= self.next_check {
            self.next_check = now + 500;
            self.look_at_the_hour();
            let current = call_int(GET_MILLISECONDS_PER_GAME_MINUTE, &[]);
            let (action, note) = self.clock.check(self.cfg.factor(self.moment), current, now);
            if let Some(note) = note {
                log(&note);
            }
            self.apply(action);
            // The game's scripts may restart the clock: stop it again.
            if self.cfg.pause {
                self.pause(true);
            }
        }
    }

    /// The game's own speed if we changed it, and its clock running again if
    /// we stopped it.
    fn stop(&mut self) -> bool {
        if let Action::SetMsPerMinute(base) = self.clock.stop() {
            call(SET_MILLISECONDS_PER_GAME_MINUTE, &[Arg::Int(base)]);
        }
        self.pause(false);
        true
    }
}

extern "C" fn script_main() {
    commun::run(|| {
        log(concat!("version ", env!("CARGO_PKG_VERSION"), " demarree"));
        let defaults = Reglages::default();
        Mod {
            cfg: Config::read(&defaults),
            reglages: defaults,
            menu: Reglages::default(),
            menu_file: native_settings_file(
                std::env::var_os("LARP_DATA_DIR"),
                std::env::var_os("LOCALAPPDATA"),
                &std::env::current_exe().unwrap_or_default(),
            ),
            clock: Clock::new(),
            hour: HourChoice::default(),
            paused_by_us: false,
            moment: Moment::Day,
            next_check: 0,
        }
    });
}

commun::plugin!("Sundial", script_main);

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(text: &str) -> Config {
        Config::read(&Reglages::from_text(text))
    }

    /// The slowdown at noon, at sunset and at night.
    fn factors(text: &str) -> [f32; 3] {
        [12, 19, 23].map(|hour| cfg(text).factor(Moment::at(hour)))
    }

    #[test]
    fn pause_wins_over_the_slowdown() {
        let text = "sundial_ralenti = 1.5\nsundial_coucher = 3\nsundial_pause = 1\n";
        assert!(cfg(text).pause);
        assert_eq!(factors(text), [1.0; 3]);
        // Out of range: as if it were not there.
        assert_eq!(factors("sundial_ralenti = 30\nsundial_coucher = 1\n"), [1.0; 3]);
    }

    #[test]
    fn the_slowdown_applies_to_the_chosen_period() {
        assert_eq!(factors("sundial_ralenti = 2\nsundial_coucher = 1\n"), [2.0, 2.0, 2.0]);
        assert_eq!(factors("sundial_ralenti = 2\nsundial_periode = 1\nsundial_coucher = 1\n"), [2.0, 2.0, 1.0]);
        assert_eq!(factors("sundial_ralenti = 2\nsundial_periode = 2\nsundial_coucher = 1\n"), [1.0, 1.0, 2.0]);
        // An unknown period keeps day and night.
        assert_eq!(factors("sundial_ralenti = 2\nsundial_periode = 7\nsundial_coucher = 1\n"), [2.0, 2.0, 2.0]);
    }

    #[test]
    fn under_one_time_goes_faster() {
        assert_eq!(factors("sundial_ralenti = 0.5\nsundial_coucher = 1\n"), [0.5; 3]);
        assert_eq!(factors("sundial_ralenti = 0,1\nsundial_periode = 2\nsundial_coucher = 1\n"), [1.0, 1.0, 0.1]);
        assert_eq!(factors("sundial_ralenti = 0.5\nsundial_coucher = 3\n"), [0.5, 1.5, 0.5]);
        // Zero: as if it were not there.
        assert_eq!(factors("sundial_ralenti = 0\nsundial_coucher = 1\n"), [1.0; 3]);
    }

    #[test]
    fn the_hour_is_read_with_its_minutes() {
        assert_eq!(cfg("sundial_heure = 18.5\n").heure, Some(18 * 60 + 30));
        assert_eq!(cfg("sundial_heure = 0\n").heure, Some(0));
        for text in ["", "sundial_heure = -1\n", "sundial_heure = 24\n", "sundial_heure = non\n"] {
            assert_eq!(cfg(text).heure, None, "{text}");
        }
    }

    #[test]
    fn the_hour_is_set_once_and_only_on_a_change() {
        let mut h = HourChoice::default();
        // Left in the file by an earlier game: not set again.
        assert_eq!(h.check(Some(1110), 0), None);
        assert_eq!(h.check(Some(1110), 10_000), None);
        // The file missing for one read is not a change.
        assert_eq!(h.check(None, 12_000), None);
        assert_eq!(h.check(Some(1110), 14_000), None);
        assert_eq!(h.check(Some(1110), 20_000), None);
        // Going through 06:00 to reach 12:00 sets 12:00 only, and once.
        assert_eq!(h.check(Some(360), 22_000), None);
        assert_eq!(h.check(Some(720), 24_000), None);
        assert_eq!(h.check(Some(720), 26_000), None);
        assert_eq!(h.check(Some(720), 27_000), Some(720));
        assert_eq!(h.check(Some(720), 40_000), None);
        // The same hour again, after "off".
        assert_eq!(h.check(None, 41_000), None);
        assert_eq!(h.check(None, 44_000), None);
        assert_eq!(h.check(Some(720), 45_000), None);
        assert_eq!(h.check(Some(720), 48_000), Some(720));
    }

    #[test]
    fn once_cleared_the_same_hour_can_be_chosen_again() {
        let mut h = HourChoice::default();
        assert!(!h.left_over(None));
        assert!(h.left_over(Some(1110)));
        assert_eq!(h.check(Some(1110), 0), None);
        assert!(!h.left_over(Some(1110)));
        h.cleared();
        assert_eq!(h.check(None, 1000), None);
        assert_eq!(h.check(Some(1110), 2000), None);
        assert_eq!(h.check(Some(1110), 5000), Some(1110));
        // Chosen again before the file was read as "off".
        h.cleared();
        assert_eq!(h.check(Some(1110), 6000), None);
        assert_eq!(h.check(Some(1110), 9000), Some(1110));
    }

    #[test]
    fn without_a_settings_file_only_the_sunset_is_longer() {
        assert_eq!(factors(""), [1.0, 3.0, 1.0]);
        assert!(!cfg("").pause);
    }

    #[test]
    fn the_sunset_multiplies_the_slowdown() {
        assert_eq!(factors("sundial_ralenti = 1.5\nsundial_coucher = 3\n"), [1.5, 4.5, 1.5]);
        assert_eq!(factors("sundial_coucher = 2\n"), [1.0, 2.0, 1.0]);
        assert_eq!(factors("sundial_ralenti = 2\nsundial_periode = 2\nsundial_coucher = 3\n"), [1.0, 3.0, 2.0]);
    }

    #[test]
    fn the_day_is_cut_at_6_18_and_21() {
        use Moment::{Day, Night, Sunset};
        let at = [0, 5, 6, 17, 18, 20, 21, 23].map(Moment::at);
        assert_eq!(at, [Night, Night, Day, Day, Sunset, Sunset, Night, Night]);
    }
}
