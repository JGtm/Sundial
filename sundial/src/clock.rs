//! Slowing the game clock, or speeding it up (a factor under 1).
//!
//! The game changes its own speed while playing (2500 or 5000 ms per minute seen
//! on 22/12/2026), so the slowdown always applies to the last speed the game
//! chose, not to the first one read.
//!
//! First choice: ask the game for more real milliseconds per game minute. The
//! native for that has an unchecked name, so the mod reads the value back. If
//! the game ignores it, the mod pauses the clock part of the time instead: for a
//! slowdown of 2, it runs for one game minute, then stays paused for as long.

/// What the clock code wants the game to do this frame.
#[derive(Debug, PartialEq)]
pub enum Action {
    None,
    SetMsPerMinute(i32),
    Pause(bool),
}

#[derive(Debug, PartialEq, Clone, Copy)]
enum Mode {
    /// Not started, or slowdown 1.
    Off,
    /// Setting milliseconds per game minute; counts the reads that did not match.
    /// `before` is the game's speed before the first of them.
    Rate { asked: i32, misses: u32, before: i32 },
    /// The game refused this faster speed, and pauses cannot speed time up:
    /// wait for another setting.
    Refused { factor: f32 },
    /// Pausing part of the time. `paused` is the state we last asked for, `since` when.
    Pauses { paused: bool, since: u64 },
}

/// Reads that may miss before switching to pauses (one read every 500 ms).
const MAX_MISSES: u32 = 3;

/// Added to every speed asked for, so that it is never one of the game's own
/// round values: 2500 slowed twice would read like the game going to 5000.
const MARK: i32 = 7;
/// Reads this close to the speed asked for are ours.
const CLOSE: i32 = 3;
/// The speeds the game was seen choosing, the usual one in play first.
const GAME_SPEEDS: [i32; 2] = [5000, 2500];

/// The speed to ask for. Rounded to ten first, so that it always ends in the
/// mark: 2500 slowed 2.25 times gives 5637, not 5632.
fn target(base: i32, factor: f32) -> i32 {
    (base as f32 * factor / 10.0).round() as i32 * 10 + MARK
}

pub struct Clock {
    /// The last milliseconds per game minute the game itself chose.
    base: Option<i32>,
    mode: Mode,
    /// Set once the rate setter was found not to work: don't try it again.
    rate_failed: bool,
}

impl Default for Clock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock {
    pub const fn new() -> Self {
        Self { base: None, mode: Mode::Off, rate_failed: false }
    }

    /// What gives the game its own speed back, when the mod stops: only if
    /// the mod changed the speed (pauses are undone apart).
    pub fn stop(&self) -> Action {
        match (self.mode, self.base) {
            (Mode::Rate { .. }, Some(base)) => Action::SetMsPerMinute(base),
            _ => Action::None,
        }
    }

    #[cfg(test)]
    pub fn base(&self) -> Option<i32> {
        self.base
    }

    /// The game does not take the speed asked for: back to its own.
    fn give_up(&mut self, factor: f32, current: i32, before: i32, now: u64) -> (Action, Option<String>) {
        // What was read since may be a limit of the game, not its choice.
        self.base = Some(before);
        let next = if factor < 1.0 {
            self.mode = Mode::Refused { factor };
            "temps accelere refuse"
        } else {
            self.rate_failed = true;
            self.mode = Mode::Pauses { paused: false, since: now };
            "passage au ralenti par pauses"
        };
        (Action::SetMsPerMinute(before), Some(format!("le jeu garde {current} ms par minute, {next} (x{factor})")))
    }

    #[cfg(test)]
    pub fn using_pauses(&self) -> bool {
        matches!(self.mode, Mode::Pauses { .. })
    }

