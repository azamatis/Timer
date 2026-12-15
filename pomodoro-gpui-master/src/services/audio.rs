// audio service
// mp3 loops are being played here

use crate::domain::sound::Sound;
use rodio::{Decoder, OutputStream, Sink, Source};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::thread::JoinHandle;
use tracing::{error, info, warn};

const DEFAULT_VOLUME: f32 = 1.0;

fn effective_volume(volume: f32, muted: bool) -> f32 {
    if muted { 0.0 } else { volume }
}

fn file_name(sound: Sound) -> &'static str {
    match sound {
        // The rain loop.
        Sound::Rain => "rain.mp3",
        // The wind loop.
        Sound::Wind => "wind.mp3",
        // The wave loop.
        Sound::Wave => "wave.mp3",
        // The fire loop.
        Sound::Fire => "fire.mp3",
    }
}

enum AudioCommand {
    Play(Sound),
    Stop,
    SetMuted(bool),
    Shutdown,
}

pub struct AudioEngine {
    tx: Sender<AudioCommand>,
    thread: Option<JoinHandle<()>>,
}

impl AudioEngine {
    pub fn new(sounds_dir: PathBuf) -> Self {
        let (tx, rx) = mpsc::channel();

        let thread = thread::Builder::new()
            .name("audio".into())
            .spawn(move || run_audio_thread(rx, sounds_dir))
            .map_err(|err| error!("could not start the audio thread: {err}"))
            .ok();

        Self { tx, thread }
    }

    pub fn play(&self, sound: Sound) {
        self.send(AudioCommand::Play(sound));
    }

    pub fn stop(&self) {
        self.send(AudioCommand::Stop);
    }

    pub fn set_muted(&self, muted: bool) {
        self.send(AudioCommand::SetMuted(muted));
    }

    fn send(&self, command: AudioCommand) {
        if self.tx.send(command).is_err() {
            warn!("the audio thread is not running, command dropped")
        }
    }
}

impl Drop for AudioEngine {
    fn drop(&mut self) {
        let _ = self.tx.send(AudioCommand::Shutdown);
        if let Some(handle) = self.thread.take()
            && handle.join().is_err() {
                warn!("the audio thread has panicked")

        }
    }
}

fn run_audio_thread(rx: Receiver<AudioCommand>, sounds_dir: PathBuf) {
    let (_stream, handle) = match OutputStream::try_default() {
        Ok(pair) => pair,
        Err(err) => {
            error!("audio disabled, no output device {err}");
            return;
        }
    };

    let sink = match Sink::try_new(&handle) {
        Ok(sink) => sink,
        Err(err) => {
            error!("audio disabled, could not create sink {err}");
            return;
        }
    };

    let volume = DEFAULT_VOLUME;
    let mut muted = false;
    sink.set_volume(effective_volume(volume, muted));

    for command in rx {
        match command {
            AudioCommand::Play(sound) => play(&sink, &sounds_dir, sound),
            AudioCommand::Stop => sink.clear(),
            AudioCommand::SetMuted(value) => {
                muted = value;
                sink.set_volume(effective_volume(volume, muted))
            }
            AudioCommand::Shutdown => break,
        }
    }
    info!("audio thread stopped")
}

fn play(sink: &Sink, sounds_dir: &Path, sound: Sound) {
    let path = sounds_dir.join(file_name(sound));

    let file = match File::open(&path) {
        Ok(file) => file,
        Err(err) => {
            error!("cannot open: {} : err {err}", path.display());
            return;
        }
    };

    let source = match Decoder::new(BufReader::new(file)) {
        Ok(source) => source,
        Err(err) => {
            error!("cannot decode {}: {err}", path.display());
            return;
        }
    };

    sink.clear();
    sink.append(source.buffered().repeat_infinite());
    sink.play();
    info!("playing {}", path.display())
}
