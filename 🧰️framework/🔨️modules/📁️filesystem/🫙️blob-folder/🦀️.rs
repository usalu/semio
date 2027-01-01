//! 🫙️ A content-addressed blob store in a folder: `<folder>/.semio/blobs/<2 hex>/<62 hex>`, each file holding exactly the
//! bytes its BLAKE3 address hashes. A batch is durable when it returns, so blobs go in before anything names them:
//! [`BlobFolder::secure`] copies the whole tree behind a root before a log may name it.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::hash::Hash;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

#[path = "📂️regular-file.rs"]
mod regular_file;
pub use regular_file::open_regular_read;

#[path = "📏️exact-blob.rs"]
mod exact_blob;
pub use exact_blob::{ExactBlobFile, ExactBlobRead, EXACT_BLOB_FRAGMENT_MAX_BYTES};


/// 🔏️ The BLAKE3 digest of a blob's bytes.
pub type BlobAddress = [u8; 32];

/// 🧱️ Largest blob a plugin guest writes: one raw 128×128 RGBA8 tile.
pub const GUEST_BLOB_MAXIMUM_BYTES: usize = 65_536;

/// ⛔️ Why a blob was not stored or read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlobError {
    /// 🔤️ Text that is not 64 lower case hex characters.
    Address,
    /// 🙅️ Offered bytes that do not hash to their address; nothing was written for them.
    Mismatch(BlobAddress),
    /// 💥️ A stored file that does not hash to its address.
    Corrupt(BlobAddress),
    /// 📭️ A named blob that neither this folder nor a source holds.
    Missing(BlobAddress),
    /// 🌳️ A blob that is not what the tree naming it holds there.
    Malformed(BlobAddress),
    /// 📏️ A guest blob of this many bytes, above [`GUEST_BLOB_MAXIMUM_BYTES`].
    Extent(usize),
    /// 🛑️ The caller cancelled between two files.
    Cancelled,
    /// 💾️ The file system refused.
    Io(io::ErrorKind, String),
}

impl fmt::Display for BlobError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Address => formatter.write_str("blob address must be 64 lower case hex characters"),
            Self::Mismatch(address) => write!(formatter, "bytes do not match blob address {}", hex(address)),
            Self::Corrupt(address) => write!(formatter, "stored blob {} does not match its address", hex(address)),
            Self::Missing(address) => write!(formatter, "blob {} is nowhere", hex(address)),
            Self::Malformed(address) => write!(formatter, "blob {} is not what its tree holds there", hex(address)),
            Self::Extent(length) => write!(formatter, "a guest blob of {length} bytes exceeds {GUEST_BLOB_MAXIMUM_BYTES}"),
            Self::Cancelled => formatter.write_str("blob batch cancelled"),
            Self::Io(_, message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for BlobError {}

impl From<io::Error> for BlobError {
    fn from(error: io::Error) -> Self {
        Self::Io(error.kind(), error.to_string())
    }
}

/// 🔎️ A named blob that is not here yet is pending, for example while a shared folder replicates, never corrupt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlobRead {
    Present(Vec<u8>),
    Pending,
}

/// 📊️ Files and bytes of a batch written so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlobProgress {
    pub completed: usize,
    pub total: usize,
    pub bytes: u64,
}

/// 🔤️ The lower case hex text of an address.
pub fn hex(address: &BlobAddress) -> String {
    address.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// 🔡️ The address of lower case hex text.
pub fn parse_address(text: &str) -> Result<BlobAddress, BlobError> {
    if text.len() != 64 || !text.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(BlobError::Address);
    }
    let mut address = [0; 32];
    for (at, byte) in address.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[at * 2..at * 2 + 2], 16).map_err(|_| BlobError::Address)?;
    }
    Ok(address)
}

/// 🗄️ The blob directory of one document folder. Any number of writers and processes may share it.
#[derive(Clone, Debug)]
pub struct BlobFolder {
    blobs: PathBuf,
}

impl BlobFolder {
    /// 📁️ The store of the document folder `folder`.
    pub fn in_folder(folder: &Path) -> Self {
        Self::at(folder.join(".semio").join("blobs"))
    }

