use crate::errors::{Error, Result};
use std::{
    io::{BufRead, BufReader, Read},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::Duration,
};

pub fn run(
    mut command: Command,
    duration: Option<f64>,
    cancelled: &AtomicBool,
    progress: impl Fn(Option<u8>) + Send,
) -> Result<()> {
    if cancelled.load(Ordering::Acquire) {
        return Err(Error::Cancelled);
    }
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| Error::Dependency)?;
    let stdout = child.stdout.take().ok_or(Error::Conversion)?;
    let mut stderr = child.stderr.take().ok_or(Error::Conversion)?;
    thread::scope(|scope| {
        let events = scope.spawn(move || {
            progress(duration.map(|_| 0));
            for line in BufReader::new(stdout)
                .lines()
                .map_while(std::result::Result::ok)
            {
                if let Some(micros) = line
                    .strip_prefix("out_time_us=")
                    .and_then(|s| s.parse::<u64>().ok())
                {
                    progress(
                        duration.map(|seconds| ((micros as f64 / 10000. / seconds).min(99.)) as u8),
                    );
                }
            }
        });
        let errors = scope.spawn(move || {
            let mut buffer = Vec::new();
            let _ = stderr.by_ref().take(65536).read_to_end(&mut buffer);
            let _ = std::io::copy(&mut stderr, &mut std::io::sink());
            String::from_utf8_lossy(&buffer).to_lowercase()
        });
        let status = loop {
            if cancelled.load(Ordering::Acquire) {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Error::Cancelled);
            }
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) => thread::sleep(Duration::from_millis(40)),
                Err(_) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(Error::Conversion);
                }
            }
        };
        events.join().map_err(|_| Error::Internal)?;
        let log = errors.join().map_err(|_| Error::Internal)?;
        if cancelled.load(Ordering::Acquire) {
            return Err(Error::Cancelled);
        }
        if status.success() {
            return Ok(());
        }
        if log.contains("no space left")
            || log.contains("disk full")
            || log.contains("quota exceeded")
        {
            Err(Error::Disk)
        } else if log.contains("unknown encoder") {
            Err(Error::Format)
        } else if log.contains("permission denied") {
            Err(Error::Directory)
        } else {
            Err(Error::Conversion)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::{
        audio_converter::{convert, Request},
        metadata::{inspect, tool},
    };
    #[test]
    fn cancel_during_encoding_removes_work() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("source.wav");
        assert!(tool("ffmpeg")
            .unwrap()
            .args(["-v", "error", "-f", "lavfi", "-i", "sine=d=60"])
            .arg(&path)
            .status()
            .unwrap()
            .success());
        let source = inspect(&path, None).unwrap();
        let flag = AtomicBool::new(false);
        let request = Request {
            source: &source,
            directory: folder.path(),
            format: "MP3",
            quality: "320 kbps",
        };
        let result = convert(&request, |command| {
            run(command, source.duration, &flag, |_| {
                flag.store(true, Ordering::Release)
            })
        });
        assert!(matches!(result, Err(Error::Cancelled)));
        assert_eq!(folder.path().read_dir().unwrap().count(), 1);
    }
}
