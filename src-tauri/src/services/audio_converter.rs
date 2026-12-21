use super::metadata::{media_input, tool, Source};
use crate::errors::{output_error, Error, Result};
use std::{
    path::{Path, PathBuf},
    process::Command,
};

fn codec(format: &str, quality: &str) -> Result<(&'static str, Vec<String>)> {
    let (codec, rates): (&str, &[u32]) = match format {
        "MP3" => ("libmp3lame", &[128, 192, 256, 320]),
        "AAC" | "M4A" => ("aac", &[96, 128, 192, 256]),
        "OGG" => ("libvorbis", &[96, 128, 192, 256]),
        "Opus" => ("libopus", &[64, 96, 128, 160, 192]),
        "WAV" => {
            return Ok((
                match quality {
                    "16-bit PCM" => "pcm_s16le",
                    "24-bit PCM" => "pcm_s24le",
                    "32-bit float" => "pcm_f32le",
                    _ => return Err(Error::Format),
                },
                vec![],
            ))
        }
        "FLAC" => {
            return match quality {
                "Level 0" | "Level 5" | "Level 8" => Ok((
                    "flac",
                    vec!["-compression_level".into(), quality[6..].into()],
                )),
                _ => Err(Error::Format),
            }
        }
        _ => return Err(Error::Format),
    };
    let rate = rates
        .iter()
        .find(|r| quality == format!("{r} kbps"))
        .ok_or(Error::Format)?;
    let mut args = vec!["-b:a".into(), format!("{rate}k")];
    if matches!(format, "MP3" | "OGG" | "Opus") {
        args.extend(["-ar".into(), "48000".into()]);
    }
    if format == "OGG" {
        args.extend(["-ac".into(), "2".into()])
    }
    Ok((codec, args))
}

pub fn filename(title: &str) -> String {
    let filtered: String = title
        .chars()
        .map(|c| {
            if c.is_control()
                || "<>:\"/\\|?*".contains(c)
                || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
            {
                '_'
            } else {
                c
            }
        })
        .take(56)
        .collect();
    let stem = filtered.trim_matches([' ', '.']);
    let base = stem
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();
    if stem.is_empty() {
        return "Audio".into();
    }
    if matches!(
        base.as_str(),
        "CON" | "AUX" | "PRN" | "NUL" | "CONIN$" | "CONOUT$"
    ) || (["COM", "LPT"].iter().any(|p| base.starts_with(p)) && base.len() == 4)
    {
        return format!("_{stem}");
    }
    stem.to_owned()
}
pub struct Request<'a> {
    pub source: &'a Source,
    pub directory: &'a Path,
    pub format: &'a str,
    pub quality: &'a str,
}
pub fn convert(request: &Request, run: impl FnOnce(Command) -> Result<()>) -> Result<PathBuf> {
    let Request {
        source,
        directory,
        format,
        quality,
    } = *request;
    let (encoder, args) = codec(format, quality)?;
    if !source.input.is_file() {
        return Err(Error::Input);
    }
    if !directory.is_dir() {
        return Err(Error::Directory);
    }
    let ext = format.to_ascii_lowercase();
    let output = directory.join(format!("{}.{ext}", filename(&source.title)));
    if output.try_exists().map_err(output_error)? {
        return Err(Error::Duplicate);
    }
    let work = tempfile::Builder::new()
        .prefix(".audioforge-")
        .tempdir_in(directory)
        .map_err(output_error)?;
    let file = tempfile::Builder::new()
        .suffix(&format!(".{ext}"))
        .tempfile_in(work.path())
        .map_err(output_error)?;
    let mut cmd = tool("ffmpeg")?;
    cmd.args([
        "-hide_banner",
        "-nostdin",
        "-v",
        "error",
        "-xerror",
        "-y",
        "-progress",
        "pipe:1",
        "-nostats",
    ]);
    media_input(&mut cmd, &source.input);
    cmd.args([
        "-map",
        "0:a:0",
        "-vn",
        "-sn",
        "-dn",
        "-map_metadata",
        "-1",
        "-map_chapters",
        "-1",
        "-c:a",
        encoder,
    ])
    .args(args)
    .arg(file.path());
    run(cmd)?;
    file.as_file().sync_all().map_err(output_error)?;
    if file.as_file().metadata().map_err(output_error)?.len() == 0 {
        return Err(Error::Conversion);
    }
    file.persist_noclobber(&output)
        .map_err(|e| output_error(e.error))?;
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::metadata::inspect;
    #[test]
    fn all_formats() {
        let root = tempfile::tempdir().unwrap();
        let sample = root.path().join("demo clip.mp4");
        assert!(tool("ffmpeg")
            .unwrap()
            .args([
                "-v",
                "error",
                "-f",
                "lavfi",
                "-i",
                "sine=d=0.4",
                "-f",
                "lavfi",
                "-i",
                "color=s=32x32:d=0.4",
                "-c:v",
                "mpeg4"
            ])
            .arg(&sample)
            .status()
            .unwrap()
            .success());
        let source = inspect(&sample, None).unwrap();
        assert!(source.thumbnail.is_some());
        for (format, quality) in [
            ("MP3", "320 kbps"),
            ("WAV", "24-bit PCM"),
            ("FLAC", "Level 5"),
            ("M4A", "256 kbps"),
            ("AAC", "192 kbps"),
            ("OGG", "192 kbps"),
            ("Opus", "160 kbps"),
        ] {
            let request = Request {
                source: &source,
                directory: root.path(),
                format,
                quality,
            };
            let out = convert(&request, |cmd| {
                super::super::process::run(
                    cmd,
                    source.duration,
                    &std::sync::atomic::AtomicBool::new(false),
                    |p| assert!(p.is_some()),
                )
            })
            .unwrap();
            let result = inspect(&out, None).unwrap();
            assert!(result.duration.unwrap() > 0.2);
            assert!(result.thumbnail.is_none());
            assert!(matches!(
                convert(&request, |_| panic!()),
                Err(Error::Duplicate)
            ));
        }
    }
}