    /// 📌️ The store whose shard directories live directly in `blobs`.
    pub fn at(blobs: impl Into<PathBuf>) -> Self {
        Self { blobs: blobs.into() }
    }

    /// 🧭️ The file of `address`.
    pub fn path(&self, address: &BlobAddress) -> PathBuf {
        let name = hex(address);
        self.blobs.join(&name[..2]).join(&name[2..])
    }

    /// 📖️ The verified bytes of `address`, or pending.
    pub fn read(&self, address: &BlobAddress) -> Result<BlobRead, BlobError> {
        Self::verify_read(address, fs::read(self.path(address)))
    }

    /// 📂️ Opens one exact-sized regular blob under this explicitly selected folder.
    pub fn open_exact(&self, address: &BlobAddress, length: usize) -> Result<Option<ExactBlobFile>, BlobError> {
        ExactBlobFile::open(&self.path(address), *address, length)
    }

    fn read_bounded(&self, address: &BlobAddress) -> Result<BlobRead, BlobError> {
        let read = || -> io::Result<Vec<u8>> {
            let file = open_regular_read(&self.path(address))?;
            let mut bytes = Vec::new();
            file.take(GUEST_BLOB_MAXIMUM_BYTES as u64 + 1).read_to_end(&mut bytes)?;
            Ok(bytes)
        };
        let result = read();
        if result.as_ref().is_ok_and(|bytes| bytes.len() > GUEST_BLOB_MAXIMUM_BYTES) {
            return Err(BlobError::Extent(GUEST_BLOB_MAXIMUM_BYTES + 1));
        }
        Self::verify_read(address, result)
    }

    fn verify_read(address: &BlobAddress, result: io::Result<Vec<u8>>) -> Result<BlobRead, BlobError> {
        match result {
            Ok(bytes) if semio_framework_hash::hash(&bytes).as_bytes() == address => Ok(BlobRead::Present(bytes)),
            Ok(_) => Err(BlobError::Corrupt(*address)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(BlobRead::Pending),
            Err(error) => Err(error.into()),
        }
    }

    /// ❓️ Whether a file exists for `address`; only `read` verifies it.
    pub fn contains(&self, address: &BlobAddress) -> bool {
        self.path(address).is_file()
    }

    /// 🗑️ Removes `address`; an absent blob is already removed.
    pub fn remove(&self, address: &BlobAddress) -> Result<(), BlobError> {
        match fs::remove_file(self.path(address)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error.into()),
            _ => Ok(()),
        }
    }

    /// 📤️ The host half of a guest's `blob-write`: stores `bytes` durably and answers their address text.
    pub fn write_content(&self, bytes: &[u8]) -> Result<String, BlobError> {
        if bytes.len() > GUEST_BLOB_MAXIMUM_BYTES {
            return Err(BlobError::Extent(bytes.len()));
        }
        let address = *semio_framework_hash::hash(bytes).as_bytes();
        let mut batch = self.batch();
        batch.put(&address, bytes)?;
        batch.commit()?;
        Ok(hex(&address))
    }

    /// 📥️ The host half of a guest's `blob-load`: the verified bytes of `address` from the first folder that holds them.
    /// A damaged copy is passed over while a later folder holds a good one.
    pub fn read_content(folders: &[&Self], address: &BlobAddress) -> Result<Vec<u8>, BlobError> {
        Self::read_content_using(folders, address, Self::read)
    }

    fn read_content_using(folders: &[&Self], address: &BlobAddress, read: fn(&Self, &BlobAddress) -> Result<BlobRead, BlobError>) -> Result<Vec<u8>, BlobError> {
        let mut refused = BlobError::Missing(*address);
        for folder in folders {
            match read(folder, address) {
                Ok(BlobRead::Present(bytes)) => return Ok(bytes),
                Ok(BlobRead::Pending) => {}
                Err(error) => refused = error,
            }
        }
        Err(refused)
    }

