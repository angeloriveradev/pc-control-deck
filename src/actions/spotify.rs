use super::{input, ActionPlugin};
use slint::SharedString;
use std::process::Command;

pub fn actions() -> Vec<Box<dyn ActionPlugin>> {
    vec![
        Box::new(SpotifyOpen),
        Box::new(SpotifyPlayPause),
        Box::new(SpotifyNext),
        Box::new(SpotifyPrev),
    ]
}

const COLOR: (u8, u8, u8) = (34, 197, 94);

struct SpotifyOpen;
impl ActionPlugin for SpotifyOpen {
    fn id(&self) -> &'static str { "spotify_open" }
    fn label(&self) -> &'static str { "Abrir Spotify" }
    fn subtitle(&self) -> &'static str { "Iniciar aplicación" }
    fn category(&self) -> &'static str { "apps" }
    fn group(&self) -> &'static str { "Spotify" }
    fn color(&self) -> (u8, u8, u8) { COLOR }
    fn execute(&self) -> Result<SharedString, String> {
        Command::new("cmd")
            .args(["/C", "start", "", "spotify:"])
            .spawn()
            .map_err(|e| format!("No se pudo abrir Spotify: {}", e))?;

        Ok(SharedString::from("Abriendo Spotify..."))
    }
}

struct SpotifyPlayPause;
impl ActionPlugin for SpotifyPlayPause {
    fn id(&self) -> &'static str { "spotify_play_pause" }
    fn label(&self) -> &'static str { "Play / Pause" }
    fn subtitle(&self) -> &'static str { "Media Play/Pause" }
    fn category(&self) -> &'static str { "apps" }
    fn group(&self) -> &'static str { "Spotify" }
    fn color(&self) -> (u8, u8, u8) { COLOR }
    fn execute(&self) -> Result<SharedString, String> {
        input::send_key(input::VK_MEDIA_PLAY_PAUSE)?;
        Ok(SharedString::from("Spotify: Play / Pause"))
    }
}

struct SpotifyNext;
impl ActionPlugin for SpotifyNext {
    fn id(&self) -> &'static str { "spotify_next" }
    fn label(&self) -> &'static str { "Siguiente" }
    fn subtitle(&self) -> &'static str { "Media Next" }
    fn category(&self) -> &'static str { "apps" }
    fn group(&self) -> &'static str { "Spotify" }
    fn color(&self) -> (u8, u8, u8) { COLOR }
    fn execute(&self) -> Result<SharedString, String> {
        input::send_key(input::VK_MEDIA_NEXT_TRACK)?;
        Ok(SharedString::from("Spotify: Siguiente canción"))
    }
}

struct SpotifyPrev;
impl ActionPlugin for SpotifyPrev {
    fn id(&self) -> &'static str { "spotify_prev" }
    fn label(&self) -> &'static str { "Anterior" }
    fn subtitle(&self) -> &'static str { "Media Prev" }
    fn category(&self) -> &'static str { "apps" }
    fn group(&self) -> &'static str { "Spotify" }
    fn color(&self) -> (u8, u8, u8) { COLOR }
    fn execute(&self) -> Result<SharedString, String> {
        input::send_key(input::VK_MEDIA_PREV_TRACK)?;
        Ok(SharedString::from("Spotify: Canción anterior"))
    }
}