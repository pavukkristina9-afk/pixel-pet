#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Serialize;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSessionManager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus,
};

#[derive(Serialize)]
struct MediaInfo {
    title: String,
    artist: String,
    playing: bool,
}

#[tauri::command]
fn get_media_info() -> MediaInfo {
    let fallback = MediaInfo {
        title: "Нет активного трека".into(),
        artist: "Включи музыку".into(),
        playing: false,
    };

    let Ok(op) = GlobalSystemMediaTransportControlsSessionManager::RequestAsync() else { return fallback; };
    let Ok(manager) = op.get() else { return fallback; };
    let Ok(session) = manager.GetCurrentSession() else { return fallback; };

    let playing = session
        .GetPlaybackInfo()
        .map(|info| info.PlaybackStatus().unwrap_or(GlobalSystemMediaTransportControlsSessionPlaybackStatus::Closed) == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing)
        .unwrap_or(false);

    if let Ok(props_op) = session.TryGetMediaPropertiesAsync() {
        if let Ok(props) = props_op.get() {
            let title = props.Title().map(|s| s.to_string()).unwrap_or_default();
            let artist = props.Artist().map(|s| s.to_string()).unwrap_or_default();
            if !title.is_empty() {
                return MediaInfo { title, artist, playing };
            }
        }
    }
    fallback
}

#[tauri::command]
fn media_action(action: String) {
    let Ok(op) = GlobalSystemMediaTransportControlsSessionManager::RequestAsync() else { return; };
    let Ok(manager) = op.get() else { return; };
    let Ok(session) = manager.GetCurrentSession() else { return; };

    match action.as_str() {
        "toggle" => { let _ = session.TryTogglePlayPauseAsync(); }
        "next" => { let _ = session.TrySkipNextAsync(); }
        "prev" => { let _ = session.TrySkipPreviousAsync(); }
        _ => {}
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![get_media_info, media_action])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
