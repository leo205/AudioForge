use super::metadata::Source;
use crate::errors::{Error, Result};
use reqwest::{blocking::Client, redirect::Policy};
use std::{io::Read, time::Duration};
use url::Url;

fn slug(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 150
        && text
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
}

pub fn validate(raw: &str) -> Result<Source> {
    if raw.len() > 2048 || raw.contains(['\\', '\r', '\n', '\t']) {
        return Err(Error::InvalidUrl);
    }
    let parsed = Url::parse(raw).map_err(|_| Error::InvalidUrl)?;
    if parsed.scheme() != "https"
        || parsed.port().is_some()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
    {
        return Err(Error::InvalidUrl);
    }
    let path = parsed.path().trim_end_matches('/');
    let parts: Vec<_> = path.split('/').skip(1).collect();
    let host = parsed.host_str().ok_or(Error::InvalidUrl)?;
    let (provider, url) = match host {
        "youtube.com" | "www.youtube.com" | "m.youtube.com" | "music.youtube.com" | "youtu.be" => {
            let id = match (host, &parts[..]) {
                ("youtu.be", [id]) => id.to_string(),
                ("youtu.be", _) => return Err(Error::InvalidUrl),
                (_, ["watch"]) => parsed
                    .query_pairs()
                    .find(|(k, _)| k == "v")
                    .ok_or(Error::InvalidUrl)?
                    .1
                    .into_owned(),
                (_, ["shorts" | "live" | "embed", id]) => id.to_string(),
                _ => return Err(Error::InvalidUrl),
            };
            if id.len() != 11 || !slug(&id) {
                return Err(Error::InvalidUrl);
            }
            ("YouTube", format!("https://www.youtube.com/watch?v={id}"))
        }
        "soundcloud.com" | "www.soundcloud.com" | "m.soundcloud.com" => {
            let [user, track] = parts.as_slice() else {
                return Err(Error::InvalidUrl);
            };
            if !slug(user)
                || !slug(track)
                || matches!(*user, "discover" | "search" | "you" | "stream" | "settings")
                || matches!(
                    *track,
                    "sets" | "tracks" | "likes" | "reposts" | "albums" | "popular-tracks"
                )
            {
                return Err(Error::InvalidUrl);
            }
            (
                "SoundCloud",
                format!("https://soundcloud.com/{user}/{track}"),
            )
        }
        _ => return Err(Error::Website),
    };
    Ok(Source {
        provider: Some(provider.into()),
        url: Some(url),
        ..Default::default()
    })
}

pub fn preview(raw: &str) -> Result<Source> {
    let mut source = validate(raw)?;
    let endpoint = match source.provider.as_deref() {
        Some("YouTube") => "https://www.youtube.com/oembed",
        _ => "https://soundcloud.com/oembed",
    };
    let client = Client::builder()
        .timeout(Duration::from_secs(12))
        .redirect(Policy::none())
        .build()
        .map_err(|_| Error::Network)?;
    let endpoint = Url::parse_with_params(
        endpoint,
        [
            ("format", "json"),
            ("url", source.url.as_deref().ok_or(Error::InvalidUrl)?),
        ],
    )
    .map_err(|_| Error::InvalidUrl)?;
    let response = client.get(endpoint).send().map_err(|_| Error::Network)?;
    match response.status().as_u16() {
        200 => (),
        401 | 403 => return Err(Error::Permission),
        429 | 500..=599 => return Err(Error::Network),
        _ => return Err(Error::Unavailable),
    }
    let data: serde_json::Value =
        serde_json::from_reader(response.take(128 * 1024)).map_err(|_| Error::Unavailable)?;
    source.title = data["title"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .ok_or(Error::Unavailable)?
        .chars()
        .take(300)
        .collect();
    source.thumbnail = data["thumbnail_url"]
        .as_str()
        .and_then(|s| Url::parse(s).ok())
        .filter(|url| {
            url.scheme() == "https"
                && url.username().is_empty()
                && url.password().is_none()
                && url.port().is_none()
                && url
                    .host_str()
                    .is_some_and(|h| h == "i.ytimg.com" || h.ends_with(".sndcdn.com"))
        })
        .map(Into::into);
    Ok(source)
}
pub fn open_official(raw: &str) -> Result<()> {
    let source = validate(raw)?;
    let target = if source.provider.as_deref() == Some("YouTube") {
        "https://studio.youtube.com"
    } else {
        source.url.as_deref().ok_or(Error::InvalidUrl)?
    };
    open::that(target).map_err(|_| Error::Open)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normalize() {
        assert_eq!(
            validate("https://youtu.be/123456789_a?si=secret")
                .unwrap()
                .url
                .unwrap(),
            "https://www.youtube.com/watch?v=123456789_a"
        );
        assert_eq!(
            validate("https://soundcloud.com/user/song?utm_source=x")
                .unwrap()
                .url
                .unwrap(),
            "https://soundcloud.com/user/song"
        );
    }
    #[test]
    fn reject() {
        for bad in [
            "not a url",
            "file:///foo",
            "http://soundcloud.com/user/song",
            "https://youtube.com.evil.com/watch?v=12345678901",
            "https://user:secret@soundcloud.com/a/b",
            "https://soundcloud.com/u/sets/album",
            "https://soundcloud.com:8080/a/b",
            "https://youtube.com/playlist?list=x",
            "https://youtu.be/abc",
            "https://soundcloud.com/a/%22foo",
        ] {
            assert!(validate(bad).is_err(), "{bad}");
        }
    }
}

#[test]
#[ignore = "Contacts public provider endpoints"]
fn provider_smoke() {
    for url in [
        "https://youtu.be/jNQXAC9IVRw",
        "https://soundcloud.com/forss/flickermood",
    ] {
        let result = preview(url);
        println!("{url}: {result:?}");
        assert!(result.is_ok());
    }
}
