//! 📝️ Bounded source commands with optimistic revisions and retained publication predecessors.

#[cfg(unix)]
#[path = "../🛡️durability/📂️open/🦀️.rs"]
mod posix_open;

#[cfg(windows)]
#[path = "../🛡️durability/🔀️rename/📌️publication/🦀️.rs"]
mod native_publication;

#[cfg(unix)]
#[path = "📖️read/🦀️.rs"]
mod anchored_read;

#[path = "../🧾️observation/📜️changes/coverage.rs"]
pub mod journal_coverage;

#[cfg(any(unix, windows))]
#[path = "🗂️inventory/🦀️.rs"]
mod scoped_inventory;
#[cfg(any(unix, windows))]
pub use scoped_inventory::{ScopedInventory, ScopedInventoryEntry};

#[path = "📦️artifacts/🦀️.rs"]
mod artifacts;

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
#[path = "📏️allocation/🦀️.rs"]
mod allocation;
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub use allocation::{Allocation,AllocationBounds};


#[cfg(any(unix,windows))]
#[path = "🪞️copy/🦀️.rs"]
mod file_copy;

use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, atomic::{AtomicBool, AtomicU64, Ordering}};
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAXIMUM_FILE_BYTES: usize = 1_048_576;
pub const MAXIMUM_MANAGED_FILE_BYTES: u64 = 67_108_864;
pub const MAXIMUM_DIRECTORY_ENTRIES: usize = 4096;
pub const MAXIMUM_PATH_UNITS: usize = 256;
const MAXIMUM_JOURNAL_BYTES: u64 = 67_108_864;
const STATE: &str = ".workspace-events";
static SERIAL: AtomicU64 = AtomicU64::new(0);

/// 🚦️ Stable source-command refusal categories.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind { InvalidPath, Boundary, NotFile, TooLarge, TooManyEntries, NotText, Conflict, Cancelled, Busy, Io, Unsupported }
/// ⚠️ An owned error with bounded physical context.
#[derive(Clone, Debug)]
pub struct Error { pub kind: ErrorKind, pub path: String, pub detail: String, pub recovery_path: Option<String> }
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{:?}: {}: {}", self.kind, self.path, self.detail) }
}
impl std::error::Error for Error {}
/// ⏳️ An expensive operation's current phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage { Listing, Reading, Staging, Checking, Publishing, Complete }
/// 📈️ Bounded work, without an invented total.
#[derive(Clone, Debug)]
pub struct Progress { pub stage: Stage, pub completed: u64, pub total: Option<u64> }
/// 🌳️ A physical child inside the workspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry { pub path: String, pub name: String, pub directory: bool }
/// 🪪️ An opaque exact predecessor, retaining bytes and native identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Revision { root: PathBuf, path: String, stamp: Stamp, bytes: Arc<[u8]> }
/// 📄️ A loaded UTF-8 document and the authority needed to save it.
#[derive(Clone, Debug)]
pub struct Document { pub path: String, pub text: String, pub revision: Revision }
/// 🗝️ An opaque observed physical entry bound to one workspace and spelling.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryRevision { root: PathBuf, path: String, stamp: Stamp, directory: bool, nodes: Arc<[TreeNode]> }
/// 🧺️ A retained entry with its durable command identity and actual recovery path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetainedEntry { pub command_id: String, pub path: String, pub recovery_path: String, pub directory: bool }
/// 🗂️ A physical root whose source commands own their local event directory.
#[derive(Clone, Debug)]
pub struct Workspace { root: PathBuf, anchor: Arc<File> }
#[derive(Clone, Debug, PartialEq, Eq)]
struct TreeNode { suffix:String, stamp:Stamp, directory:bool }
#[derive(Clone, Debug, PartialEq, Eq)]
struct RetainedProof { identity:(u64,u64), fingerprint:Option<String>, directory:bool, source:String }
#[derive(Clone, Debug, PartialEq, Eq)]
struct Stamp { identity: (u64, u64), length: u64, modified: Option<SystemTime>, change: (i64, i64), links: u64, mode: u32 }

/// 🧾️ Identity supplied by an authorized index before it streams a physical member.
#[derive(Clone, Copy)]
pub struct IndexedFile { pub index: u64, pub bytes: u64, pub modified_ns: i128 }

/// 📖️ A regular file selected under a physical directory, retaining its open identity.
pub struct OpenedFile(File);

impl OpenedFile {
    /// 📏️ Reads the current byte length from the same open handle.
    pub fn byte_len(&self) -> std::io::Result<u64> { Ok(self.0.metadata()?.len()) }
}

impl Read for OpenedFile {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> { self.0.read(out) }
}

impl std::io::Seek for OpenedFile {
    fn seek(&mut self, position: std::io::SeekFrom) -> std::io::Result<u64> { std::io::Seek::seek(&mut self.0, position) }
}

/// 📌️ Retains a physical directory identity while another owner may rename its pathname.
pub struct ObservedDirectory(Workspace);

impl ObservedDirectory {
    /// 📂️ Opens the named directory without following a final link or preventing replacement.
    pub fn open(path: &Path) -> Result<Self, Error> {
        bounded(path)?;
        #[cfg(windows)]
        let file = native::directory_with_sharing(path, 7);
        #[cfg(not(windows))]
        let file = native::directory(path);
        let file = file.map_err(|failure| io("", failure))?;
        if !EntryFacts::from_handle(&file, "")?.directory {
            return Err(error(ErrorKind::Boundary, "", "Physical directory required"));
        }
        Ok(Self(Workspace { root: path.to_owned(), anchor: Arc::new(file) }))
    }

    /// 🪪️ Returns the device and file index of the held directory.
    pub fn identity(&self) -> Result<(u64,u64), Error> {
        self.0.root_identity()
    }
    /// 📖️ Streams a stable file below this held directory while its public name may be replaced.
    pub fn observe_bytes(&self, path: &str, maximum: u64, cancelled: &dyn Fn() -> bool, visitor: &mut dyn FnMut(&[u8])) -> Result<(), Error> {
        self.with_workspace(path, |pinned| pinned.observe_bytes(path, maximum, cancelled, visitor))
    }

    /// 📎️ Opens a regular file below the originally observed directory.
    pub fn open_file(&self, path: &str) -> Result<Option<OpenedFile>, Error> {
        self.with_workspace(path, |pinned| pinned.open_file(path, &|| false).map(|file| file.map(|(file, _)| file)))
    }

    fn with_workspace<T>(&self, path: &str, read: impl FnOnce(&Workspace) -> Result<T, Error>) -> Result<T, Error> {
        #[cfg(windows)]
        {
            let actual = native::actual(&self.0.anchor).map_err(|failure| io(path, failure))?;
            let pinned = Workspace::new(actual)?;
            if pinned.root_identity()? != self.identity()? {
                return Err(error(ErrorKind::Conflict, path, "Observed directory name changed before reading"));
            }
            read(&pinned)
        }
        #[cfg(not(windows))]
        {
            let _ = path;
            read(&self.0)
        }
    }

}

/// 📆️ The type and immutable observation stamp of a physical entry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EntryFacts { pub directory: bool, pub modified: Option<SystemTime>, stamp: Stamp }

impl EntryFacts {
    /// 📂️ Observes identity and type directly from an open file or directory descriptor.
    pub fn from_handle(file: &File, path: &str) -> Result<Self, Error> {
        let facts = file.metadata().map_err(|error| io(path, error))?;
        if native::reparse(&facts) || !facts.is_file() && !facts.is_dir() {
            return Err(error(ErrorKind::Boundary, path, "Physical regular file or directory required"));
        }
        let stamp = native::stamp(file).map_err(|error| io(path, error))?;
        Ok(Self { directory: facts.is_dir(), modified: stamp.modified, stamp })
    }

    /// 🪪️ Returns the device and file index observed through the open descriptor.
    pub fn physical_identity(&self) -> (u64, u64) { self.stamp.identity }

    /// 🛡️ Returns the file type and mode derived from the same descriptor metadata.
    pub fn native_mode(&self) -> u32 { self.stamp.mode }

    /// 🔗️ Returns the native link count observed with the file identity.
    pub fn link_count(&self) -> u64 { self.stamp.links }

    /// ⏱️ Returns the POSIX inode change timestamp recorded by the held descriptor.
    #[cfg(unix)]
    pub fn posix_changed_ns(&self) -> i128 {
        i128::from(self.stamp.change.0)*1_000_000_000+i128::from(self.stamp.change.1)
    }

    /// 📏️ Returns the byte length recorded in the same descriptor observation.
    pub fn byte_length(&self) -> u64 { self.stamp.length }
}

/// 🔎️ Separates absent and replaced records from a verified physical stream.
#[derive(Debug, PartialEq, Eq)]
pub enum IndexedRead { Missing, Stale, Observed }

