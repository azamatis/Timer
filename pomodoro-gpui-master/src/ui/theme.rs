use crate::domain::pomodoro::Phase;

pub const BG: u32 = 0xf4f1ff; // page background
pub const SURFACE: u32 = 0xffffff; // cards and buttons
pub const SURFACE_HOVER: u32 = 0xf0edff;
pub const ACCENT_SOFT: u32 = 0xeeeaff; // tint behind a selected item
pub const RING_FILL: u32 = 0xefecff; // inside of the timer circle
pub const INK: u32 = 0x14142b; // main text
pub const MUTED: u32 = 0x8a8aa3; // secondary text
pub const LINE: u32 = 0xe3e0f5; // borders and empty dots

pub fn phase_accent(phase: Phase) -> u32 {
    match phase {
        Phase::Focus => 0x6c4cf5,
        Phase::ShortBreak => 0x2fa88a,
        Phase::LongBreak => 0x3b82f6,
    }
}

pub fn phase_label(phase: Phase) -> &'static str {
    match phase {
        Phase::Focus => "Focus",
        Phase::ShortBreak => "Short break",
        Phase::LongBreak => "Long break",
    }
}
