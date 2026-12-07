// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-xapp-thumbnailers — MIME-type thumbnailer command registry.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThumbError {
    EmptyMime,
    EmptyCommand,
    Duplicate(String),
    NotFound(String),
}

impl fmt::Display for ThumbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyMime => write!(f, "mime type must not be empty"),
            Self::EmptyCommand => write!(f, "command must not be empty"),
            Self::Duplicate(m) => write!(f, "duplicate mime type: {m}"),
            Self::NotFound(m) => write!(f, "no thumbnailer for mime: {m}"),
        }
    }
}

impl std::error::Error for ThumbError {}

/// A thumbnailer registration: mimetype -> shell command template.
/// `{file}` and `{size}` placeholders are substituted at run time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Thumbnailer {
    pub mimetype: String,
    /// Command template; `{file}` = input path, `{size}` = pixel size, `{out}` = output path.
    pub command: String,
    /// Priority; higher wins when several match.
    pub priority: i32,
}

impl Thumbnailer {
    pub fn new(
        mimetype: impl Into<String>,
        command: impl Into<String>,
    ) -> Result<Self, ThumbError> {
        let mimetype = mimetype.into();
        let command = command.into();
        if mimetype.trim().is_empty() {
            return Err(ThumbError::EmptyMime);
        }
        if command.trim().is_empty() {
            return Err(ThumbError::EmptyCommand);
        }
        Ok(Self {
            mimetype,
            command,
            priority: 0,
        })
    }

    /// Render the command for a concrete file/size/output.
    pub fn render(&self, file: &str, size: u32, out: &str) -> String {
        self.command
            .replace("{file}", file)
            .replace("{size}", &size.to_string())
            .replace("{out}", out)
    }
}

/// Registry of thumbnailers keyed by MIME type.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct ThumbnailerRegistry {
    entries: BTreeMap<String, Thumbnailer>,
}

impl ThumbnailerRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, t: Thumbnailer) -> Result<(), ThumbError> {
        if self.entries.contains_key(&t.mimetype) {
            return Err(ThumbError::Duplicate(t.mimetype));
        }
        self.entries.insert(t.mimetype.clone(), t);
        Ok(())
    }

    pub fn get(&self, mimetype: &str) -> Result<&Thumbnailer, ThumbError> {
        self.entries
            .get(mimetype)
            .ok_or_else(|| ThumbError::NotFound(mimetype.to_string()))
    }

    pub fn remove(&mut self, mimetype: &str) -> Result<Thumbnailer, ThumbError> {
        self.entries
            .remove(mimetype)
            .ok_or_else(|| ThumbError::NotFound(mimetype.to_string()))
    }

    /// Exact MIME lookup, then wildcard `type/*` fallback.
    pub fn lookup(&self, mimetype: &str) -> Option<&Thumbnailer> {
        if let Some(t) = self.entries.get(mimetype) {
            return Some(t);
        }
        let prefix = mimetype.split('/').next()?;
        self.entries.get(&format!("{prefix}/*"))
    }

    pub fn mimes(&self) -> Vec<&str> {
        self.entries.keys().map(String::as_str).collect()
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_and_lookup_aaa() {
        let mut r = ThumbnailerRegistry::new();
        r.add(Thumbnailer::new("image/png", "convert {file} -resize {size}x{size} {out}").unwrap())
            .unwrap();
        assert!(r.lookup("image/png").is_some());
        assert!(r.lookup("video/mp4").is_none());
    }

    #[test]
    fn test_wildcard_fallback_aaa() {
        let mut r = ThumbnailerRegistry::new();
        r.add(Thumbnailer::new("image/*", "thumb {file} {out}").unwrap())
            .unwrap();
        assert!(r.lookup("image/jpeg").is_some());
        assert!(r.lookup("text/plain").is_none());
    }

    #[test]
    fn test_render_substitutes_aaa() {
        let t = Thumbnailer::new("image/png", "convert {file} -resize {size} {out}").unwrap();
        assert_eq!(
            t.render("/a.png", 128, "/a.png.png"),
            "convert /a.png -resize 128 /a.png.png"
        );
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut r = ThumbnailerRegistry::new();
        let t = Thumbnailer::new("image/png", "x {file}").unwrap();
        r.add(t.clone()).unwrap();
        assert_eq!(
            r.add(t).unwrap_err(),
            ThumbError::Duplicate("image/png".into())
        );
    }

    #[test]
    fn test_empty_rejected_aaa() {
        assert_eq!(
            Thumbnailer::new("", "x").unwrap_err(),
            ThumbError::EmptyMime
        );
        assert_eq!(
            Thumbnailer::new("a/b", "").unwrap_err(),
            ThumbError::EmptyCommand
        );
    }
}