impl IndexedFile {
    fn matches(self, stamp: &Stamp) -> bool {
        let nanos = stamp.modified.map(|time| match time.duration_since(std::time::UNIX_EPOCH) {
            Ok(delta) => delta.as_nanos() as i128,
            Err(error) => -(error.duration().as_nanos() as i128),
        });
        self.index == stamp.identity.1 && self.bytes == stamp.length && Some(self.modified_ns) == nanos
    }
}

fn error(kind: ErrorKind, path: &str, detail: impl ToString) -> Error { Error { kind, path: path.chars().take(256).collect(), detail: detail.to_string().chars().take(1024).collect(), recovery_path:None } }
fn io(path: &str, failure: std::io::Error) -> Error { error(match failure.kind(){std::io::ErrorKind::Interrupted=>ErrorKind::Cancelled,std::io::ErrorKind::Unsupported=>ErrorKind::Unsupported,_=>ErrorKind::Io}, path, failure) }
fn checkpoint(cancel: &AtomicBool, path: &str) -> Result<(), Error> { if cancel.load(Ordering::Acquire) { Err(error(ErrorKind::Cancelled, path, "Source command cancelled before publication")) } else { Ok(()) } }
fn tick(progress: &mut dyn FnMut(Progress), stage: Stage, completed: u64, total: Option<u64>) { progress(Progress { stage, completed, total }); }
fn bounded(path: &Path) -> Result<(), Error> { if path.to_string_lossy().encode_utf16().count() > MAXIMUM_PATH_UNITS { Err(error(ErrorKind::InvalidPath, &path.to_string_lossy(), "Physical path exceeds 256 UTF-16 units")) } else { Ok(()) } }

/// 🧭️ Checks the same portable relative spelling on every host.
pub fn validate_relative(path: &str) -> Result<(), Error> {
    if path.is_empty() || path.encode_utf16().count() > MAXIMUM_PATH_UNITS || path.chars().any(|c| c.is_control() || matches!(c, '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')) { return Err(error(ErrorKind::InvalidPath, path, "Portable relative source path required")); }
    for part in path.split('/') {
        let stem = part.split('.').next().unwrap_or("").to_ascii_uppercase();
        if part.is_empty() || matches!(part, "." | ".." | STATE) || part.ends_with(['.', ' ']) || matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL") || (stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")) && matches!(stem.as_bytes()[3], b'1'..=b'9')) { return Err(error(ErrorKind::InvalidPath, path, "Portable physical source component required")); }
    }
    Ok(())
}
/// 🔤️ Checks source encoding and extent without normalizing line endings.
pub fn validate_text(text: &str) -> Result<(), Error> {
    if text.len() > MAXIMUM_FILE_BYTES { return Err(error(ErrorKind::TooLarge, "", "Source exceeds 1 MiB")); }
    if text.contains('\0') { return Err(error(ErrorKind::NotText, "", "Binary source refused")); }
    Ok(())
}

impl Workspace {
    /// 🌱️ Binds an existing physical directory without following a root link.
    pub fn new(root: impl AsRef<Path>) -> Result<Self, Error> {
        let root = root.as_ref();
        if root.to_str().is_none_or(|s|s.chars().any(char::is_control)){return Err(error(ErrorKind::InvalidPath,"","Unicode physical workspace path without control characters required"));}
        let facts = fs::symlink_metadata(root).map_err(|e| io("", e))?;
        if !facts.is_dir() || facts.file_type().is_symlink() || native::reparse(&facts) { return Err(error(ErrorKind::Boundary, "", "Physical workspace root required")); }
        let root = fs::canonicalize(root).map_err(|e| io("", e))?;
        if root.to_str().is_none_or(|s|s.chars().any(char::is_control)){return Err(error(ErrorKind::InvalidPath,"","Unicode canonical workspace path required"));}
        bounded(&root)?;
        let anchor=Arc::new(native::directory(&root).map_err(|e|io("",e))?);
        Ok(Self { root, anchor })
    }

    /// 🪪️ Returns the device and file index of the held directory descriptor.
    pub fn root_identity(&self) -> Result<(u64,u64),Error> {
        native::stamp(&self.anchor).map(|row|row.identity).map_err(|failure|io("",failure))
    }

    /// 🧷️ Retains a checked child directory from this held root without accepting links or mounted descendants.
    #[cfg(any(unix, windows))]
    pub fn anchored_directory(&self,path:&str,cancelled:&dyn Fn()->bool) -> Result<Self,Error> {
        validate_relative(path)?;
        bounded(&self.root.join(path))?;
        let root_device=self.root_identity()?.0;
        let mut current=self.clone();
        for name in path.split('/') {
            if cancelled(){return Err(error(ErrorKind::Cancelled,path,"Directory observation cancelled"));}
            let file=native::open_in(&current.root,&current.anchor,name).map_err(|failure|io(path,failure))?;
            let facts=EntryFacts::from_handle(&file,path)?;
            if !facts.directory||facts.physical_identity().0!=root_device {
                return Err(error(ErrorKind::Boundary,path,"Same-device anchored directory required"));
            }
            current=Self{root:current.root.join(name),anchor:Arc::new(file)};
        }
        if cancelled(){return Err(error(ErrorKind::Cancelled,path,"Directory observation cancelled"));}
        Ok(current)
    }

    /// 🧱️ Observes the held workspace root itself through the original descriptor.
    pub fn root_entry_facts(&self, cancelled: &dyn Fn() -> bool) -> Result<EntryFacts, Error> {
        if cancelled() { return Err(error(ErrorKind::Cancelled, "", "Source observation cancelled")); }
        let facts = EntryFacts::from_handle(&self.anchor, "")?;
        if cancelled() { return Err(error(ErrorKind::Cancelled, "", "Source observation cancelled")); }
        Ok(facts)
    }

    /// 💽️ Identifies an anchored Windows filesystem with native NTFS index semantics.
    #[cfg(windows)]
    pub fn root_has_ntfs_indices(&self) -> Result<bool, Error> {
        native::ntfs(&self.anchor).map_err(|error| io("", error))
    }

    fn physical(&self, path: &str, root_allowed: bool) -> Result<PathBuf, Error> {
        if path.is_empty() && root_allowed { return Ok(self.root.clone()); }
        validate_relative(path)?;
        let mut physical = self.root.clone();let mut relative=String::new();
        for part in path.split('/') {
            physical.push(part); bounded(&physical)?;
            if !relative.is_empty(){relative.push('/');}relative.push_str(part);
            let facts = native::open_in(&self.root,&self.anchor,&relative).and_then(|f|f.metadata()).map_err(|e|error(ErrorKind::Boundary,path,e))?;
            if facts.file_type().is_symlink() || native::reparse(&facts) { return Err(error(ErrorKind::Boundary, path, "Source links are not traversed")); }
        }
        Ok(physical)
    }

    /// 📋️ Lists one bounded physical directory with cancellable progress.
    pub fn list(&self, path: &str, cancel: &AtomicBool, progress: &mut dyn FnMut(Progress)) -> Result<Vec<Entry>, Error> {
        checkpoint(cancel, path)?;
        let directory = if path.is_empty() { self.clone() } else {
            let root = self.physical(path, true)?;
            let anchor = native::open_in(&self.root, &self.anchor, path).map_err(|failure| io(path,failure))?;
            Self { root, anchor: Arc::new(anchor) }
        };
        let cancelled = || cancel.load(Ordering::Acquire);
        let mut rows = Vec::new();
        let names = directory.physical_names("", &cancelled)?;
        for name in names {
            checkpoint(cancel, path)?;
            if name == STATE { continue; }
            if rows.len() == MAXIMUM_DIRECTORY_ENTRIES { return Err(error(ErrorKind::TooManyEntries, path, "Directory exceeds 4096 entries")); }
            let child = if path.is_empty() { name.clone() } else { format!("{path}/{name}") };
            let facts=match native::open_in(&directory.root,&directory.anchor,&name).and_then(|f|f.metadata()){Ok(facts)=>facts,Err(_)=>continue};
            if facts.file_type().is_symlink() || native::reparse(&facts) { continue; }
            if !facts.is_file() && !facts.is_dir() { continue; }
            validate_relative(&child)?; bounded(&self.root.join(&child))?;
            rows.push(Entry { path: child, name, directory: facts.is_dir() });
            tick(progress, Stage::Listing, rows.len() as u64, None);
        }
        if !path.is_empty() && self.entry_facts(path,&cancelled)?.map(|facts| facts.physical_identity()) != Some(directory.root_identity()?) {
            return Err(error(ErrorKind::Conflict,path,"Directory replaced during listing"));
        }
        rows.sort_by(|a,b| b.directory.cmp(&a.directory).then(a.name.as_bytes().cmp(b.name.as_bytes())));
        checkpoint(cancel, path)?; tick(progress, Stage::Complete, rows.len() as u64, Some(rows.len() as u64));
        Ok(rows)
    }