    /// Called every 500 ms with the game's current milliseconds per minute.
    /// Returns what to do, and a line for the log when something changed.
    pub fn check(&mut self, factor: f32, current: i32, now: u64) -> (Action, Option<String>) {
        // A first read that bears our mark was left by the mod before a hot
        // reload, not chosen by the game: find the game's speed behind it. A
        // wrong guess lasts until the game next changes its speed.
        if self.base.is_none() && current > 0 && current % 10 == MARK {
            let base = GAME_SPEEDS.into_iter().find(|&b| target(b, factor) == current);
            let base = base.unwrap_or(GAME_SPEEDS[0]);
            self.base = Some(base);
            self.mode = Mode::Rate { asked: current, misses: 0, before: base };
        }
        if matches!(self.mode, Mode::Refused { factor: refused } if refused != factor) {
            self.mode = Mode::Off;
        }
        let known = self.base;
        // A speed we did not ask for is the game's own choice.
        let ours = matches!(self.mode, Mode::Rate { asked, .. } if (current - asked).abs() <= CLOSE);
        if current > 0 && !ours {
            self.base = Some(current);
        }
        let Some(base) = self.base else {
            // The clock is not running yet (loading): try again at the next check.
            return (Action::None, None);
        };
        let target = target(base, factor);
        if (factor - 1.0).abs() < 0.001 {
            return match std::mem::replace(&mut self.mode, Mode::Off) {
                Mode::Rate { .. } if ours => (Action::SetMsPerMinute(base), Some("vitesse normale".into())),
                Mode::Pauses { paused: true, .. } => (Action::Pause(false), Some("vitesse normale".into())),
                _ => (Action::None, None),
            };
        }
        match self.mode {
            // Pauses only slow time down.
            Mode::Off if self.rate_failed && factor < 1.0 => (Action::None, None),
            Mode::Off if self.rate_failed => {
                self.mode = Mode::Pauses { paused: false, since: now };
                (Action::None, Some(format!("ralenti x{factor} par pauses")))
            }
            Mode::Off => {
                self.mode = Mode::Rate { asked: target, misses: 0, before: base };
                (
                    Action::SetMsPerMinute(target),
                    Some(format!("{base} ms par minute de jeu, demande {target} (x{factor})")),
                )
            }
            Mode::Rate { asked, misses, .. } if ours && asked == target => {
                let note = (misses > 0).then(|| format!("le jeu a pris {target} ms par minute"));
                self.mode = Mode::Rate { asked, misses: 0, before: base };
                (Action::None, note)
            }
            // The slowdown was changed in the settings.
            Mode::Rate { .. } if ours => {
                self.mode = Mode::Rate { asked: target, misses: 0, before: base };
                (Action::SetMsPerMinute(target), Some(format!("demande {target} (x{factor})")))
            }
            Mode::Rate { misses, before, .. } if misses + 1 >= MAX_MISSES => {
                self.give_up(factor, current, before, now)
            }
            Mode::Rate { misses, before, .. } => {
                let before = if misses == 0 { known.unwrap_or(base) } else { before };
                self.mode = Mode::Rate { asked: target, misses: misses + 1, before };
                (
                    Action::SetMsPerMinute(target),
                    Some(format!("le jeu passe a {base} ms par minute, demande {target} (x{factor})")),
                )
            }
            Mode::Pauses { .. } | Mode::Refused { .. } => (Action::None, None),
        }
    }

