use crate::errors::{Error, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Serialize;
use serde_json::Value;
use std::{
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Clone, Debug, Default, Serialize)]
pub struct Source {
    pub title: String,
    pub url: Option<String>,
    pub provider: Option<String>,
    pub thumbnail: Option<String>,
    pub filename: Option<String>,
    pub duration: Option<f64>,
    pub bitrate: Option<u64>,
    #[serde(skip)]
    pub input: PathBuf,
}

pub fn tool(name: &str) -> Result<Command> {
    let exe = std::env::current_exe().map_err(|_| Error::Dependency)?;
    let folder = exe.parent().ok_or(Error::Dependency)?;
    #[cfg(test)]
    let folder = folder
        .ancestors()
        .find(|dir| dir.ends_with("release") || dir.ends_with("debug"))
        .ok_or(Error::Dependency)?;
    let binary = folder.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    if !binary.is_file() {
        return Err(Error::Dependency);
    }
    #[allow(unused_mut)]
    let mut command = Command::new(binary);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    Ok(command)
}

// No playlists, remote protocols, concat scripts or arbitrary demuxers.
pub fn media_input(command: &mut Command, input: &Path) {
    command.args(["-protocol_whitelist","file","-format_whitelist","mov,mp4,m4a,3gp,3g2,mj2,matroska,webm,avi,mp3,flac,wav,ogg,aac,aiff,asf,flv,mpeg,mpegts,ac3,eac3,caf,wv,ape,amr","-i"]).arg(input);
}
fn thumbnail(input: &Path) -> Option<String> {
    let mut cmd = tool("ffmpeg").ok()?;
    cmd.args(["-nostdin", "-v", "error"]);
    media_input(&mut cmd, input);
    let output = cmd
        .args([
            "-an",
            "-frames:v",
            "1",
            "-vf",
            "scale=192:108:force_original_aspect_ratio=decrease",
            "-c:v",
            "mjpeg",
            "-f",
            "image2pipe",
            "pipe:1",
        ])
        .output()
        .ok()?;
    (output.status.success() && !output.stdout.is_empty())
        .then(|| format!("data:image/jpeg;base64,{}", STANDARD.encode(output.stdout)))
}
pub fn inspect(path: &Path, linked: Option<Source>) -> Result<Source> {
    let input = path.canonicalize().map_err(|_| Error::Input)?;
    if !input.is_file() {
        return Err(Error::Input);
    }
    let mut cmd = tool("ffprobe")?;
    cmd.args([
        "-v",
        "error",
        "-show_entries",
        "stream=codec_type,codec_name,bit_rate:format=duration:format_tags=title",
        "-of",
        "json",
    ]);
    media_input(&mut cmd, &input);
    let output = cmd.output().map_err(|_| Error::Dependency)?;
    if !output.status.success() {
        return Err(Error::NoAudio);
    }
    let data: Value = serde_json::from_slice(&output.stdout).map_err(|_| Error::NoAudio)?;
    let streams = data["streams"].as_array().ok_or(Error::NoAudio)?;
    let audio = streams
        .iter()
        .find(|s| s["codec_type"] == "audio")
        .ok_or(Error::NoAudio)?;
    let mut source = linked.unwrap_or_default();
    if source.title.is_empty() {
        source.title = data["format"]["tags"]["title"]
            .as_str()
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .or_else(|| input.file_stem()?.to_str())
            .unwrap_or("Audio")
            .chars()
            .take(300)
            .collect();
    }
    if source.thumbnail.is_none() && streams.iter().any(|s| s["codec_type"] == "video") {
        source.thumbnail = thumbnail(&input)
    }
    source.bitrate = match audio["codec_name"].as_str() {
        Some("mp3" | "aac" | "opus" | "vorbis") => {
            audio["bit_rate"].as_str().and_then(|s| s.parse().ok())
        }
        _ => None,
    };
    source.duration = data["format"]["duration"]
        .as_str()
        .and_then(|s| s.parse::<f64>().ok())
        .filter(|v| v.is_finite() && *v > 0.);
    source.filename = Some(
        input
            .file_name()
            .ok_or(Error::Input)?
            .to_string_lossy()
            .into_owned(),
    );
    source.input = input;
    Ok(source)
}