    /// 🗂️ Enumerates every child name in a bounded physical directory, including non-regular entries.
    pub fn physical_names(&self, path: &str, cancelled: &dyn Fn() -> bool) -> Result<Vec<String>, Error> {
        if !path.is_empty() { validate_relative(path)?; }
        bounded(&self.root.join(path))?;
        let names = native::names_while(&self.root, &self.anchor, path, cancelled).map_err(|failure| {
            if cancelled() { error(ErrorKind::Cancelled, path, "Directory enumeration cancelled") } else { io(path, failure) }
        })?;
        if names.len() > MAXIMUM_DIRECTORY_ENTRIES {
            return Err(error(ErrorKind::TooManyEntries, path, "Directory exceeds the listing limit"));
        }
        Ok(names)
    }

    /// 📖️ Loads exact bytes and native identity from one no-follow descriptor.
    pub fn load(&self, path: &str, cancel: &AtomicBool, progress: &mut dyn FnMut(Progress)) -> Result<Document, Error> {
        checkpoint(cancel, path)?;
        let physical = self.physical(path, false)?;
        let (bytes, stamp) = self.read_physical(&physical, path, cancel, progress)?;
        let text = String::from_utf8(bytes.to_vec()).map_err(|_| error(ErrorKind::NotText, path, "Strict UTF-8 source required"))?;
        validate_text(&text)?;
        checkpoint(cancel, path)?;
        Ok(Document { path: path.into(), text, revision: Revision { root: self.root.clone(), path: path.into(), stamp, bytes } })
    }

    /// 🛟️ Loads an authenticated segment predecessor without granting source save authority.
    pub fn load_recovery(&self,path:&str,cancel:&AtomicBool,progress:&mut dyn FnMut(Progress))->Result<Document,Error>{checkpoint(cancel,path)?;self.load_retained(Path::new(path),cancel,progress)}

    /// 📌️ Identifies a physical entry through the held workspace without opening any links or reading file bytes.
    pub fn entry_facts(&self, path: &str, cancelled: &dyn Fn() -> bool) -> Result<Option<EntryFacts>, Error> {
        validate_relative(path)?;
        bounded(&self.root.join(path))?;
        if cancelled() { return Err(error(ErrorKind::Cancelled, path, "Source observation cancelled")); }
        let file = match native::open_in(&self.root, &self.anchor, path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(io(path, error)),
        };
        let facts = EntryFacts::from_handle(&file, path)?;
        if cancelled() { return Err(error(ErrorKind::Cancelled, path, "Source observation cancelled")); }
        Ok(Some(facts))
    }

    /// 🔐️ Retains a single-link file descriptor and checks its name and metadata around an observation.
    pub fn with_indexed_entry<T>(&self, path: &str, maximum: u64, cancelled: &dyn Fn() -> bool,
        observe: impl FnOnce(&EntryFacts) -> T) -> Result<T, Error> {
        validate_relative(path)?;
        bounded(&self.root.join(path))?;
        let initial = self.entry_facts(path, cancelled)?.ok_or_else(|| error(ErrorKind::NotFile, path, "Indexed file required"))?;
        if initial.directory || initial.link_count() != 1 || initial.byte_length() > maximum {
            return Err(error(ErrorKind::Boundary, path, "Bounded single-link file required"));
        }
        let file = native::open_in(&self.root, &self.anchor, path).map_err(|failure| io(path, failure))?;
        let verify = || {
            if EntryFacts::from_handle(&file, path)? != initial || self.entry_facts(path, cancelled)?.as_ref() != Some(&initial) {
                return Err(error(ErrorKind::Conflict, path, "Indexed file changed"));
            }
            Ok(())
        };
        verify()?;
        let result = observe(&initial);
        verify()?;
        Ok(result)
    }

    /// 🔬️ Visits byte chunks of a stable regular file through the anchored workspace handle.
    pub fn observe_bytes(&self, path: &str, maximum: u64, cancelled: &dyn Fn() -> bool, visitor: &mut dyn FnMut(&[u8])) -> Result<(), Error> {
        self.observe_modified_bytes(path, maximum, cancelled, visitor).map(|_| ())
    }

    /// 📆️ Returns the modification time verified with the same stable bytes.
    pub fn observe_modified_bytes(&self, path: &str, maximum: u64, cancelled: &dyn Fn() -> bool, visitor: &mut dyn FnMut(&[u8])) -> Result<Option<SystemTime>, Error> {
        self.observe_file_bytes(path, maximum, cancelled, visitor).map(|facts| facts.modified)
    }

    /// 📦️ Returns physical file facts verified against the descriptor and pathname of the bytes visited.
    pub fn observe_file_bytes(&self, path: &str, maximum: u64, cancelled: &dyn Fn() -> bool, visitor: &mut dyn FnMut(&[u8])) -> Result<EntryFacts, Error> {
        validate_relative(path)?;
        bounded(&self.root.join(path))?;
        let stamp = self.visit_physical(path, path, maximum, cancelled, &mut |chunk, _, _| visitor(chunk))?;
        Ok(EntryFacts { directory: false, modified: stamp.modified, stamp })
    }

    /// 🪶️ Observes stable bytes, distinguishing a missing entry from a refused link or changed file.
    pub fn observe_optional_bytes(&self, path: &str, maximum: u64, cancelled: &dyn Fn() -> bool, visitor: &mut dyn FnMut(&[u8])) -> Result<bool, Error> {
        validate_relative(path)?;
        bounded(&self.root.join(path))?;
        if cancelled() { return Err(error(ErrorKind::Cancelled, path, "Source observation cancelled")); }
        match native::open_in(&self.root, &self.anchor, path) {
            Ok(file) => {
                self.visit_open_file(path, path, file, maximum, cancelled, &mut |chunk, _, _| visitor(chunk)).map(|_| true)
            }
            Err(failure) if failure.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(failure) => Err(io(path, failure)),
        }
    }

    /// 🔖️ Reports a bounded regular file's facts without reading it, distinguishing a missing entry from a refused one.
    pub fn observe_optional_file_facts(&self, path: &str, maximum: u64, cancelled: &dyn Fn() -> bool) -> Result<Option<EntryFacts>, Error> {
        let Some(facts) = self.entry_facts(path, cancelled)? else { return Ok(None); };
        if facts.directory { return Err(error(ErrorKind::NotFile, path, "Regular source file required")); }
        if facts.byte_length() > maximum { return Err(error(ErrorKind::TooLarge, path, format!("Source exceeds {maximum} bytes"))); }
        Ok(Some(facts))
    }

    fn open_file(&self, path: &str, cancelled: &dyn Fn() -> bool) -> Result<Option<(OpenedFile, u64)>, Error> {
        validate_relative(path)?;
        bounded(&self.root.join(path))?;
        if cancelled() { return Err(error(ErrorKind::Cancelled, path, "Record observation cancelled")); }
        #[cfg(windows)]
        let opened = native::open_in_with_sharing(&self.anchor, path, 7);
        #[cfg(not(windows))]
        let opened = native::open_in(&self.root, &self.anchor, path);
        let file = match opened {
            Ok(file) => file,
            Err(failure) if failure.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(failure) => return Err(io(path, failure)),
        };
        let facts = file.metadata().map_err(|failure| io(path, failure))?;
        if !facts.is_file() {
            return Err(error(ErrorKind::NotFile, path, "Physical regular record required"));
        }
        Ok(Some((OpenedFile(file), facts.len())))
    }

    /// 📬️ Reads the physical record selected at open under a held directory, allowing its publisher to replace the name.
    pub fn read_opened_record(&self, path: &str, maximum: usize, cancelled: &dyn Fn() -> bool) -> Result<Option<Vec<u8>>, Error> {
        let check = || if cancelled() { Err(error(ErrorKind::Cancelled, path, "Record observation cancelled")) } else { Ok(()) };
        let Some((mut file, size)) = self.open_file(path, cancelled)? else { return Ok(None); };
        check()?;
        let length = usize::try_from(size).ok().filter(|length| *length <= maximum)
            .ok_or_else(|| error(ErrorKind::TooLarge, path, "Record exceeds its byte bound"))?;
        let mut bytes = vec![0; length];
        let mut used = 0;
        while used < length {
            check()?;
            let end = bytes.len().min(used + 16_384);
            let count = file.read(&mut bytes[used..end]).map_err(|failure| io(path, failure))?;
            if count == 0 { break; }
            used += count;
        }
        check()?;
        if used != length || file.byte_len().map_err(|failure| io(path, failure))? != size {
            return Err(error(ErrorKind::Conflict, path, "Opened record length changed during observation"));
        }
        Ok(Some(bytes))
    }

