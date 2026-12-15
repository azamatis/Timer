use super::timer::{Timer, TimerEvent};
use crate::config;
use std::time::{Duration, Instant};

// work in focused sessions
// rest in between
// every x sessions there is a long break

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Focus,
    ShortBreak,
    LongBreak,
}

#[derive(Debug, Clone, Copy)]
struct Limits {
    min: u32,
    max: u32,
    step: u32,
}

impl Phase {
    fn limits(self) -> Limits {
        match self {
            Phase::Focus => Limits {
                min: 5,
                max: 90,
                step: 5,
            },
            Phase::ShortBreak => Limits {
                min: 1,
                max: 15,
                step: 1,
            },
            Phase::LongBreak => Limits {
                min: 5,
                max: 60,
                step: 5,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub focus_minutes: u32,
    pub short_break_minutes: u32,
    pub long_break_minutes: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            focus_minutes: config::DEFAULT_FOCUS_MINUTES,
            short_break_minutes: config::DEFAULT_SHORT_BREAK_MINUTES,
            long_break_minutes: config::DEFAULT_LONG_BREAK_MINUTES,
        }
    }
}

impl Settings {
    pub fn minutes(&self, phase: Phase) -> u32 {
        match phase {
            Phase::Focus => self.focus_minutes,
            Phase::ShortBreak => self.short_break_minutes,
            Phase::LongBreak => self.long_break_minutes,
        }
    }

    fn set_minutes(&mut self, phase: Phase, minutes: u32) {
        match phase {
            Phase::Focus => self.focus_minutes = minutes,
            Phase::ShortBreak => self.short_break_minutes = minutes,
            Phase::LongBreak => self.long_break_minutes = minutes,
        }
    }

