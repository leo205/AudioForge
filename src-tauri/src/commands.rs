use crate::{
    errors::{Error, Result},
    services::{
        audio_converter::{convert, Request},
        history::{Entry, History},
        media_source,
        metadata::{inspect, Source},
        process,
    },
};
use serde::Serialize;
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, MutexGuard,
    },
};
use tauri::{AppHandle, Emitter, Manager, Runtime, State};

#[derive(Default)]
struct Session {
    directory: PathBuf,
    selected: Option<Source>,
    last_output: Option<PathBuf>,
    active: Option<(u32, Arc<AtomicBool>)>,
    closing: bool,
}
pub struct Desktop {
    session: Mutex<Session>,
    db: History,
}
impl Desktop {
    pub fn new(directory: PathBuf, db: PathBuf) -> Self {
        Self {
            session: Mutex::new(Session {
                directory,
                ..Default::default()
            }),
            db: History(db),
        }
    }
    fn lock(&self) -> Result<MutexGuard<'_, Session>> {
        self.session.lock().map_err(|_| Error::Internal)
    }
    pub fn defer_exit(&self) -> bool {
        if let Ok(mut session) = self.lock() {
            if let Some((_, flag)) = &session.active {
                flag.store(true, Ordering::Release);
                session.closing = true;
                return true;
            }
        }
        false
    }
}

async fn worker<T: Send + 'static>(run: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> {
    tauri::async_runtime::spawn_blocking(run)
        .await
        .map_err(|_| Error::Internal)?
}

#[tauri::command]
pub fn validate_url(url: String) -> Result<Source> {
    media_source::validate(&url)
}
#[tauri::command]
pub async fn media_metadata(state: State<'_, Desktop>, url: String) -> Result<Source> {
    let source = worker(move || media_source::preview(&url)).await?;
    state.lock()?.selected = Some(source.clone());
    Ok(source)
}
#[tauri::command]
pub async fn open_source(url: String) -> Result<()> {
    worker(move || media_source::open_official(&url)).await
}
#[tauri::command]
pub fn paste_url() -> Result<String> {
    let value = arboard::Clipboard::new()
        .and_then(|mut c| c.get_text())
        .map_err(|_| Error::Clipboard)?;
    if value.trim().is_empty() || value.len() > 2048 {
        return Err(Error::InvalidUrl);
    }
    Ok(value)
}
#[tauri::command]
pub fn output_directory(state: State<'_, Desktop>) -> Result<PathBuf> {
    Ok(state.lock()?.directory.clone())
}
#[tauri::command]
pub async fn select_directory(state: State<'_, Desktop>) -> Result<Option<PathBuf>> {
    let initial = state.lock()?.directory.clone();
    let Some(file) = rfd::AsyncFileDialog::new()
        .set_directory(initial)
        .pick_folder()
        .await
    else {
        return Ok(None);
    };
    let path = file.path().to_owned();
    if !path.is_absolute() || !path.is_dir() || path.to_str().is_none() {
        return Err(Error::Directory);
    }
    state.lock()?.directory = path.clone();
    Ok(Some(path))
}
#[tauri::command]
pub async fn select_file(state: State<'_, Desktop>, url: Option<String>) -> Result<Option<Source>> {
    let linked = match url {
        Some(url) => Some(
            state
                .lock()?
                .selected
                .clone()
                .filter(|s| s.url.as_ref() == Some(&url))
                .ok_or(Error::InvalidUrl)?,
        ),
        None => None,
    };
    let Some(file) = rfd::AsyncFileDialog::new()
        .add_filter(
            "Audio and video",
            &[
                "mp3", "mp4", "m4a", "m4v", "wav", "flac", "aac", "ogg", "oga", "opus", "mov",
                "mkv", "avi", "webm", "aiff", "aif", "wma", "wmv", "mpeg", "mpg", "ts", "flv",
                "caf", "3gp", "amr", "ape", "ac3",
            ],
        )
        .pick_file()
        .await
    else {
        return Ok(None);
    };
    let path = file.path().to_owned();
    let source = worker(move || inspect(&path, linked)).await?;
    state.lock()?.selected = Some(source.clone());
    Ok(Some(source))
}

#[derive(Clone, Serialize)]
struct Progress {
    job: u32,
    percent: Option<u8>,
}
#[derive(Serialize)]
pub struct Saved {
    path: PathBuf,
    warning: Option<String>,
}

#[tauri::command]
pub async fn start_conversion<R: Runtime>(
    app: AppHandle<R>,
    job: u32,
    format: String,
    quality: String,
) -> Result<Saved> {
    let desktop = app.state::<Desktop>();
    let cancelled = Arc::new(AtomicBool::new(false));
    let (source, directory) = {
        let mut session = desktop.lock()?;
        if session.active.is_some() {
            return Err(Error::Busy);
        }
        let source = session
            .selected
            .clone()
            .filter(|s| s.filename.is_some())
            .ok_or(Error::Input)?;
        session.active = Some((job, cancelled.clone()));
        (source, session.directory.clone())
    };
    let db = desktop.db.clone();
    let handle = app.clone();
    let result = worker(move || {
        let request = Request {
            source: &source,
            directory: &directory,
            format: &format,
            quality: &quality,
        };
        let output = convert(&request, |command| {
            process::run(command, source.duration, &cancelled, |percent| {
                let _ = handle.emit("conversion-progress", Progress { job, percent });
            })
        });
        let warning = db
            .record(&request, &output)
            .err()
            .map(|_| "Audio saved, but the history entry could not be written.".into());
        let path = output?;
        let _ = handle.emit(
            "conversion-progress",
            Progress {
                job,
                percent: Some(100),
            },
        );
        Ok(Saved { path, warning })
    })
    .await;
    let closing = {
        let mut session = desktop.lock()?;
        session.active = None;
        if let Ok(saved) = &result {
            session.last_output = saved.path.parent().map(|p| p.to_owned())
        }
        session.closing
    };
    if closing {
        app.exit(0)
    }
    result
}
#[tauri::command]
pub fn cancel_conversion(state: State<'_, Desktop>, job: u32) -> Result<()> {
    if let Some((id, flag)) = &state.lock()?.active {
        if *id == job {
            flag.store(true, Ordering::Release)
        }
    }
    Ok(())
}
#[tauri::command]
pub async fn history(state: State<'_, Desktop>) -> Result<Vec<Entry>> {
    let db = state.db.clone();
    worker(move || db.list()).await
}
#[tauri::command]
pub async fn delete_history(state: State<'_, Desktop>, id: Option<i64>) -> Result<()> {
    let db = state.db.clone();
    worker(move || db.remove(id)).await
}
#[tauri::command]
pub async fn open_folder(state: State<'_, Desktop>, id: Option<i64>) -> Result<()> {
    let db = state.db.clone();
    let last = state.lock()?.last_output.clone();
    worker(move || {
        let folder = match id {
            Some(id) => db.folder(id)?,
            None => last.ok_or(Error::Open)?,
        };
        if !folder.is_absolute() || !folder.is_dir() {
            return Err(Error::Open);
        }
        open::that(folder).map_err(|_| Error::Open)
    })
    .await
}

#[cfg(test)]
#[path = "../tests/ipc/mod.rs"]
mod ipc;