    /// 🔏️ Visits a bounded single-link file from its anchored descriptor, admitting its volume before reading.
    pub fn observe_owned_file_bytes(&self, path: &str, maximum: u64, device: Option<u64>,
        cancelled: &dyn Fn() -> bool, visitor: &mut dyn FnMut(&[u8])) -> Result<Option<EntryFacts>, Error> {
        validate_relative(path)?;
        bounded(&self.root.join(path))?;
        if cancelled() { return Err(error(ErrorKind::Cancelled, path, "Source observation cancelled")); }
        let file = match native::open_in(&self.root, &self.anchor, path) {
            Ok(file) => file,
            Err(failure) if failure.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(failure) => return Err(io(path, failure)),
        };
        let facts = EntryFacts::from_handle(&file, path)?;
        if facts.directory || facts.link_count() != 1 || device.is_some_and(|device| facts.physical_identity().0 != device) {
            return Err(error(ErrorKind::Boundary, path, "Owned single-link file on the selected volume required"));
        }
        self.visit_regular_file(path, path, file, &facts.stamp, maximum, cancelled, &mut |chunk, _, _| visitor(chunk))?;
        Ok(Some(facts))
    }

    /// 🎯️ Visits only the given ascending byte ranges of a bounded single-link file, verifying its descriptor and pathname around the reads.
    pub fn observe_owned_file_ranges(&self, path: &str, maximum: u64, device: Option<u64>, ranges: &[std::ops::Range<u64>],
        cancelled: &dyn Fn() -> bool, visitor: &mut dyn FnMut(usize, &[u8])) -> Result<Option<EntryFacts>, Error> {
        use std::io::{Seek, SeekFrom};
        validate_relative(path)?;
        bounded(&self.root.join(path))?;
        let check = || if cancelled() { Err(error(ErrorKind::Cancelled, path, "Source observation cancelled")) } else { Ok(()) };
        check()?;
        let mut file = match native::open_in(&self.root, &self.anchor, path) {
            Ok(file) => file,
            Err(failure) if failure.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(failure) => return Err(io(path, failure)),
        };
        let facts = EntryFacts::from_handle(&file, path)?;
        if facts.directory || facts.link_count() != 1 || device.is_some_and(|device| facts.physical_identity().0 != device) {
            return Err(error(ErrorKind::Boundary, path, "Owned single-link file on the selected volume required"));
        }
        let length = facts.stamp.length;
        if length > maximum { return Err(error(ErrorKind::TooLarge, path, format!("Source exceeds {maximum} bytes"))); }
        let mut floor = 0;
        let mut chunk = [0u8; 16384];
        for (index, range) in ranges.iter().enumerate() {
            if range.start < floor || range.start > range.end || range.end > length { return Err(error(ErrorKind::Boundary, path, "Ascending byte ranges within the file required")); }
            floor = range.end;
            file.seek(SeekFrom::Start(range.start)).map_err(|e| io(path, e))?;
            let mut left = range.end - range.start;
            while left > 0 {
                check()?;
                let take = left.min(16384) as usize;
                let count = file.read(&mut chunk[..take]).map_err(|e| io(path, e))?;
                if count == 0 { return Err(error(ErrorKind::Conflict, path, "Source shrank while reading")); }
                left -= count as u64;
                visitor(index, &chunk[..count]);
            }
        }
        let after = native::stamp(&file).map_err(|e| io(path, e))?;
        let current = native::open_in(&self.root, &self.anchor, path).and_then(|current| native::stamp(&current)).map_err(|e| error(ErrorKind::Conflict, path, e))?;
        if facts.stamp != after || facts.stamp != current { return Err(error(ErrorKind::Conflict, path, "Source changed while reading")); }
        check()?;
        Ok(Some(facts))
    }

    /// 📜️ Reads the complete-line prefix of a bounded append-only single-link file without any writer lock: exactly the bytes its open descriptor reported, cut after the last newline, so bytes appended meanwhile and a half-written tail are never read; a file replaced meanwhile still yields the consistent older snapshot.
    pub fn observe_append_only_lines(&self, path: &str, maximum: u64, device: Option<u64>, cancelled: &dyn Fn() -> bool) -> Result<Option<(EntryFacts, Vec<u8>)>, Error> {
        validate_relative(path)?;
        bounded(&self.root.join(path))?;
        let check = || if cancelled() { Err(error(ErrorKind::Cancelled, path, "Source observation cancelled")) } else { Ok(()) };
        check()?;
        let file = match native::open_in(&self.root, &self.anchor, path) {
            Ok(file) => file,
            Err(failure) if failure.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(failure) => return Err(io(path, failure)),
        };
        let facts = EntryFacts::from_handle(&file, path)?;
        if facts.directory || facts.link_count() != 1 || device.is_some_and(|device| facts.physical_identity().0 != device) {
            return Err(error(ErrorKind::Boundary, path, "Owned single-link file on the selected volume required"));
        }
        let length = facts.stamp.length;
        if length > maximum { return Err(error(ErrorKind::TooLarge, path, format!("Source exceeds {maximum} bytes"))); }
        let mut bytes = Vec::with_capacity(length as usize);
        let mut chunk = [0u8; 16384];
        let mut left = length;
        let mut reader = file;
        while left > 0 {
            check()?;
            let take = left.min(16384) as usize;
            let count = reader.read(&mut chunk[..take]).map_err(|e| io(path, e))?;
            if count == 0 { return Err(error(ErrorKind::Conflict, path, "Source shrank while reading")); }
            left -= count as u64;
            bytes.extend_from_slice(&chunk[..count]);
        }
        bytes.truncate(bytes.iter().rposition(|byte| *byte == b'\n').map_or(0, |last| last + 1));
        check()?;
        Ok(Some((facts, bytes)))
    }

    /// 🔐️ Streams one single-link indexed file, verifying its descriptor and pathname throughout the read.
    pub fn observe_indexed_bytes(&self, path: &str, maximum: u64, expected: Option<IndexedFile>, cancelled: &dyn Fn() -> bool, visitor: &mut dyn FnMut(&[u8])) -> Result<IndexedRead, Error> {
        self.observe_matching_bytes(path, maximum, |stamp| expected.is_none_or(|row| row.matches(stamp)), cancelled, visitor)
    }

    /// 🧷️ Streams a single-link regular file only while its full descriptor stamp matches the original observation.
    pub fn observe_entry_bytes(&self, path: &str, maximum: u64, expected: &EntryFacts, cancelled: &dyn Fn() -> bool, visitor: &mut dyn FnMut(&[u8])) -> Result<IndexedRead, Error> {
        self.observe_matching_bytes(path, maximum, |stamp| *stamp == expected.stamp, cancelled, visitor)
    }

    fn observe_matching_bytes(&self, path: &str, maximum: u64, matches: impl FnOnce(&Stamp) -> bool, cancelled: &dyn Fn() -> bool, visitor: &mut dyn FnMut(&[u8])) -> Result<IndexedRead, Error> {
        if cancelled() { return Err(error(ErrorKind::Cancelled, path, "Source observation cancelled")); }
        validate_relative(path)?;
        bounded(&self.root.join(path))?;
        let file = match native::open_in(&self.root,&self.anchor,path) {
            Ok(file) => file,
            Err(failure) if failure.kind() == std::io::ErrorKind::NotFound => return Ok(IndexedRead::Missing),
            Err(failure) => return Err(io(path, failure)),
        };
        let before = native::stamp(&file).map_err(|failure| io(path,failure))?;
        if !matches(&before) { return Ok(IndexedRead::Stale); }
        if before.links != 1 { return Err(error(ErrorKind::Boundary,path,"One physical file link required")); }
        let stable = self.visit_open_file(path,path,file,maximum,cancelled,&mut |chunk,_,_| visitor(chunk));
        match stable {
            Ok(after) if after == before => Ok(IndexedRead::Observed),
            Ok(_) | Err(Error { kind: ErrorKind::Conflict, .. }) => Ok(IndexedRead::Stale),
            Err(failure) => Err(failure),
        }
    }

    fn read_physical(&self, physical: &Path, path: &str, cancel: &AtomicBool, progress: &mut dyn FnMut(Progress)) -> Result<(Arc<[u8]>, Stamp), Error> {
        let relative=physical.strip_prefix(&self.root).map_err(|_|error(ErrorKind::Boundary,path,"Source is outside its root"))?.to_string_lossy().replace('\\',"/");
        let mut bytes = Vec::new();
        let stamp = self.visit_physical(&relative, path, MAXIMUM_FILE_BYTES as u64, &|| cancel.load(Ordering::Acquire), &mut |chunk, read, length| {
            if bytes.is_empty() { bytes.reserve(length as usize); }
            bytes.extend_from_slice(chunk);
            tick(progress, Stage::Reading, read, Some(length));
        })?;
        Ok((bytes.into(), stamp))
    }

    fn visit_physical(&self, relative: &str, path: &str, maximum: u64, cancelled: &dyn Fn() -> bool, visitor: &mut dyn FnMut(&[u8], u64, u64)) -> Result<Stamp, Error> {
        let check = || if cancelled() { Err(error(ErrorKind::Cancelled, path, "Source observation cancelled")) } else { Ok(()) };
        check()?;
        let file = native::open_in(&self.root,&self.anchor,relative).map_err(|e| io(path, e))?;
        self.visit_open_file(relative, path, file, maximum, cancelled, visitor)
    }