#[cfg(test)]
mod reliability {
    use super::*;
    #[test]
    fn safe_names_and_invalid_settings() {
        assert_eq!(filename(" .. "), "Audio");
        assert_eq!(filename("CON.mp3"), "_CON.mp3");
        assert_eq!(filename("a/b:c?*"), "a_b_c__");
        assert!(codec("MP3", "320 kbps; echo hello").is_err());
        assert!(codec("../mp3", "192 kbps").is_err());
        assert!(matches!(
            output_error(std::io::ErrorKind::StorageFull.into()),
            Error::Disk
        ));
    }
    #[test]
    fn failures_and_late_collisions() {
        let root = tempfile::tempdir().unwrap();
        let input = root.path().join("bad.wav");
        std::fs::write(&input, b"invalid").unwrap();
        assert!(matches!(
            super::super::metadata::inspect(&input, None),
            Err(Error::NoAudio)
        ));
        let source = Source {
            title: "Test".into(),
            input,
            ..Default::default()
        };
        let req = Request {
            source: &source,
            directory: root.path(),
            format: "MP3",
            quality: "128 kbps",
        };
        let failed = convert(&req, |cmd| {
            super::super::process::run(
                cmd,
                None,
                &std::sync::atomic::AtomicBool::new(false),
                |_| {},
            )
        });
        assert!(matches!(failed, Err(Error::Conversion)));
        assert_eq!(root.path().read_dir().unwrap().count(), 1);
        let dest = root.path().join("Test.mp3");
        let race = convert(&req, |cmd| {
            std::fs::write(cmd.get_args().last().unwrap(), "new").unwrap();
            std::fs::write(&dest, "original").unwrap();
            Ok(())
        });
        assert!(matches!(race, Err(Error::Duplicate)));
        assert_eq!(std::fs::read_to_string(dest).unwrap(), "original");
        assert_eq!(root.path().read_dir().unwrap().count(), 2);
    }
}