    /// 🔐️ Makes every blob reachable from `roots` durable here, copying from `sources` what is not here yet. `children`
    /// checks one blob and names the blobs it names; `None` refuses it. A log names a root only after `Ok`. Links already in
    /// `secured` are not walked again; the walked ones are added to it once durable. `cancelled` is asked before each blob
    /// and `progress` told after it, with a total that grows as trees are read.
    pub fn secure<K: Copy + Eq + Hash>(
        &self,
        sources: &[&Self],
        roots: &[(BlobAddress, K)],
        children: &dyn Fn(BlobAddress, K, &[u8]) -> Option<Vec<(BlobAddress, K)>>,
        cancelled: &dyn Fn() -> bool,
        progress: &mut dyn FnMut(BlobProgress),
        secured: &mut HashSet<(BlobAddress, K)>,
    ) -> Result<(), BlobError> {
        let folders: Vec<&Self> = std::iter::once(self).chain(sources.iter().copied()).collect();
        let mut batch = self.batch();
        let (mut pending, mut walked, mut written) = (roots.to_vec(), HashSet::new(), 0);
        while let Some(link) = pending.pop() {
            if secured.contains(&link) || !walked.insert(link) {
                continue;
            }
            if cancelled() {
                return Err(BlobError::Cancelled);
            }
            let (address, kind) = link;
            let bytes = Self::read_content(&folders, &address)?;
            pending.extend(children(address, kind, &bytes).ok_or(BlobError::Malformed(address))?);
            batch.put(&address, &bytes)?;
            written += bytes.len() as u64;
            progress(BlobProgress { completed: walked.len(), total: walked.len() + pending.len(), bytes: written });
        }
        batch.commit()?;
        secured.extend(walked);
        Ok(())
    }

    /// 🧺️ A batch for blobs produced one at a time.
    pub fn batch(&self) -> BlobBatch<'_> {
        BlobBatch { folder: self, directories: BTreeSet::new() }
    }

    /// 📥️ Stores `blobs` in order and returns once all of them are durable. `cancelled` is asked before each file and
    /// `progress` told after it. After a refusal the earlier files stay, unnamed and harmless.
    pub fn store(&self, blobs: &[(BlobAddress, &[u8])], cancelled: &dyn Fn() -> bool, progress: &mut dyn FnMut(BlobProgress)) -> Result<(), BlobError> {
        let mut batch = self.batch();
        let mut written = 0;
        for (completed, (address, bytes)) in blobs.iter().enumerate() {
            if cancelled() {
                return Err(BlobError::Cancelled);
            }
            batch.put(address, bytes)?;
            written += bytes.len() as u64;
            progress(BlobProgress { completed: completed + 1, total: blobs.len(), bytes: written });
        }
        batch.commit()
    }
}

/// 🧺️ Files written but not yet durable: nothing may name them before `commit` returns.
#[must_use = "a batch is durable only after commit"]
#[derive(Debug)]
pub struct BlobBatch<'a> {
    folder: &'a BlobFolder,
    directories: BTreeSet<PathBuf>,
}

impl BlobBatch<'_> {
    /// ➕️ Writes one blob through a staged file that is flushed and renamed. An equal file is only flushed; a differing
    /// one is replaced.
    pub fn put(&mut self, address: &BlobAddress, bytes: &[u8]) -> Result<(), BlobError> {
        if semio_framework_hash::hash(bytes).as_bytes() != address {
            return Err(BlobError::Mismatch(*address));
        }
        let path = self.folder.path(address);
        let shard = path.parent().unwrap_or(&self.folder.blobs).to_path_buf();
        fs::create_dir_all(&shard)?;
        if holds(&path, bytes) {
            step()?;
            OpenOptions::new().read(true).write(true).open(&path)?.sync_data()?;
        } else {
            publish(&path, bytes)?;
        }
        self.directories.insert(shard);
        Ok(())
    }

    /// ✅️ Flushes the directory entries of everything put, once per directory.
    pub fn commit(mut self) -> Result<(), BlobError> {
        if self.directories.is_empty() {
            return Ok(());
        }
        let above = self.folder.blobs.ancestors().take(3).filter(|path| !path.as_os_str().is_empty());
        self.directories.extend(above.map(Path::to_path_buf));
        for directory in &self.directories {
            step()?;
            sync_directory(directory)?;
        }
        Ok(())
    }
}

/// 🧺️ A private blob source whose last handle retires only its own namespace.
#[derive(Clone, Debug)]
pub struct OwnedBlobSource(Arc<OwnedBlobDirectory>);

#[derive(Debug)]
struct OwnedBlobDirectory {
    root: PathBuf,
    folder: BlobFolder,
}