    fn visit_open_file(&self, relative: &str, path: &str, file: File, maximum: u64, cancelled: &dyn Fn() -> bool, visitor: &mut dyn FnMut(&[u8], u64, u64)) -> Result<Stamp, Error> {
        if cancelled() { return Err(error(ErrorKind::Cancelled, path, "Source observation cancelled")); }
        let before = native::stamp(&file).map_err(|e| io(path, e))?;
        if !file.metadata().map_err(|e| io(path, e))?.is_file() { return Err(error(ErrorKind::NotFile, path, "Regular source file required")); }
        self.visit_regular_file(relative, path, file, &before, maximum, cancelled, visitor)
    }

    fn visit_regular_file(&self, relative: &str, path: &str, mut file: File, before: &Stamp, maximum: u64,
        cancelled: &dyn Fn() -> bool, visitor: &mut dyn FnMut(&[u8], u64, u64)) -> Result<Stamp, Error> {
        let check = || if cancelled() { Err(error(ErrorKind::Cancelled, path, "Source observation cancelled")) } else { Ok(()) };
        check()?;
        if before.length > maximum { return Err(error(ErrorKind::TooLarge, path, format!("Source exceeds {maximum} bytes"))); }
        let mut read = 0;
        let mut chunk = [0u8; 16384];
        loop {
            check()?;
            let count = file.read(&mut chunk).map_err(|e| io(path, e))?;
            if count == 0 { break; }
            read += count as u64;
            if read > maximum { return Err(error(ErrorKind::TooLarge, path, format!("Source grew beyond {maximum} bytes"))); }
            visitor(&chunk[..count], read, before.length);
        }
        let after = native::stamp(&file).map_err(|e| io(path, e))?;
        let current = native::open_in(&self.root,&self.anchor,relative).and_then(|current| native::stamp(&current)).map_err(|e| error(ErrorKind::Conflict,path,e))?;
        if *before != after || *before != current || read != before.length { return Err(error(ErrorKind::Conflict, path, "Source changed while reading")); }
        check()?;
        Ok(after)
    }

    fn store(&self,cancel:&AtomicBool,progress:&mut dyn FnMut(Progress))->Result<Journal,Error>{self.history_store(cancel,progress)}

    /// 💾️ Publishes exact source bytes while retaining the actual exchanged predecessor.
    pub fn save(&self,path:&str,expected:&Revision,text:&str,cancel:&AtomicBool,progress:&mut dyn FnMut(Progress))->Result<Document,Error>{
        checkpoint(cancel,path)?;validate_text(text)?;if expected.root!=self.root||expected.path!=path{return Err(error(ErrorKind::Conflict,path,"Revision belongs to another document"));}self.physical(path,false)?;let journal=self.store(cancel,progress)?;let store=&journal.path;let anchor=&journal.anchor;if self.load(path,cancel,progress)?.revision!=*expected{return Err(error(ErrorKind::Conflict,path,"Source changed since load; preserve the draft or reload"));}
        let id=format!("{:x}-{:x}-{:x}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos(),SERIAL.fetch_add(1,Ordering::Relaxed));let stage_name=format!("{id}.new");let prior_name=format!("{id}.before");for name in [&stage_name,&prior_name,&format!("{id}.intent"),&format!("{id}.outcome")]{bounded(&store.join(name))?;}let relative=store.strip_prefix(&self.root).map_err(|_|error(ErrorKind::Boundary,path,"Rooted event segment required"))?.to_string_lossy().replace('\\',"/");let expected_retained=native::recovery_order(&stage_name,&prior_name)[0];let retained_relative=format!("{relative}/{expected_retained}");let mut staged=native::create_in(&store,&anchor,&stage_name,true).map_err(|e|io(path,e))?;let mut attempted=false;
        let result=(||{staged.set_permissions(native::open_in(&self.root,&self.anchor,path).and_then(|file|file.metadata()).map_err(|e|io(path,e))?.permissions()).map_err(|e|io(path,e))?;for chunk in text.as_bytes().chunks(16384){checkpoint(cancel,path)?;staged.write_all(chunk).map_err(|e|io(path,e))?;tick(progress,Stage::Staging,staged.metadata().map_err(|e|io(path,e))?.len(),Some(text.len()as u64));}staged.sync_all().map_err(|e|io(path,e))?;self.entry_event(&journal,&id,"intent","save",path,&retained_relative,false,Some(&expected.stamp),Some(&management::bytes_fingerprint(&expected.bytes)),"prepared")?;
            tick(progress,Stage::Checking,0,Some(1));checkpoint(cancel,path)?;if self.load(path,cancel,progress)?.revision!=*expected{return Err(error(ErrorKind::Conflict,path,"Source changed at final save checkpoint"));}tick(progress,Stage::Publishing,0,Some(1));checkpoint(cancel,path)?;if self.load(path,cancel,progress)?.revision!=*expected{return Err(error(ErrorKind::Conflict,path,"Source changed before publication"));}self.physical(path,false)?;checkpoint(cancel,path)?;attempted=true;
            let retained=native::publish(&self.root,&self.anchor,path,&store,&anchor,&stage_name,&prior_name).map_err(|e|io(path,e))?;let settled=AtomicBool::new(false);let prior=store.join(&retained);let(bytes,stamp)=self.read_physical(&prior,path,&settled,progress)?;let matches=bytes.as_ref()==expected.bytes.as_ref()&&stamp.identity==expected.stamp.identity&&stamp.modified==expected.stamp.modified;let destination=format!("{relative}/{retained}");self.entry_event(&journal,&id,"outcome","save",path,&destination,false,Some(&stamp),Some(&management::bytes_fingerprint(&bytes)),if matches{"committed"}else{"conflict"})?;if !matches{return Err(error(ErrorKind::Conflict,path,"Publication raced; inspect the actual retained predecessor"));}let document=self.load(path,&settled,progress)?;if document.text!=text{return Err(error(ErrorKind::Conflict,path,"A subsequent source edit is present; the predecessor remains retained"));}tick(progress,Stage::Complete,1,Some(1));Ok(document)})();
        if !attempted{drop(staged);let _=native::remove_in(&store,&anchor,&stage_name);}result.map_err(|mut failure|{if attempted&&failure.recovery_path.is_none(){for name in native::recovery_order(&stage_name,&prior_name){if native::open_in(&store,&anchor,name).and_then(|file|file.metadata()).is_ok_and(|facts|facts.is_file()){failure.recovery_path=Some(store.join(name).to_string_lossy().into_owned());break;}}}failure})
    }

}

#[path="📬️commands/🦀️.rs"]
pub mod commands;

#[path="🎮️management/🦀️.rs"]
mod management;

pub use management::history::{HistoryInspection,HistoryCursor,HistoryPage};
use management::history::Journal;

#[cfg(target_os = "linux")]
#[path = "../🛡️durability/🔀️rename/🦀️.rs"]
mod linux_rename;

#[cfg(any(unix, windows))]
impl Workspace {
    /// 🧹️ Retires one singly linked physical file that still matches its observed identity.
    pub fn retire_owned_file(&self, name: &str, expected: &EntryFacts) -> Result<(), Error> {
        validate_relative(name)?;
        if name.contains('/') || expected.directory || expected.link_count() != 1 {
            return Err(error(ErrorKind::Conflict, name, "Original owned file required"));
        }
        #[cfg(windows)]
        { native::retire_original(&self.anchor, name, expected) }
        #[cfg(unix)]
        {
            if self.entry_facts(name, &|| false)?.as_ref() != Some(expected) {
                return Err(error(ErrorKind::Conflict, name, "Original owned file required"));
            }
            native::remove_in(&self.root, &self.anchor, name).map_err(|failure| io(name, failure))
        }
    }
}

#[cfg(any(unix, windows))]
mod owned_file;
#[cfg(any(unix, windows))]
pub use owned_file::OwnedFileError;

#[cfg(unix)]
mod native {
    use super::*;
    use std::ffi::{CString,c_void,c_char};
    use std::os::fd::{AsRawFd,FromRawFd,IntoRawFd};
    use std::os::unix::fs::{MetadataExt,OpenOptionsExt};
    #[cfg(target_os="macos")] const CREATE:i32=0x200;
    #[cfg(target_os="macos")] const EXCLUSIVE:i32=0x800;
    #[cfg(not(target_os="macos"))] const CREATE:i32=0x40;
    #[cfg(not(target_os="macos"))] const EXCLUSIVE:i32=0x80;
    unsafe extern "C" {
        fn openat(fd:i32,path:*const c_char,flags:i32,...)->i32;
        fn mkdirat(fd:i32,path:*const c_char,mode:u32)->i32;
        fn unlinkat(fd:i32,path:*const c_char,flags:i32)->i32;
        fn renameat(source:i32,name:*const c_char,target:i32,destination:*const c_char)->i32;
        fn fcntl(fd:i32,command:i32,...)->i32;
        fn fdopendir(fd:i32)->*mut c_void;
        #[cfg_attr(all(target_os="macos",target_arch="x86_64"),link_name="readdir$INODE64")]
        fn readdir(directory:*mut c_void)->*mut u8;
        fn closedir(directory:*mut c_void)->i32;
    }
    #[cfg(target_os="macos")] unsafe extern "C" {fn renameatx_np(a:i32,p:*const c_char,b:i32,q:*const c_char,flags:u32)->i32;fn __error()->*mut i32;}
    #[cfg(not(target_os="macos"))] unsafe extern "C" {fn __errno_location()->*mut i32;}
    pub fn reparse(_:&Metadata)->bool{false}
    pub fn directory(path:&Path)->std::io::Result<File>{OpenOptions::new().read(true).custom_flags(super::posix_open::physical_flags(true,false)).open(path)}
    fn opened(parent:&File,name:&str,flags:i32)->std::io::Result<File>{opened_with_mode(parent,name,flags,0o600)}

