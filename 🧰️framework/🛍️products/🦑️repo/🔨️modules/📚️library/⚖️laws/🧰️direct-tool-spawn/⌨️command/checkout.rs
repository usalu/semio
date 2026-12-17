//! 🪪️ Authorizes physical checkout reads for native tool-spawn consultation.

use super::super::evidence::Evidence;
use semio_framework_filesystem_workspace::{self as workspace, ErrorKind, ObservedDirectory};
use semio_framework_tool_registry::pin;
use serde_json::Value;
use std::{cell::Cell, path::{Path, PathBuf}};

const MAX_SOURCE_BYTES: u64 = 12_000_000;
pub const MAX_DOCUMENT_BYTES: u64 = 16 << 20;

/// 📌️ Checkout source custody and native tool-pin authority for one consultation.
pub struct Checkout<'a> {
    root: PathBuf,
    directory: ObservedDirectory,
    pins: pin::Sources,
    cancelled: &'a dyn Fn() -> bool,
    progress: &'a dyn Fn(),
    complete: Cell<bool>,
}

impl<'a> Checkout<'a> {
    /// 📂️ Binds source reads to the selected physical checkout.
    pub fn open(root: &Path, cancelled: &'a dyn Fn() -> bool, progress: &'a dyn Fn()) -> Option<Self> {
        let root = root.canonicalize().ok()?;
        let directory = ObservedDirectory::open(&root).ok()?;
        let pins = pin::Sources::new(&root);
        Some(Self { root, directory, pins, cancelled, progress, complete: Cell::new(true) })
    }

    pub(crate) fn root(&self) -> &Path { &self.root }

    fn physical(&self, path: &str) -> Option<PathBuf> {
        if workspace::validate_relative(path).is_err() {
            self.complete.set(false);
            return None;
        }
        let target = match self.root.join(path).canonicalize() {
            Ok(target) => target,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return None,
            Err(_) => {
                self.complete.set(false);
                return None;
            }
        };
        if !target.starts_with(&self.root) {
            self.complete.set(false);
            return None;
        }
        Some(target)
    }

    fn read(&self, path: &str, maximum: u64) -> Option<String> {
        (self.progress)();
        let target = self.physical(path)?;
        let relative = target.strip_prefix(&self.root).ok()?.iter().map(|part| part.to_str()).collect::<Option<Vec<_>>>()?.join("/");
        let mut bytes = Vec::new();
        match self.directory.observe_bytes(&relative, maximum, self.cancelled, &mut |chunk| bytes.extend_from_slice(chunk)) {
            Ok(()) => Some(String::from_utf8_lossy(&bytes).into_owned()),
            Err(error) => {
                if matches!(error.kind, ErrorKind::InvalidPath | ErrorKind::Boundary | ErrorKind::Conflict | ErrorKind::Busy | ErrorKind::Io | ErrorKind::Unsupported) {
                    self.complete.set(false);
                }
                None
            }
        }
    }

    /// 📖️ Reads a bounded authored document from this checkout.
    pub fn document(&self, path: &str) -> Option<String> {
        self.read(path, MAX_DOCUMENT_BYTES)
    }
}

impl Evidence for Checkout<'_> {
    fn exists(&self, path: &str) -> bool {
        self.physical(path).is_some()
    }

    fn pin(&mut self, rule: &Value) -> (bool, bool) {
        for part in ["version", "minimum", "digests"] {
            if let Some(path) = rule[part]["file"].as_str() {
                if self.physical(path).and_then(|path| path.metadata().ok()).is_some_and(|facts| facts.len() > MAX_DOCUMENT_BYTES) {
                    self.complete.set(false);
                }
            }
        }
        let pin = pin::read(rule, &mut self.pins);
        (pin["version"].is_string(), pin["digests"].as_array().is_some_and(|values| !values.is_empty()))
    }

    fn source(&self, path: &str) -> Option<String> {
        self.read(path, MAX_SOURCE_BYTES)
    }

    fn funnel(&self, path: &str) -> Option<String> {
        if self.physical(path).and_then(|path| path.metadata().ok()).is_some_and(|facts| facts.len() > MAX_DOCUMENT_BYTES) {
            self.complete.set(false);
            return None;
        }
        self.document(path)
    }

    fn complete(&self) -> bool {
        self.complete.get()
    }
}