impl Drop for OwnedBlobDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

impl OwnedBlobSource {
    /// 🪪️ Compares the actual private source owner without reading its files.
    pub fn same_source(&self, other: &Self) -> bool { Arc::ptr_eq(&self.0, &other.0) }

    /// 🧭️ The application-owned parent of private picker namespaces.
    pub fn picker_parent() -> Option<PathBuf> {
        guest_data_root().map(|root| root.join("picker-blobs"))
    }

    /// 📂️ Creates an exclusively owned namespace under the given staging parent.
    pub fn create(parent: &Path) -> Result<Self, BlobError> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let maximum = parent.join("pffffffff-ffffffffffffffff").join("ff").join(format!(".{}.4294967295.18446744073709551615.stage", "f".repeat(62)));
        if maximum.as_os_str().len() > 256 {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "private blob path exceeds 256 bytes").into());
        }
        fs::create_dir_all(parent)?;
        loop {
            let root = parent.join(format!("p{:x}-{:x}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
            let mut builder = fs::DirBuilder::new();
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                builder.mode(0o700);
            }
            match builder.create(&root) {
                Ok(()) => return Ok(Self(Arc::new(OwnedBlobDirectory { folder: BlobFolder::at(&root), root }))),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error.into()),
            }
        }
    }

    /// 📤️ Stores one bounded blob and returns its verified address.
    pub fn write(&self, bytes: &[u8]) -> Result<BlobAddress, BlobError> {
        parse_address(&self.0.folder.write_content(bytes)?)
    }

    /// 📥️ Reads and verifies one blob while this handle retains its namespace.
    pub fn read(&self, address: &BlobAddress) -> Result<BlobRead, BlobError> {
        self.0.folder.read_bounded(address)
    }

    /// 🔐️ Secures roots into a destination while retaining every private source for the complete walk.
    pub fn secure_into<K: Copy + Eq + Hash>(
        destination: &BlobFolder,
        sources: &[&Self],
        other_sources: &[&BlobFolder],
        roots: &[(BlobAddress, K)],
        children: &dyn Fn(BlobAddress, K, &[u8]) -> Option<Vec<(BlobAddress, K)>>,
        cancelled: &dyn Fn() -> bool,
        progress: &mut dyn FnMut(BlobProgress),
        secured: &mut HashSet<(BlobAddress, K)>,
    ) -> Result<(), BlobError> {
        let folders: Vec<&BlobFolder> = sources.iter().map(|source| &source.0.folder).chain(other_sources.iter().copied()).collect();
        destination.secure(&folders, roots, children, cancelled, progress, secured)
    }

    /// 🔎️ Checks whether a verified blob is present in this source.
    pub fn contains(&self, address: &BlobAddress) -> Result<bool, BlobError> {
        self.read(address).map(|read| matches!(read, BlobRead::Present(_)))
    }
}

/// 🪪️ The exact mounted document binding whose host may capture private sources.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeBlobBinding {
    pub plugin_id: String,
    pub app_id: String,
    pub instance_id: u32,
    pub binding_generation: u64,
    pub actor_uri: String,
    pub document_key: String,
}

static PRIVATE_SOURCES: Mutex<BTreeMap<u64, (NativeBlobBinding, OwnedBlobSource)>> = Mutex::new(BTreeMap::new());

/// 🧷️ One registration keeps its source available only while its exact binding is held.
#[derive(Debug)]
pub struct NativeBlobRegistration(u64);

impl NativeBlobRegistration {
    /// 🧷️ Verifies this live guard against the exact binding and private source owner.
    pub fn matches(&self, binding: &NativeBlobBinding, source: &OwnedBlobSource) -> bool {
        PRIVATE_SOURCES.lock().unwrap_or_else(PoisonError::into_inner).get(&self.0).is_some_and(|(actual, owner)| actual == binding && owner.same_source(source))
    }
}

impl Drop for NativeBlobRegistration {
    fn drop(&mut self) {
        let removed = PRIVATE_SOURCES.lock().unwrap_or_else(PoisonError::into_inner).remove(&self.0);
        drop(removed);
    }
}