    pub fn duration(&self, phase: Phase) -> Duration {
        Duration::from_secs(self.minutes(phase) as u64 * config::SECONDS_PER_MINUTE)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhaseChange {
    pub finished: Phase,
    pub next: Phase,
}

pub struct Pomodoro {
    settings: Settings,
    sessions_per_cycle: u32,
    phase: Phase,
    timer: Timer,
    completed: u32,
}

impl Pomodoro {
    pub fn new(settings: Settings, sessions_per_cycle: u32) -> Self {
        Self {
            timer: Timer::new(settings.duration(Phase::Focus)),
            settings,
            sessions_per_cycle,
            phase: Phase::Focus,
            completed: 0,
        }
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn minutes(&self, phase: Phase) -> u32 {
        self.settings.minutes(phase)
    }

    pub fn completed(&self) -> u32 {
        self.completed
    }

    pub fn sessions_per_cycle(&self) -> u32 {
        self.sessions_per_cycle
    }

    pub fn is_running(&self) -> bool {
        self.timer.is_running()
    }

    pub fn remaining(&self, now: Instant) -> Duration {
        self.timer.remaining(now)
    }

    pub fn start(&mut self, now: Instant) {
        self.timer.start(now);
    }

    pub fn pause(&mut self, now: Instant) {
        self.timer.pause(now);
    }

    pub fn reset(&mut self) {
        self.timer.reset();
    }

    pub fn tick(&mut self, now: Instant) -> Option<PhaseChange> {
        if self.timer.tick(now) != TimerEvent::Completed {
            return None;
        }

        let finished = self.phase;
        let next = match finished {
            Phase::Focus => {
                self.completed += 1;
                if self.completed >= self.sessions_per_cycle {
                    Phase::LongBreak
                } else {
                    Phase::ShortBreak
                }
            }
            Phase::ShortBreak => Phase::Focus,
            Phase::LongBreak => {
                self.completed = 0;
                Phase::Focus
            }
        };

        self.phase = next;
        self.timer = Timer::new(self.settings.duration(next));
        Some(PhaseChange { finished, next })
    }

    pub fn adjust_minutes(&mut self, phase: Phase, steps: i32) {
        if self.timer.is_running() {
            return;
        }
        let limits = phase.limits();
        let wanted = self.settings.minutes(phase) as i32 + steps * limits.step as i32;
        let minutes = wanted.clamp(limits.min as i32, limits.max as i32) as u32;
        self.settings.set_minutes(phase, minutes);
        if phase == self.phase {
            self.timer.set_duration(self.settings.duration(phase));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn new_pomodoro() -> Pomodoro {
        Pomodoro::new(Settings::default(), 4)
    }

    // Run the current phase to its end and return the time it ended at, plus the change.
    fn finish_phase(pomodoro: &mut Pomodoro, now: Instant) -> (Instant, PhaseChange) {
        pomodoro.start(now);
        let end = now + pomodoro.remaining(now);
        let change = pomodoro.tick(end).expect("the phase should have ended");
        (end, change)
    }

    #[test]
    fn it_starts_in_focus_with_no_sessions_done() {
        let pomodoro = new_pomodoro();
        assert_eq!(pomodoro.phase(), Phase::Focus);
        assert_eq!(pomodoro.completed(), 0);
        assert!(!pomodoro.is_running());
    }

    #[test]
    fn a_focus_session_counts_and_is_followed_by_a_short_break() {
        let mut pomodoro = new_pomodoro();
        let (_, change) = finish_phase(&mut pomodoro, Instant::now());
        assert_eq!(
            change,
            PhaseChange {
                finished: Phase::Focus,
                next: Phase::ShortBreak
            }
        );
        assert_eq!(pomodoro.completed(), 1);
    }

    #[test]
    fn the_next_phase_waits_for_the_user_to_press_start() {
        let mut pomodoro = new_pomodoro();
        finish_phase(&mut pomodoro, Instant::now());
        assert!(!pomodoro.is_running());
    }

    #[test]
    fn a_short_break_leads_back_to_focus() {
        let mut pomodoro = new_pomodoro();
        let (now, _) = finish_phase(&mut pomodoro, Instant::now());
        let (_, change) = finish_phase(&mut pomodoro, now);
        assert_eq!(
            change,
            PhaseChange {
                finished: Phase::ShortBreak,
                next: Phase::Focus
            }
        );
        assert_eq!(pomodoro.completed(), 1);
    }

    #[test]
    fn the_fourth_focus_session_earns_a_long_break_and_the_cycle_restarts() {
        let mut pomodoro = new_pomodoro();
        let mut now = Instant::now();

        // Three focus sessions, each followed by a short break.
        for _ in 0..3 {
            now = finish_phase(&mut pomodoro, now).0; // focus
            assert_eq!(pomodoro.phase(), Phase::ShortBreak);
            now = finish_phase(&mut pomodoro, now).0; // short break
        }

        // The fourth focus session leads to the long break.
        let (now, change) = finish_phase(&mut pomodoro, now);
        assert_eq!(change.next, Phase::LongBreak);
        assert_eq!(pomodoro.completed(), 4);

        // Finishing the long break empties the dots and starts over.
        let (_, change) = finish_phase(&mut pomodoro, now);
        assert_eq!(
            change,
            PhaseChange {
                finished: Phase::LongBreak,
                next: Phase::Focus
            }
        );
        assert_eq!(pomodoro.completed(), 0);
    }

    #[test]
    fn reset_restarts_the_current_phase_but_keeps_the_dots() {
        let mut pomodoro = new_pomodoro();
        let t0 = Instant::now();
        let (now, _) = finish_phase(&mut pomodoro, t0); // now in a short break, 1 dot
        pomodoro.start(now);
        pomodoro.pause(now + Duration::from_secs(2));
        pomodoro.reset();
        assert_eq!(
            pomodoro.remaining(now),
            Settings::default().duration(Phase::ShortBreak)
        );
        assert_eq!(pomodoro.completed(), 1);
    }

    #[test]
    fn times_cannot_be_changed_while_the_timer_is_running() {
        let mut pomodoro = new_pomodoro();
        pomodoro.start(Instant::now());
        pomodoro.adjust_minutes(Phase::Focus, 1);
        assert_eq!(
            pomodoro.minutes(Phase::Focus),
            config::DEFAULT_FOCUS_MINUTES
        );
    }

    #[test]
    fn changing_the_current_phase_updates_the_clock() {
        let mut pomodoro = new_pomodoro();
        pomodoro.adjust_minutes(Phase::Focus, 1); // one step is +5 minutes
        assert_eq!(
            pomodoro.minutes(Phase::Focus),
            config::DEFAULT_FOCUS_MINUTES + 5
        );
        let expected = Duration::from_secs(
            (config::DEFAULT_FOCUS_MINUTES as u64 + 5) * config::SECONDS_PER_MINUTE,
        );
        assert_eq!(pomodoro.remaining(Instant::now()), expected);
    }

    #[test]
    fn changing_another_phase_leaves_the_clock_alone() {
        let mut pomodoro = new_pomodoro();
        let before = pomodoro.remaining(Instant::now());
        pomodoro.adjust_minutes(Phase::ShortBreak, 1);
        assert_eq!(
            pomodoro.minutes(Phase::ShortBreak),
            config::DEFAULT_SHORT_BREAK_MINUTES + 1
        );
        assert_eq!(pomodoro.remaining(Instant::now()), before);
    }

    #[test]
    fn times_stay_within_their_limits() {
        let mut pomodoro = new_pomodoro();
        pomodoro.adjust_minutes(Phase::Focus, -100);
        assert_eq!(pomodoro.minutes(Phase::Focus), 5);
        pomodoro.adjust_minutes(Phase::Focus, 100);
        assert_eq!(pomodoro.minutes(Phase::Focus), 90);
    }
}