    fn opened_with_mode(parent:&File,name:&str,flags:i32,mode:u32)->std::io::Result<File>{
        let name=CString::new(name)?;let fd=unsafe{openat(parent.as_raw_fd(),name.as_ptr(),flags,mode)};
        if fd<0{return Err(std::io::Error::last_os_error());}let file=unsafe{File::from_raw_fd(fd)};
        if unsafe{fcntl(fd,2,1)}<0{return Err(std::io::Error::last_os_error());}Ok(file)
    }
    fn parent(anchor:&File,path:&str)->std::io::Result<(File,String)>{
        let mut pieces=path.split('/').collect::<Vec<_>>();let name=pieces.pop().unwrap_or("");
        if name.is_empty()||pieces.iter().chain(std::iter::once(&name)).any(|p|p.is_empty()||*p=="."||*p==".."){return Err(std::io::Error::other("Canonical anchored path required"));}
        let mut directory=anchor.try_clone()?;for part in pieces{directory=opened(&directory,part,super::posix_open::physical_flags(true,false))?;}Ok((directory,name.into()))
    }
    pub fn open_in(_root:&Path,anchor:&File,path:&str)->std::io::Result<File>{if path.is_empty(){return anchor.try_clone();}
        if let Some(result)=super::anchored_read::read_at(anchor,path){return result;}
        let(parent,name)=parent(anchor,path)?;opened(&parent,&name,super::posix_open::physical_flags(false,true))}
    pub fn create_in(_root:&Path,anchor:&File,name:&str,exclusive:bool)->std::io::Result<File>{let(parent,name)=parent(anchor,name)?;opened(&parent,&name,2|CREATE|super::posix_open::physical_flags(false,false)|if exclusive{EXCLUSIVE}else{0})}
    pub(super) fn replace_owned(directory:&File, name:&str, destination:&str)->std::io::Result<()> {
        let (from,to) = (CString::new(name)?,CString::new(destination)?);
        let fd = directory.as_raw_fd();
        if unsafe { renameat(fd,from.as_ptr(),fd,to.as_ptr()) }==0 { Ok(()) } else { Err(std::io::Error::last_os_error()) }
    }
    pub fn create_artifact(_root:&Path,anchor:&File,path:&str)->std::io::Result<File>{
        let (parent,name)=parent(anchor,path)?;
        opened_with_mode(&parent,&name,2|CREATE|EXCLUSIVE|super::posix_open::physical_flags(false,false),0o666)
    }

    pub fn create_artifact_directory(_root:&Path,anchor:&File,path:&str)->std::io::Result<()>{
        let (parent,name)=parent(anchor,path)?;
        let name=CString::new(name)?;
        if unsafe{mkdirat(parent.as_raw_fd(),name.as_ptr(),0o777)}==0{Ok(())}else{Err(std::io::Error::last_os_error())}
    }

    pub fn state_directory(root:&Path,anchor:&File,name:&str)->std::io::Result<File>{let c=CString::new(name)?;if unsafe{mkdirat(anchor.as_raw_fd(),c.as_ptr(),0o700)}!=0{let e=std::io::Error::last_os_error();if e.kind()!=std::io::ErrorKind::AlreadyExists{return Err(e);}}let file=open_in(root,anchor,name)?;if !file.metadata()?.is_dir(){return Err(std::io::Error::other("Physical source event directory required"));}Ok(file)}
    pub fn remove_in(_root:&Path,anchor:&File,name:&str)->std::io::Result<()>{let(parent,name)=parent(anchor,name)?;let name=CString::new(name)?;if unsafe{unlinkat(parent.as_raw_fd(),name.as_ptr(),0)}==0{Ok(())}else{Err(std::io::Error::last_os_error())}}
    pub(super) struct Directory(*mut c_void);
    impl Drop for Directory{fn drop(&mut self){unsafe{closedir(self.0);}}}
    unsafe fn errno()->*mut i32{#[cfg(target_os="macos")] {unsafe{__error()}} #[cfg(not(target_os="macos"))] {unsafe{__errno_location()}}}
    impl Directory {
        pub(super) fn from_file(file:File)->std::io::Result<Self>{
            let descriptor=file.into_raw_fd();let handle=unsafe{fdopendir(descriptor)};
            if handle.is_null(){let failure=std::io::Error::last_os_error();let _file=unsafe{File::from_raw_fd(descriptor)};return Err(failure);}
            Ok(Self(handle))
        }

        #[cfg(target_os="macos")]
        pub(super) fn open(anchor:&File)->std::io::Result<Self>{
            Self::from_file(opened(anchor,".",super::posix_open::physical_flags(true,false))?)
        }

        pub(super) fn next_name(&mut self)->std::io::Result<Option<String>>{
            loop {
                unsafe{*errno()=0;}let entry=unsafe{readdir(self.0)};
                if entry.is_null(){return if unsafe{*errno()}==0{Ok(None)}else{Err(std::io::Error::last_os_error())};}
                let length=unsafe{std::ptr::read_unaligned(entry.add(16).cast::<u16>())}as usize;
                #[cfg(target_os="macos")] let offset=21;
                #[cfg(not(target_os="macos"))] let offset=19;
                if length<=offset||length>4096{return Err(std::io::Error::other("Bounded native directory entry required"));}
                let bytes=unsafe{std::slice::from_raw_parts(entry.add(offset),length-offset)};
                let end=bytes.iter().position(|byte|*byte==0).ok_or_else(||std::io::Error::other("Terminated native filename required"))?;
                let name=std::str::from_utf8(&bytes[..end]).map_err(|_|std::io::Error::other("Unicode filename required"))?;
                if name!="."&&name!=".."{return Ok(Some(name.into()));}
            }
        }
    }
    pub fn names(root:&Path,anchor:&File,path:&str,cancel:&AtomicBool)->std::io::Result<Vec<String>>{names_while(root,anchor,path,&||cancel.load(Ordering::Acquire))}
    pub fn names_while(root:&Path,anchor:&File,path:&str,cancel:&dyn Fn()->bool)->std::io::Result<Vec<String>>{
        let file=if path.is_empty(){opened(anchor,".",super::posix_open::physical_flags(true,false))?}else{open_in(root,anchor,path)?};
        let mut directory=Directory::from_file(file)?;let mut names=Vec::new();
        loop{
            if cancel(){return Err(std::io::Error::new(std::io::ErrorKind::Interrupted,"Source listing cancelled"));}
            let Some(name)=directory.next_name()? else{break;};
            names.push(name);if names.len()>MAXIMUM_DIRECTORY_ENTRIES{break;}
        }Ok(names)
    }
    pub fn stamp(file:&File)->std::io::Result<Stamp>{let m=file.metadata()?;Ok(Stamp{identity:(m.dev(),m.ino()),length:m.len(),modified:m.modified().ok(),change:(m.ctime(),m.ctime_nsec()),links:m.nlink(),mode:m.mode()})}
    pub fn recovery_order<'a>(stage:&'a str,prior:&'a str)->[&'a str;2]{[stage,prior]}
    pub fn publish(_root:&Path,anchor:&File,path:&str,_store:&Path,store:&File,stage:&str,_prior:&str)->std::io::Result<String>{
        let(parent,target)=parent(anchor,path)?;let(a,b)=(CString::new(stage)?,CString::new(target)?);
        #[cfg(target_os="macos")] let swapped=unsafe{renameatx_np(store.as_raw_fd(),a.as_ptr(),parent.as_raw_fd(),b.as_ptr(),2)};
        #[cfg(target_os="linux")] let swapped=super::linux_rename::rename_at(store.as_raw_fd(),&a,parent.as_raw_fd(),&b,2);
        #[cfg(not(any(target_os="macos",target_os="linux")))] let swapped=-1;
        if swapped!=0{return Err(std::io::Error::last_os_error());}store.sync_all()?;parent.sync_all()?;Ok(stage.into())
    }

