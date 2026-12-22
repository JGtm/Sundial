//! Sundial: slower days, longer sunsets, or the clock stopped.
//!
//! Settings in ReglagesMods.ini:
//! - sundial_ralenti: how many times slower time passes, 1 (normal) to 20,
//! - sundial_coucher: how many times slower still from 18:00 to 21:00, 1 to 10,
//! - sundial_pause: 1 stops the clock; it wins over the other two.

pub mod clock;

use clock::{Action, Clock};
use commun::reglages::Reglages;
use commun::{Arg, Script, call, call_int, log, player_ped, settings_path};

const GET_MILLISECONDS_PER_GAME_MINUTE: u64 = 0x9AFE13AD1B3472ED;
const SET_MILLISECONDS_PER_GAME_MINUTE: u64 = 0xB7253097FB1124C7;
const PAUSE_CLOCK: u64 = 0x6D40C881B2E5A6F3;
const GET_CLOCK_HOURS: u64 = 0x3D4E6E6637D30DF7;
const GET_CLOCK_MINUTES: u64 = 0x47DC2440B1E9DDCE;

pub const MAX_SLOWDOWN: f32 = 20.0;
pub const MAX_SUNSET: f32 = 10.0;

/// The game hours the sunset setting applies to.
const SUNSET: std::ops::Range<i32> = 18..21;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Config {
    ralenti: f32,
    coucher: f32,
    pause: bool,
}

impl Config {
    fn read(r: &Reglages) -> Self {
        Self {
            ralenti: r.number("sundial_ralenti", 1.0, 1.0, MAX_SLOWDOWN),
            coucher: r.number("sundial_coucher", 1.0, 1.0, MAX_SUNSET),
            pause: r.bool("sundial_pause", false),
        }
    }

    /// The slowdown the clock code should work towards: none while stopped.
    fn factor(self, sunset: bool) -> f32 {
        match (self.pause, sunset) {
            (true, _) => 1.0,
            (false, true) => self.ralenti * self.coucher,
            (false, false) => self.ralenti,
        }
    }
}

struct Mod {
    reglages: Reglages,
    cfg: Config,
    clock: Clock,
    paused_by_us: bool,
    sunset: bool,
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

    /// Notes whether the sun is setting. The two log lines give the real
    /// length of a sunset.
    fn look_at_the_hour(&mut self) {
        let hour = call_int(GET_CLOCK_HOURS, &[]);
        let sunset = SUNSET.contains(&hour);
        if sunset != self.sunset {
            self.sunset = sunset;
            let minute = call_int(GET_CLOCK_MINUTES, &[]);
            let what = if sunset { "debut" } else { "fin" };
            log(&format!("coucher de soleil : {what}, heure du jeu {hour:02}:{minute:02}"));
        }
    }
}

impl Script for Mod {
    fn tick(&mut self, now: u64) {
        if let Some(path) = settings_path()
            && self.reglages.refresh(&path, now)
        {
            let was_paused = self.cfg.pause;
            self.cfg = Config::read(&self.reglages);
            log(&format!(
                "reglages : ralenti x{}, coucher de soleil x{}, pause {}",
                self.cfg.ralenti, self.cfg.coucher, self.cfg.pause
            ));
            if was_paused && !self.cfg.pause {
                self.pause(false);
            }
        }
        if player_ped().is_none() {
            return;
        }
        let action = self.clock.frame(self.cfg.factor(self.sunset), now);
        self.apply(action);
        if now >= self.next_check {
            self.next_check = now + 500;
            self.look_at_the_hour();
            let current = call_int(GET_MILLISECONDS_PER_GAME_MINUTE, &[]);
            let (action, note) = self.clock.check(self.cfg.factor(self.sunset), current, now);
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
            clock: Clock::new(),
            paused_by_us: false,
            sunset: false,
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

    #[test]
    fn pause_wins_over_the_slowdown() {
        let c = cfg("sundial_ralenti = 1.5\nsundial_coucher = 3\nsundial_pause = 1\n");
        assert_eq!(c, Config { ralenti: 1.5, coucher: 3.0, pause: true });
        assert_eq!((c.factor(false), c.factor(true)), (1.0, 1.0));
        assert_eq!(cfg("sundial_ralenti = 30\n").factor(false), 1.0);
    }

    #[test]
    fn the_sunset_multiplies_the_slowdown() {
        let c = cfg("sundial_ralenti = 1.5\nsundial_coucher = 3\n");
        assert_eq!((c.factor(false), c.factor(true)), (1.5, 4.5));
        // Longer sunsets alone, the rest of the day untouched.
        let c = cfg("sundial_coucher = 2\n");
        assert_eq!((c.factor(false), c.factor(true)), (1.0, 2.0));
        // Off: the same as without the setting.
        let c = cfg("sundial_ralenti = 1.5\n");
        assert_eq!(c.factor(true), c.factor(false));
    }

    #[test]
    fn the_sunset_runs_from_18_to_21() {
        let hours: Vec<i32> = (0..24).filter(|h| SUNSET.contains(h)).collect();
        assert_eq!(hours, [18, 19, 20]);
    }
}