/// 🗂️ Registers one owner-verified source; dropping the returned guard revokes future captures.
pub fn register_owned_blob_source(binding: NativeBlobBinding, source: OwnedBlobSource) -> Result<NativeBlobRegistration, BlobError> {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let mut sources = PRIVATE_SOURCES.lock().unwrap_or_else(PoisonError::into_inner);
    if sources.len() >= 4096 { return Err(io::Error::other("private blob source capacity exceeded").into()); }
    let id = NEXT.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1)).map_err(|_| io::Error::other("private blob source identities exhausted"))?;
    sources.insert(id, (binding, source));
    Ok(NativeBlobRegistration(id))
}

/// 📚️ A captured source set retains its blobs until all in-flight readers finish.
#[derive(Clone, Debug)]
pub struct NativeBlobReadScope(Vec<OwnedBlobSource>);

impl NativeBlobReadScope {
    /// 🔎️ Whether this binding currently has private sources.
    pub fn is_empty(&self) -> bool { self.0.is_empty() }

    /// 🔢️ The number of captured private sources to probe individually.
    pub fn source_count(&self) -> usize { self.0.len() }

    /// 📂️ Probes one captured source without a global search or an eager body read.
    pub fn open_exact_source(&self, source: usize, address: &BlobAddress, length: usize) -> Result<Option<ExactBlobFile>, BlobError> {
        match self.0.get(source) {
            Some(source) => source.0.folder.open_exact(address, length),
            None => Ok(None),
        }
    }

    /// 📥️ Reads a bounded verified blob from the captured binding's private sources.
    pub fn read(&self, address: &BlobAddress) -> Result<BlobRead, BlobError> {
        self.read_with_folders(address, &[])
    }

    /// 📂️ Reads private sources followed by the durable folders of the same captured binding.
    pub fn read_with_folders(&self, address: &BlobAddress, durable: &[BlobFolder]) -> Result<BlobRead, BlobError> {
        let mut failure = None;
        for folder in self.0.iter().map(|source| &source.0.folder).chain(durable) {
            match folder.read_bounded(address) {
                Ok(BlobRead::Present(bytes)) => return Ok(BlobRead::Present(bytes)),
                Ok(BlobRead::Pending) => {},
                Err(error) => failure = Some(error),
            }
        }
        failure.map_or(Ok(BlobRead::Pending), Err)
    }
}

/// 📸️ Captures only sources belonging to the caller's already verified exact binding.
pub fn capture_owned_blob_sources(binding: &NativeBlobBinding) -> NativeBlobReadScope {
    NativeBlobReadScope(PRIVATE_SOURCES.lock().unwrap_or_else(PoisonError::into_inner).values().filter(|(owner, _)| owner == binding).map(|(_, source)| source.clone()).collect())
}

static MOUNTED: Mutex<Vec<BlobFolder>> = Mutex::new(Vec::new());
static WANTED: Mutex<BTreeSet<BlobAddress>> = Mutex::new(BTreeSet::new());

/// 🧯️ Most addresses remembered as asked for and not here.
const WANTED_MAXIMUM: usize = 4_096;

/// 🧭️ The folder this user's guests write blobs into: `<data directory>/semio/guest-blobs`, where the data directory is
/// `S_DATA_DIR` or else the platform's; `None` when the platform names none.
pub fn guest_staging() -> Option<BlobFolder> {
    guest_data_root().map(|data| BlobFolder::at(data.join("guest-blobs")))
}

fn guest_data_root() -> Option<PathBuf> {
    let absolute = |name: &str| std::env::var_os(name).map(PathBuf::from).filter(|path| path.is_absolute());
    let data = absolute("S_DATA_DIR").or_else(|| {
        let platform = if cfg!(target_os = "windows") {
            absolute("LOCALAPPDATA")
        } else if cfg!(target_os = "macos") {
            absolute("HOME").map(|home| home.join("Library/Application Support"))
        } else {
            absolute("XDG_DATA_HOME").or_else(|| absolute("HOME").map(|home| home.join(".local/share")))
        };
        platform.map(|root| root.join("semio"))
    });
    data
}

/// 🗻️ Lets guests of this process load the blobs of an open document folder.
pub fn mount(folder: &BlobFolder) {
    let mut mounted = MOUNTED.lock().unwrap_or_else(PoisonError::into_inner);
    if !mounted.iter().any(|held| held.blobs == folder.blobs) {
        mounted.push(folder.clone());
    }
}