    pub fn create_directory_in(_root:&Path,anchor:&File,path:&str)->std::io::Result<()>{let(parent,name)=parent(anchor,path)?;let c=CString::new(name)?;if unsafe{mkdirat(parent.as_raw_fd(),c.as_ptr(),0o700)}!=0{Err(std::io::Error::last_os_error())}else{Ok(())}}
    pub fn remove_empty_in(_root:&Path,anchor:&File,path:&str)->std::io::Result<()>{let(parent,name)=parent(anchor,path)?;let c=CString::new(name)?;#[cfg(target_os="macos")]let flags=0x80;#[cfg(not(target_os="macos"))]let flags=0x200;if unsafe{unlinkat(parent.as_raw_fd(),c.as_ptr(),flags)}==0{Ok(())}else{Err(std::io::Error::last_os_error())}}
    pub fn move_no_replace(_root:&Path,anchor:&File,path:&str,_target:&Path,target:&File,destination:&str)->std::io::Result<()>{
        let(source,name)=parent(anchor,path)?;let(target,to)=parent(target,destination)?;let(a,b)=(CString::new(name)?,CString::new(to)?);
        #[cfg(target_os="macos")]let result=unsafe{renameatx_np(source.as_raw_fd(),a.as_ptr(),target.as_raw_fd(),b.as_ptr(),4)};
        #[cfg(target_os="linux")]let result=super::linux_rename::rename_at(source.as_raw_fd(),&a,target.as_raw_fd(),&b,1);
        #[cfg(not(any(target_os="macos",target_os="linux")))]return Err(std::io::Error::new(std::io::ErrorKind::Unsupported,"Qualified exclusive rename required"));
        #[cfg(any(target_os="macos",target_os="linux"))]if result==0{Ok(())}else{Err(std::io::Error::last_os_error())}
    }
    pub fn sync_parents(_root:&Path,anchor:&File,path:&str,_target:&Path,target:&File,destination:&str)->std::io::Result<()>{let(source,_)=parent(anchor,path)?;let(target,_)=parent(target,destination)?;source.sync_all()?;target.sync_all()}
}

#[cfg(any(windows, test))]
#[path = "🪟️observed-mode/🦀️.rs"]
mod windows_facts;

#[cfg(windows)]
mod native {
    use super::*;
    use std::os::windows::{ffi::OsStrExt,fs::{MetadataExt,OpenOptionsExt},io::AsRawHandle};
    #[repr(C)] struct Info{attributes:u32,creation:[u32;2],access:[u32;2],write:[u32;2],volume:u32,size_high:u32,size_low:u32,links:u32,index_high:u32,index_low:u32}
    #[repr(C)] struct BasicInfo { creation:i64, access:i64, write:i64, change:i64, attributes:u32 }
    const FILE_BASIC_INFO: u32 = 0;
    use super::windows_facts::{REPARSE_POINT, observed_mode};
    #[link(name="Kernel32")] unsafe extern "system"{
        fn SetFileInformationByHandle(file:*mut std::ffi::c_void,kind:u32,information:*const std::ffi::c_void,length:u32)->i32;
        fn GetFileInformationByHandle(file:*mut std::ffi::c_void,info:*mut Info)->i32;
        fn GetFileInformationByHandleEx(file:*mut std::ffi::c_void,class:u32,info:*mut std::ffi::c_void,bytes:u32)->i32;
        fn GetVolumeInformationByHandleW(file:*mut std::ffi::c_void,volume_name:*mut u16,volume_name_length:u32,
            serial:*mut u32,maximum_component:*mut u32,flags:*mut u32,filesystem_name:*mut u16,filesystem_name_length:u32)->i32;
        fn GetFinalPathNameByHandleW(file:*mut std::ffi::c_void,path:*mut u16,capacity:u32,flags:u32)->u32;
        fn ReplaceFileW(target:*const u16,stage:*const u16,prior:*const u16,flags:u32,exclude:*mut std::ffi::c_void,reserved:*mut std::ffi::c_void)->i32;
    }
    pub fn reparse(m:&Metadata)->bool{m.file_attributes() & REPARSE_POINT != 0}
    pub fn directory(path:&Path)->std::io::Result<File>{directory_with_sharing(path,3)}
    pub fn directory_with_sharing(path:&Path,sharing:u32)->std::io::Result<File>{let file=OpenOptions::new().read(true).share_mode(sharing).custom_flags(0x02200000).open(path)?;let facts=file.metadata()?;if !facts.is_dir()||reparse(&facts){return Err(std::io::Error::other("Physical directory handle required"));}Ok(file)}
    pub(super) fn actual(file:&File)->std::io::Result<PathBuf>{let mut wide=[0u16;257];let size=unsafe{GetFinalPathNameByHandleW(file.as_raw_handle(),wide.as_mut_ptr(),wide.len()as u32,0)};if size==0{return Err(std::io::Error::last_os_error());}if size as usize>=wide.len(){return Err(std::io::Error::other("Bounded native path required"));}use std::os::windows::ffi::OsStringExt;Ok(PathBuf::from(std::ffi::OsString::from_wide(&wide[..size as usize])))}
    struct Pin{path:PathBuf,_parents:Vec<File>}
    fn pin(anchor:&File,path:&str)->std::io::Result<Pin>{
        let mut physical=actual(anchor)?;let mut parents=vec![anchor.try_clone()?];let mut pieces=path.split('/').collect::<Vec<_>>();let name=pieces.pop().unwrap_or("");
        if name.is_empty()||pieces.iter().chain(std::iter::once(&name)).any(|p|p.is_empty()||*p=="."||*p==".."){return Err(std::io::Error::other("Canonical anchored path required"));}
        for part in pieces{physical.push(part);parents.push(directory(&physical)?);}physical.push(name);if physical.as_os_str().encode_wide().count()>MAXIMUM_PATH_UNITS{return Err(std::io::Error::other("Bounded physical path required"));}Ok(Pin{path:physical,_parents:parents})
    }
    pub(super) fn open_in_with_sharing(anchor: &File, path: &str, sharing: u32) -> std::io::Result<File> {
        if path.is_empty() { return anchor.try_clone(); }
        let pinned = pin(anchor, path)?;
        let file = OpenOptions::new().read(true).share_mode(sharing).custom_flags(0x02200000).open(&pinned.path)?;
        if reparse(&file.metadata()?) { return Err(std::io::Error::other("Physical source file required")); }
        Ok(file)
    }
    pub fn open_in(_root:&Path,anchor:&File,path:&str)->std::io::Result<File>{open_in_with_sharing(anchor,path,3)}
    pub fn create_in(_root:&Path,anchor:&File,path:&str,exclusive:bool)->std::io::Result<File>{let pinned=pin(anchor,path)?;let mut options=OpenOptions::new();options.read(true).write(true).share_mode(7).custom_flags(0x00200000);if exclusive{options.create_new(true);}else{options.create(true).truncate(false);}let file=options.open(&pinned.path)?;if reparse(&file.metadata()?){return Err(std::io::Error::other("Physical event file required"));}Ok(file)}
    pub fn state_directory(_root:&Path,anchor:&File,name:&str)->std::io::Result<File>{let pinned=pin(anchor,name)?;match fs::create_dir(&pinned.path){Ok(())=>{},Err(e)if e.kind()==std::io::ErrorKind::AlreadyExists=>{},Err(e)=>return Err(e)}directory(&pinned.path)}
    pub fn remove_in(_root:&Path,anchor:&File,name:&str)->std::io::Result<()>{let pinned=pin(anchor,name)?;fs::remove_file(&pinned.path)}
    pub fn names(root:&Path,anchor:&File,path:&str,cancel:&AtomicBool)->std::io::Result<Vec<String>>{names_while(root,anchor,path,&||cancel.load(Ordering::Acquire))}
    pub fn names_while(root:&Path,anchor:&File,path:&str,cancel:&dyn Fn()->bool)->std::io::Result<Vec<String>>{let file=open_in(root,anchor,path)?;let physical=actual(&file)?;let mut names=Vec::new();for entry in fs::read_dir(physical)?{if cancel(){return Err(std::io::Error::new(std::io::ErrorKind::Interrupted,"Source listing cancelled"));}names.push(entry?.file_name().into_string().map_err(|_|std::io::Error::other("Unicode source filename required"))?);if names.len()>MAXIMUM_DIRECTORY_ENTRIES{break;}}Ok(names)}
    pub fn retire_original(anchor: &File, name: &str, expected: &EntryFacts) -> Result<(), Error> {
        const DELETE: u32 = 0x10000;
        const FILE_READ_ATTRIBUTES: u32 = 0x80;
        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x00200000;
        let pinned = pin(anchor, name).map_err(|failure| io(name, failure))?;
        let file = OpenOptions::new().access_mode(DELETE | FILE_READ_ATTRIBUTES)
            .share_mode(1).custom_flags(FILE_FLAG_OPEN_REPARSE_POINT).open(&pinned.path)
            .map_err(|failure| io(name, failure))?;
        if EntryFacts::from_handle(&file, name)? != *expected {
            return Err(error(ErrorKind::Conflict, name, "Original owned file required"));
        }
        remove_owned_stage(&file).map_err(|failure|io(name,failure))
    }