    /// Called every frame. In pause mode, switches between running and paused.
    pub fn frame(&mut self, factor: f32, now: u64) -> Action {
        let (Some(base), Mode::Pauses { paused, since }) = (self.base, self.mode) else {
            return Action::None;
        };
        if factor <= 1.0 && !paused {
            return Action::None;
        }
        let run = base.max(1) as u64;
        let hold = (base as f32 * (factor - 1.0)).max(0.0) as u64;
        let span = if paused { hold } else { run };
        if now.saturating_sub(since) < span {
            return Action::None;
        }
        self.mode = Mode::Pauses { paused: !paused, since: now };
        Action::Pause(!paused)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_mode_sets_target_and_accepts_it() {
        let mut c = Clock::new();
        assert_eq!(c.check(2.0, 2000, 0).0, Action::SetMsPerMinute(4007));
        assert_eq!(c.check(2.0, 4007, 500).0, Action::None);
        assert!(!c.using_pauses());
        assert_eq!(c.base(), Some(2000));
    }

    #[test]
    fn the_slowdown_follows_the_speed_the_game_chooses() {
        // As logged on 22/12/2026: 2500 while loading, then 5000 in play.
        let mut c = Clock::new();
        assert_eq!(c.check(1.5, 2500, 0).0, Action::SetMsPerMinute(3757));
        assert_eq!(c.check(1.5, 5000, 500).0, Action::SetMsPerMinute(7507));
        assert_eq!(c.check(1.5, 7507, 1000).0, Action::None);
        // Another slowdown in the settings: still from the game's 5000.
        assert_eq!(c.check(3.0, 7507, 1500).0, Action::SetMsPerMinute(15007));
        assert_eq!(c.stop(), Action::SetMsPerMinute(5000));
    }

    #[test]
    fn a_game_speed_equal_to_the_slowed_one_is_noticed() {
        let mut c = Clock::new();
        assert_eq!(c.check(2.0, 2500, 0).0, Action::SetMsPerMinute(5007));
        assert_eq!(c.check(2.0, 5000, 500).0, Action::SetMsPerMinute(10007));
    }

    #[test]
    fn a_slowdown_left_by_a_hot_reload_does_not_add_up() {
        // Same settings: the speed left behind is the right one.
        let mut c = Clock::new();
        assert_eq!(c.check(4.5, 22507, 0).0, Action::None);
        assert_eq!(c.base(), Some(5000));
        let mut c = Clock::new();
        assert_eq!(c.check(4.5, 11257, 0).0, Action::None);
        assert_eq!(c.base(), Some(2500));
        // The settings or the hour changed meanwhile.
        assert_eq!(Clock::new().check(1.5, 22507, 0).0, Action::SetMsPerMinute(7507));
        assert_eq!(Clock::new().check(1.0, 22507, 0).0, Action::SetMsPerMinute(5000));
    }

    #[test]
    fn every_slowdown_is_recognised_after_a_hot_reload() {
        // 1.5 x 1.5 on 2500 gives 5625, not a multiple of 10; 1.23 can be typed in the ini.
        for slowdown in [1.5, 1.0, 2.0, 3.0, 4.0, 6.0, 10.0, 20.0, 1.23, 0.1, 0.25, 0.5] {
            for sunset in [1.0, 1.5, 2.0, 3.0, 4.0, 10.0, 1.37] {
                let factor: f32 = slowdown * sunset;
                if factor == 1.0 {
                    continue;
                }
                for base in GAME_SPEEDS {
                    let Action::SetMsPerMinute(left) = Clock::new().check(factor, base, 0).0 else {
                        panic!("nothing asked for x{factor} on {base}");
                    };
                    let mut c = Clock::new();
                    assert_eq!(c.check(factor, left, 0).0, Action::None, "x{factor} on {base}");
                    assert_eq!(c.base(), Some(base), "x{factor} on {base}");
                }
            }
        }
    }

    #[test]
    fn a_factor_under_one_speeds_time_up() {
        let mut c = Clock::new();
        assert_eq!(c.check(0.5, 5000, 0).0, Action::SetMsPerMinute(2507));
        assert_eq!(c.check(0.5, 2507, 500).0, Action::None);
        assert_eq!(c.base(), Some(5000));
        // The game changes its own speed: still twice as fast.
        assert_eq!(c.check(0.5, 2500, 1000).0, Action::SetMsPerMinute(1257));
        assert_eq!(c.check(1.0, 1257, 1500).0, Action::SetMsPerMinute(2500));
    }

    #[test]
    fn a_refused_faster_speed_gives_the_games_own_back() {
        // The game keeps at least 1000: that is a limit, not a speed it chose.
        let mut c = Clock::new();
        c.check(0.1, 5000, 0);
        c.check(0.1, 1000, 500);
        c.check(0.1, 1000, 1000);
        assert_eq!(c.check(0.1, 1000, 1500).0, Action::SetMsPerMinute(5000));
        assert_eq!(c.check(0.1, 5000, 2000), (Action::None, None));
        assert_eq!(c.frame(0.1, 60_000), Action::None);
        assert!(!c.using_pauses());
        // Another setting is tried, and slowing down still works.
        assert_eq!(c.check(2.0, 5000, 2500).0, Action::SetMsPerMinute(10007));
        assert_eq!(c.check(2.0, 10007, 3000).0, Action::None);
    }

    #[test]
    fn going_back_to_normal_keeps_a_speed_the_game_just_chose() {
        let mut c = Clock::new();
        c.check(2.0, 2500, 0);
        assert_eq!(c.check(1.0, 5000, 500).0, Action::None);
        assert_eq!(c.base(), Some(5000));
    }

    #[test]
    fn ignored_rate_falls_back_to_pauses() {
        let mut c = Clock::new();
        c.check(2.0, 2000, 0);
        c.check(2.0, 2000, 500);
        c.check(2.0, 2000, 1000);
        let (action, note) = c.check(2.0, 2000, 1500);
        assert_eq!(action, Action::SetMsPerMinute(2000));
        assert!(note.unwrap().contains("pauses"));
        assert!(c.using_pauses());
        // Runs one game minute (2000 ms), then holds for 2000 ms.
        assert_eq!(c.frame(2.0, 3000), Action::None);
        assert_eq!(c.frame(2.0, 3500), Action::Pause(true));
        assert_eq!(c.frame(2.0, 5000), Action::None);
        assert_eq!(c.frame(2.0, 5500), Action::Pause(false));
    }

    #[test]
    fn stopping_gives_back_only_a_speed_the_mod_changed() {
        let mut c = Clock::new();
        assert_eq!(c.stop(), Action::None); // nothing read yet
        c.check(1.0, 2000, 0);
        assert_eq!(c.stop(), Action::None); // slowdown 1: speed untouched
        c.check(2.0, 2000, 500);
        assert_eq!(c.stop(), Action::SetMsPerMinute(2000));
    }

    #[test]
    fn back_to_normal_undoes_what_was_done() {
        let mut c = Clock::new();
        c.check(3.0, 2000, 0);
        assert_eq!(c.check(1.0, 6007, 500).0, Action::SetMsPerMinute(2000));
        assert_eq!(c.check(1.0, 2000, 1000).0, Action::None);
    }
}