/// 📤️ One guest `blob-write` of this process: durable in the staging folder, answered with its address text.
pub fn guest_write(bytes: &[u8]) -> Result<String, BlobError> {
    let staging = guest_staging().ok_or_else(|| BlobError::Io(io::ErrorKind::NotFound, "no user data directory for guest blobs".into()))?;
    staging.write_content(bytes)
}

/// 📥️ One guest `blob-load` of this process: from the staging folder, else from a mounted document folder.
pub fn guest_read(address: &str) -> Result<Vec<u8>, BlobError> {
    guest_read_using(&parse_address(address)?, BlobFolder::read)
}

/// 🧱️ Reads an authenticated guest tree blob with a fixed maximum before allocating its body.
pub fn guest_read_bounded(address: &BlobAddress) -> Result<Vec<u8>, BlobError> {
    guest_read_using(address, BlobFolder::read_bounded)
}

fn guest_read_using(address: &BlobAddress, read: fn(&BlobFolder, &BlobAddress) -> Result<BlobRead, BlobError>) -> Result<Vec<u8>, BlobError> {
    let staging = guest_staging();
    let mounted = MOUNTED.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let folders: Vec<&BlobFolder> = staging.iter().chain(&mounted).collect();
    let read = BlobFolder::read_content_using(&folders, address, read);
    if matches!(read, Err(BlobError::Missing(_))) {
        let mut wanted = WANTED.lock().unwrap_or_else(PoisonError::into_inner);
        if wanted.len() < WANTED_MAXIMUM {
            wanted.insert(*address);
        }
    }
    read
}

/// 📭️ Takes the addresses guests asked for and no folder held, for a shared space to fetch.
pub fn take_wanted() -> BTreeSet<BlobAddress> {
    std::mem::take(&mut WANTED.lock().unwrap_or_else(PoisonError::into_inner))
}

fn holds(path: &Path, bytes: &[u8]) -> bool {
    File::open(path).is_ok_and(|file| holds_reader(file, bytes))
}

fn holds_reader(mut reader: impl Read, bytes: &[u8]) -> bool {
    let mut buffer = [0; 8192];
    let mut offset = 0;
    loop {
        let remaining = bytes.len() - offset;
        let count = remaining.min(buffer.len() - 1) + 1;
        match reader.read(&mut buffer[..count]) {
            Ok(0) => return remaining == 0,
            Ok(read) if read > remaining || buffer[..read] != bytes[offset..offset + read] => return false,
            Ok(read) => offset += read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => return false,
        }
    }
}

fn publish(path: &Path, bytes: &[u8]) -> Result<(), BlobError> {
    static STAGED: AtomicU64 = AtomicU64::new(0);
    let name = path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    let staged = path.with_file_name(format!(".{name}.{}.{}.stage", std::process::id(), STAGED.fetch_add(1, Ordering::Relaxed)));
    let published = (|| {
        step()?;
        let mut file = File::create_new(&staged)?;
        step()?;
        file.write_all(bytes)?;
        step()?;
        file.sync_data()?;
        drop(file);
        step()?;
        fs::rename(&staged, path)
    })();
    match published {
        Ok(()) => Ok(()),
        Err(error) => {
            let _ = fs::remove_file(&staged);
            if holds(path, bytes) {
                OpenOptions::new().read(true).write(true).open(path)?.sync_data()?;
                Ok(())
            } else {
                Err(error.into())
            }
        }
    }
}

#[cfg(unix)]
fn sync_directory(path: &Path) -> io::Result<()> {
    File::open(path)?.sync_all()
}

#[cfg(not(unix))]
fn sync_directory(_path: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
thread_local! {
    static STEPS_LEFT: std::cell::Cell<usize> = const { std::cell::Cell::new(usize::MAX) };
}

fn step() -> io::Result<()> {
    #[cfg(test)]
    {
        if STEPS_LEFT.with(|left| left.replace(left.get().saturating_sub(1))) == 0 {
            STEPS_LEFT.with(|left| left.set(0));
            return Err(io::Error::other("stopped"));
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
