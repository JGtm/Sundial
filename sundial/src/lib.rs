//! Sundial: slower days, longer sunsets, or the clock stopped.
//!
//! Settings in the settings.ini that Native Settings writes, then, for the ones
//! it does not have, in ReglagesMods.ini:
//! - sundial_ralenti: how many times slower time passes, 1 (normal) to 20,
//! - sundial_periode: when it does, 0 day and night, 1 day only, 2 night only,
//! - sundial_coucher: how many times slower still from 18:00 to 21:00, 1 to 10;
//!   3 without the setting, so the mod works with no settings file,
//! - sundial_pause: 1 stops the clock; it wins over the others.

pub mod clock;

use std::path::PathBuf;

use clock::{Action, Clock};
use commun::reglages::{Reglages, native_settings_file};
use commun::{Arg, Script, call, call_int, log, player_ped, settings_path};

const GET_MILLISECONDS_PER_GAME_MINUTE: u64 = 0x9AFE13AD1B3472ED;
const SET_MILLISECONDS_PER_GAME_MINUTE: u64 = 0xB7253097FB1124C7;
const PAUSE_CLOCK: u64 = 0x6D40C881B2E5A6F3;
const GET_CLOCK_HOURS: u64 = 0x3D4E6E6637D30DF7;
const GET_CLOCK_MINUTES: u64 = 0x47DC2440B1E9DDCE;

pub const MAX_SLOWDOWN: f32 = 20.0;
pub const MAX_SUNSET: f32 = 10.0;
/// Without the setting: the mod does something as soon as it is installed.
const DEFAULT_SUNSET: f32 = 3.0;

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

/// Which part of the day `sundial_ralenti` slows down.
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
}

impl Config {
    fn read(r: &Reglages) -> Self {
        Self {
            ralenti: r.number("sundial_ralenti", 1.0, 1.0, MAX_SLOWDOWN),
            periode: match r.number("sundial_periode", 0.0, 0.0, 2.0) {
                1.0 => Period::Day,
                2.0 => Period::Night,
                _ => Period::Both,
            },
            coucher: r.number("sundial_coucher", DEFAULT_SUNSET, 1.0, MAX_SUNSET),
            pause: r.bool("sundial_pause", false),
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

struct Mod {
    reglages: Reglages,
    /// The choices made in the game's menu, and their file.
    menu: Reglages,
    menu_file: PathBuf,
    cfg: Config,
    clock: Clock,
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
                "reglages : ralenti x{} ({:?}), coucher de soleil x{}, pause {}",
                self.cfg.ralenti, self.cfg.periode, self.cfg.coucher, self.cfg.pause
            ));
            if was_paused && !self.cfg.pause {
                self.pause(false);
            }
        }
        if player_ped().is_none() {
            return;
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
