# Pomodoro

A desktop Pomodoro timer built with Rust and GPUI, with optional ambient sounds.

## Run

Install a recent Rust toolchain with Cargo, then run from the project directory:

```sh
cargo run --locked
```

Run the unit tests with `cargo test --locked`.

## Use

Start or pause the timer, reset the current phase, and adjust the focus and break durations while the timer is stopped. The defaults are 25 minutes of focus, a 5-minute short break, and a 15-minute long break after four focus sessions. Start each new phase manually.

Select rain, wind, wave, or fire for a looping ambient sound, or mute audio using the sound control.

## Assets

The app looks for assets in `FOCUS_ASSETS`, then an `assets` directory next to the executable, then the project's `assets` directory. When distributing the executable, include the `assets` directory beside it or set `FOCUS_ASSETS` to its location. Ambient audio requires an audio output device and the corresponding MP3 files in `assets/sounds/`.