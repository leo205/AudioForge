use super::audio_converter::Request;
use crate::errors::{Error, Result};
use rusqlite::{params, Connection};
use serde::Serialize;
use std::path::{Path, PathBuf};

impl From<rusqlite::Error> for Error {
    fn from(_: rusqlite::Error) -> Self {
        Self::History
    }
}
#[derive(Clone)]
pub struct History(pub PathBuf);
#[derive(Serialize, Debug)]
pub struct Entry {
    pub id: i64,
    pub title: String,
    pub url: Option<String>,
    pub format: String,
    pub quality: String,
    pub path: Option<PathBuf>,
    pub timestamp: i64,
    pub status: String,
}
impl History {
    fn connection(&self) -> Result<Connection> {
        let db = Connection::open(&self.0)?;
        db.execute_batch("CREATE TABLE IF NOT EXISTS conversions(
 id INTEGER PRIMARY KEY AUTOINCREMENT,title TEXT NOT NULL,url TEXT,format TEXT NOT NULL,
 quality TEXT NOT NULL,bitrate INTEGER,path TEXT,timestamp INTEGER NOT NULL DEFAULT(unixepoch()),status TEXT NOT NULL
 )")?;
        Ok(db)
    }
    pub fn record(&self, request: &Request, outcome: &Result<PathBuf>) -> Result<()> {
        let (status, path) = match outcome {
            Ok(path) => ("Completed", Some(path.to_str().ok_or(Error::History)?)),
            Err(Error::Cancelled) => ("Cancelled", None),
            Err(_) => ("Failed", None),
        };
        let bitrate = request
            .quality
            .strip_suffix(" kbps")
            .and_then(|s| s.parse::<i64>().ok());
        self.connection()?.execute("INSERT INTO conversions(title,url,format,quality,bitrate,path,status) VALUES(?,?,?,?,?,?,?)",
 params![request.source.title,request.source.url,request.format,request.quality,bitrate,path,status])?;
        Ok(())
    }
    pub fn list(&self) -> Result<Vec<Entry>> {
        let db = self.connection()?;
        let mut stmt=db.prepare("SELECT id,title,url,format,quality,path,timestamp,status FROM conversions ORDER BY id DESC")?;
        let entries = stmt.query_map([], |row| {
            Ok(Entry {
                id: row.get(0)?,
                title: row.get(1)?,
                url: row.get(2)?,
                format: row.get(3)?,
                quality: row.get(4)?,
                path: row.get::<_, Option<String>>(5)?.map(PathBuf::from),
                timestamp: row.get(6)?,
                status: row.get(7)?,
            })
        })?;
        Ok(entries.collect::<rusqlite::Result<_>>()?)
    }
    pub fn remove(&self, id: Option<i64>) -> Result<()> {
        self.connection()?
            .execute("DELETE FROM conversions WHERE ?1 IS NULL OR id=?1", [id])?;
        Ok(())
    }
    pub fn folder(&self, id: i64) -> Result<PathBuf> {
        let path: String = self
            .connection()?
            .query_row(
                "SELECT path FROM conversions WHERE id=? AND status='Completed'",
                [id],
                |row| row.get(0),
            )
            .map_err(|_| Error::Open)?;
        Path::new(&path)
            .parent()
            .map(Path::to_owned)
            .ok_or(Error::Open)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn persistence_and_deletion() {
        let dir = tempfile::tempdir().unwrap();
        let db = History(dir.path().join("db.sqlite"));
        let source = crate::services::metadata::Source {
            title: "It's audio".into(),
            ..Default::default()
        };
        let r = Request {
            source: &source,
            directory: dir.path(),
            format: "MP3",
            quality: "192 kbps",
        };
        let file = dir.path().join("audio.mp3");
        std::fs::write(&file, []).unwrap();
        db.record(&r, &Ok(file.clone())).unwrap();
        db.record(&r, &Err(Error::Cancelled)).unwrap();
        let rows = db.list().unwrap();
        assert_eq!(rows[0].status, "Cancelled");
        assert_eq!(db.folder(rows[1].id).unwrap(), dir.path());
        db.remove(Some(rows[0].id)).unwrap();
        assert_eq!(db.list().unwrap().len(), 1);
        db.remove(None).unwrap();
        assert!(db.list().unwrap().is_empty());
        assert!(file.exists())
    }
}
