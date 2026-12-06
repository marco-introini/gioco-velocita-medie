#[cfg(not(test))]
use rodio::DeviceSinkBuilder;
use rodio::{Decoder, MixerDeviceSink};
use std::io::Cursor;

const CORRECT_SOUND: &[u8] = include_bytes!("../assets/correct.wav");
const WRONG_SOUND: &[u8] = include_bytes!("../assets/wrong.wav");

#[derive(Clone, Copy)]
pub enum SoundEffect {
    Correct,
    Wrong,
}

pub struct AudioPlayer {
    output: Option<MixerDeviceSink>,
    muted: bool,
}

impl AudioPlayer {
    pub fn new() -> Self {
        // I test della logica non devono aprire dispositivi audio né produrre suoni.
        #[cfg(test)]
        {
            Self {
                output: None,
                muted: true,
            }
        }

        #[cfg(not(test))]
        {
            Self {
                output: DeviceSinkBuilder::open_default_sink().ok(),
                muted: false,
            }
        }
    }

    pub fn play(&self, effect: SoundEffect) {
        if self.muted {
            return;
        }

        let Some(output) = &self.output else {
            return;
        };
        let bytes = match effect {
            SoundEffect::Correct => CORRECT_SOUND,
            SoundEffect::Wrong => WRONG_SOUND,
        };

        // Il mixer riproduce l'effetto nel thread audio senza bloccare la GUI.
        if let Ok(source) = Decoder::new(Cursor::new(bytes)) {
            output.mixer().add(source);
        }
    }

    pub fn toggle_mute(&mut self) {
        if self.output.is_some() {
            self.muted = !self.muted;
        }
    }

    pub fn is_muted(&self) -> bool {
        self.muted
    }

    pub fn is_available(&self) -> bool {
        self.output.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_effects_are_valid_wav_files() {
        for bytes in [CORRECT_SOUND, WRONG_SOUND] {
            let decoder = Decoder::new(Cursor::new(bytes));
            assert!(decoder.is_ok());
        }
    }

    #[test]
    fn unavailable_audio_does_not_enable_mute_toggle() {
        let mut player = AudioPlayer::new();
        assert!(!player.is_available());
        assert!(player.is_muted());

        player.toggle_mute();
        assert!(player.is_muted());
        player.play(SoundEffect::Correct);
        player.play(SoundEffect::Wrong);
    }
}
