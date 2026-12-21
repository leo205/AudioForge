use std::io;
use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Enter a valid HTTPS link to a single YouTube video or SoundCloud track.")]
    InvalidUrl,
    #[error("Only YouTube and SoundCloud links are supported.")]
    Website,
    #[error("This item is private, unavailable or cannot be previewed. Import an authorized copy instead.")]
    Unavailable,
    #[error(
        "The provider restricted access. Use its official download option if you have permission."
    )]
    Permission,
    #[error("The provider could not be reached. Check your network and try again.")]
    Network,
    #[error("Choose a readable local audio or video file.")]
    Input,
    #[error("No readable audio track was found. Check the file format and access permissions.")]
    NoAudio,
    #[error("Select an existing, writable output folder.")]
    Directory,
    #[error("FFmpeg or FFprobe is missing or cannot run. Reinstall AudioForge.")]
    Dependency,
    #[error(
        "A file with this name already exists. Choose another folder or rename the existing file."
    )]
    Duplicate,
    #[error("The selected format or quality is unsupported.")]
    Format,
    #[error("There is not enough disk space. Free some space or choose another folder.")]
    Disk,
    #[error("Conversion failed. Check the source, available space and folder permissions.")]
    Conversion,
    #[error("Conversion cancelled.")]
    Cancelled,
    #[error("A conversion is already running.")]
    Busy,
    #[error("Could not access local history. Check disk space and app data permissions.")]
    History,
    #[error("Unable to open this location. It may have moved.")]
    Open,
    #[error("Cannot read a link from the clipboard. Try pasting into the input field.")]
    Clipboard,
    #[error("Could not complete this action. Please try again.")]
    Internal,
}
impl serde::Serialize for Error {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}
pub fn output_error(e: io::Error) -> Error {
    match e.kind() {
        io::ErrorKind::AlreadyExists => Error::Duplicate,
        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => Error::Disk,
        _ => Error::Directory,
    }
}