    pub fn ntfs(file: &File) -> std::io::Result<bool> {
        let mut name = [0u16; 32];
        let status = unsafe { GetVolumeInformationByHandleW(file.as_raw_handle(),std::ptr::null_mut(),0,
            std::ptr::null_mut(),std::ptr::null_mut(),std::ptr::null_mut(),name.as_mut_ptr(),name.len() as u32) };
        if status == 0 { return Err(std::io::Error::last_os_error()); }
        Ok(name[..5] == [78,84,70,83,0])
    }

    pub(super) fn information(file:&File,class:u32,output:&mut [u64])->std::io::Result<()> {
        let bytes=u32::try_from(std::mem::size_of_val(output)).map_err(|_|std::io::ErrorKind::InvalidInput)?;
        let ok=unsafe { GetFileInformationByHandleEx(file.as_raw_handle(),class,output.as_mut_ptr().cast(),bytes) };
        if ok==0 { Err(std::io::Error::last_os_error()) } else { Ok(()) }
    }

    pub fn stamp(file: &File) -> std::io::Result<Stamp> {
        let mut info = std::mem::MaybeUninit::<Info>::uninit();
        if unsafe { GetFileInformationByHandle(file.as_raw_handle(),info.as_mut_ptr()) } == 0 {
            return Err(std::io::Error::last_os_error());
        }
        let mut basic = std::mem::MaybeUninit::<BasicInfo>::uninit();
        if unsafe { GetFileInformationByHandleEx(file.as_raw_handle(),FILE_BASIC_INFO,basic.as_mut_ptr().cast(),std::mem::size_of::<BasicInfo>() as u32) } == 0 {
            return Err(std::io::Error::last_os_error());
        }
        let info = unsafe { info.assume_init() };
        let basic = unsafe { basic.assume_init() };
        let ticks = basic.write as u64;
        if basic.attributes & REPARSE_POINT != 0 || basic.attributes != info.attributes ||
            ticks != ((u64::from(info.write[1]) << 32) | u64::from(info.write[0])) {
            return Err(std::io::Error::other("Original physical file changed during observation"));
        }
        let length = (u64::from(info.size_high) << 32) | u64::from(info.size_low);
        let index = (u64::from(info.index_high) << 32) | u64::from(info.index_low);
        let duration = std::time::Duration::from_secs(ticks / 10_000_000) + std::time::Duration::from_nanos((ticks % 10_000_000) * 100);
        let modified = (std::time::UNIX_EPOCH - std::time::Duration::from_secs(11_644_473_600)).checked_add(duration);
        Ok(Stamp { identity: (u64::from(info.volume),index), length, modified, change: (basic.change,0), links: u64::from(info.links), mode: observed_mode(basic.attributes) })
    }
    pub fn recovery_order<'a>(stage:&'a str,prior:&'a str)->[&'a str;2]{[prior,stage]}
    pub fn publish(_root:&Path,anchor:&File,path:&str,_store:&Path,store:&File,stage:&str,prior:&str)->std::io::Result<String>{let target=pin(anchor,path)?;let staged=pin(store,stage)?;let backup=pin(store,prior)?;if fs::symlink_metadata(&backup.path).is_ok(){return Err(std::io::Error::other("New predecessor path required"));}let wide=|p:&Path|p.as_os_str().encode_wide().chain(Some(0)).collect::<Vec<u16>>();let(a,b,c)=(wide(&target.path),wide(&staged.path),wide(&backup.path));if unsafe{ReplaceFileW(a.as_ptr(),b.as_ptr(),c.as_ptr(),0,std::ptr::null_mut(),std::ptr::null_mut())}==0{Err(std::io::Error::last_os_error())}else{Ok(prior.into())}}

    pub fn create_directory_in(_root:&Path,anchor:&File,path:&str)->std::io::Result<()>{let pinned=pin(anchor,path)?;fs::create_dir(&pinned.path)}
    pub(super) fn create_owned_stage(anchor:&File,name:&str) -> std::io::Result<File> {
        const DATA_READ_WRITE_AND_DELETE:u32=0xc0010000;
        const OPEN_REPARSE_POINT:u32=0x00200000;
        let path=pin(anchor,name)?;
        OpenOptions::new().write(true).access_mode(DATA_READ_WRITE_AND_DELETE).share_mode(0)
            .custom_flags(OPEN_REPARSE_POINT).create_new(true).open(&path.path)
    }

    pub(super) fn remove_owned_stage(file:&File) -> std::io::Result<()> {
        const FILE_DISPOSITION_INFO:u32=4;
        let delete:u8=1;
        if unsafe { SetFileInformationByHandle(file.as_raw_handle(),FILE_DISPOSITION_INFO,std::ptr::from_ref(&delete).cast(),1) }==0 {
            Err(std::io::Error::last_os_error())
        } else { Ok(()) }
    }

    pub(super) fn rename_owned_stage(anchor:&File,file:&File,name:&str,replace:bool) -> std::io::Result<()> {
        let destination=pin(anchor,name)?;
        super::native_publication::rename_by_handle(file,&destination.path,replace)
    }

    pub fn create_artifact(root:&Path,anchor:&File,path:&str)->std::io::Result<File>{create_in(root,anchor,path,true)}
    pub fn create_artifact_directory(root:&Path,anchor:&File,path:&str)->std::io::Result<()>{create_directory_in(root,anchor,path)}
    pub fn remove_empty_in(_root:&Path,anchor:&File,path:&str)->std::io::Result<()>{let pinned=pin(anchor,path)?;fs::remove_dir(&pinned.path)}
    pub fn move_no_replace(_root:&Path,anchor:&File,path:&str,_target:&Path,target:&File,destination:&str)->std::io::Result<()>{
        let source=pin(anchor,path)?;let destination=pin(target,destination)?;
        let file=OpenOptions::new().access_mode(0x10000|0x80).share_mode(3).custom_flags(0x82200000).open(&source.path)?;
        if reparse(&file.metadata()?){return Err(std::io::Error::other("Physical rename source required"));}
        super::native_publication::rename_by_handle(&file,&destination.path,false)
    }
    pub fn sync_parents(_root:&Path,_anchor:&File,_path:&str,_target:&Path,_target_anchor:&File,_destination:&str)->std::io::Result<()>{Ok(())}
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;

#[cfg(not(any(unix,windows)))]
mod native {
    use super::*;
    fn unavailable<T>()->std::io::Result<T>{Err(std::io::Error::new(std::io::ErrorKind::Unsupported,"Native source workspace requires a qualified host filesystem"))}
    pub fn reparse(_:&Metadata)->bool{false}
    pub fn directory(_:&Path)->std::io::Result<File>{unavailable()}
    pub fn open_in(_:&Path,_:&File,_:&str)->std::io::Result<File>{unavailable()}
    pub fn create_in(_:&Path,_:&File,_:&str,_:bool)->std::io::Result<File>{unavailable()}
    pub fn state_directory(_:&Path,_:&File,_:&str)->std::io::Result<File>{unavailable()}
    pub fn remove_in(_:&Path,_:&File,_:&str)->std::io::Result<()>{unavailable()}
    pub fn names(_:&Path,_:&File,_:&str,_:&AtomicBool)->std::io::Result<Vec<String>>{unavailable()}
    pub fn names_while(_:&Path,_:&File,_:&str,_:&dyn Fn()->bool)->std::io::Result<Vec<String>>{unavailable()}
    pub fn stamp(_:&File)->std::io::Result<Stamp>{unavailable()}
    pub fn recovery_order<'a>(stage:&'a str,prior:&'a str)->[&'a str;2]{[stage,prior]}
    pub fn publish(_:&Path,_:&File,_:&str,_:&Path,_:&File,_:&str,_:&str)->std::io::Result<String>{unavailable()}
    pub fn create_directory_in(_:&Path,_:&File,_:&str)->std::io::Result<()>{unavailable()}
    pub fn create_artifact(_:&Path,_:&File,_:&str)->std::io::Result<File>{unavailable()}
    pub fn create_artifact_directory(_:&Path,_:&File,_:&str)->std::io::Result<()>{unavailable()}
    pub fn remove_empty_in(_:&Path,_:&File,_:&str)->std::io::Result<()>{unavailable()}
    pub fn move_no_replace(_:&Path,_:&File,_:&str,_:&Path,_:&File,_:&str)->std::io::Result<()>{unavailable()}
    pub fn sync_parents(_:&Path,_:&File,_:&str,_:&Path,_:&File,_:&str)->std::io::Result<()>{unavailable()}
}

#[cfg(test)]
#[path="🎮️management/🧪️tests/🦀️.rs"]
mod management_tests;

#[cfg(test)]
#[path="🎮️management/🕰️history/🧪️tests/🦀️.rs"]
mod history_tests;
