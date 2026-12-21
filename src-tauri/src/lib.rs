mod commands;
mod errors;
mod services;

use commands::*;
use tauri::{Builder, Manager, Runtime};

fn register<R: Runtime>(builder: Builder<R>) -> Builder<R> {
    builder.invoke_handler(tauri::generate_handler![
        validate_url,
        media_metadata,
        open_source,
        paste_url,
        output_directory,
        select_directory,
        select_file,
        start_conversion,
        cancel_conversion,
        history,
        delete_history,
        open_folder
    ])
}
pub fn run() {
    let app = register(Builder::default())
        .setup(|app| {
            let data = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&data)?;
            let output = app
                .path()
                .download_dir()
                .ok()
                .filter(|d| d.is_dir())
                .unwrap_or(app.path().home_dir()?);
            app.manage(Desktop::new(output, data.join("history.sqlite3")));
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.state::<Desktop>().defer_exit() {
                    api.prevent_close()
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("Unable to launch AudioForge");
    app.run(|app, event| {
        if let tauri::RunEvent::ExitRequested { api, .. } = event {
            if app.state::<Desktop>().defer_exit() {
                api.prevent_exit()
            }
        }
    })
}
