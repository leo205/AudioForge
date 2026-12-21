use super::*;
use serde_json::{json, Value};
use tauri::test::{get_ipc_response, mock_builder, mock_context, noop_assets, INVOKE_KEY};
use tauri::{ipc::CallbackFn, webview::InvokeRequest, WebviewWindowBuilder};

#[test]
fn command_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("history.sqlite");
    let sample = dir.path().join("sample.wav");
    assert!(crate::services::metadata::tool("ffmpeg")
        .unwrap()
        .args(["-v", "error", "-f", "lavfi", "-i", "sine=d=0.6"])
        .arg(&sample)
        .status()
        .unwrap()
        .success());
    let state = Desktop::new(dir.path().into(), db);
    state.lock().unwrap().selected = Some(inspect(&sample, None).unwrap());
    let app = crate::register(mock_builder())
        .manage(state)
        .build(mock_context(noop_assets()))
        .unwrap();
    let view = WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let invoke = |name: &str, body: Value| {
        get_ipc_response(
            &view,
            InvokeRequest {
                cmd: name.into(),
                callback: CallbackFn(0),
                error: CallbackFn(1),
                url: "tauri://localhost".parse().unwrap(),
                body: body.into(),
                headers: Default::default(),
                invoke_key: INVOKE_KEY.to_string(),
            },
        )
        .map(|result| result.deserialize::<Value>().unwrap())
    };
    assert!(invoke("validate_url", json!({"url":"https://example.org"})).is_err());
    assert_eq!(
        invoke("output_directory", json!({})).unwrap(),
        json!(dir.path())
    );
    assert_eq!(invoke("history", json!({})).unwrap(), json!([]));
    let saved = invoke(
        "start_conversion",
        json!({"job":1,"format":"MP3","quality":"128 kbps"}),
    )
    .unwrap();
    assert_eq!(saved["path"], json!(dir.path().join("sample.mp3")));
    let rows = invoke("history", json!({})).unwrap();
    assert_eq!(rows[0]["status"], "Completed");
    invoke("delete_history", json!({"id":rows[0]["id"]})).unwrap();
    assert_eq!(invoke("history", json!({})).unwrap(), json!([]));
    assert!(dir.path().join("sample.mp3").is_file());
}
