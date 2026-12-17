//! 🧾️ Reads an attached graph store under the image, mapping and journal transactions.

use super::GraphImageReadLeases;
use semio_framework_repo_cache_store::{observation_error, Charge, DirectoryAttachment, GraphMarker, GraphReservation, GraphReservationError, StoreIdentity};
use semio_framework_process_lease_transaction::QueuedRead;

#[cfg(target_os = "macos")]
use semio_framework_repo_cache_store::MountedGraphAttachment;
#[cfg(target_os = "macos")]
use std::time::Instant;

enum Platform {
    Directory(DirectoryAttachment),
    #[cfg(target_os = "macos")]
    Mounted(MountedGraphAttachment, Instant),
}

/// 📎️ The attachment observed under the original image and mapping grants.
pub struct GraphAttachment { platform: Platform }

struct AttachmentBacking<'a> {
    root: &'a std::path::Path,
    file: &'a std::path::Path,
    identity: StoreIdentity,
    maximum: u64,
    journal: &'a str,
}

impl GraphAttachment {
    fn backing(&self) -> AttachmentBacking<'_> {
        match &self.platform {
            Platform::Directory(store) => AttachmentBacking {
                root: store.root(),
                file: store.backing(),
                identity: store.identity(),
                maximum: store.maximum_physical_bytes(),
                journal: store.journal_resource(),
            },
            #[cfg(target_os = "macos")]
            Platform::Mounted(store, _) => AttachmentBacking {
                root: store.root(),
                file: store.backing(),
                identity: store.identity(),
                maximum: store.maximum_physical_bytes(),
                journal: store.journal_resource(),
            },
        }
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn require_compiler_mount(&self, deadline:Instant, cancelled:&dyn Fn()->bool) -> Result<(),GraphReservationError> {
        match &self.platform { Platform::Mounted(store,_)=>Ok(store.require_case_sensitive(deadline,cancelled)?), Platform::Directory(_)=>Err(GraphReservationError::Unsupported) }
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn recheck_at(&self, deadline:Instant, cancelled:&dyn Fn()->bool) -> Result<(),GraphReservationError> {
        match &self.platform { Platform::Mounted(store,_)=>Ok(store.recheck(deadline,cancelled)?), Platform::Directory(store)=>Ok(store.recheck(cancelled)?) }
    }

    /// 🎟️ Returns the journal resource computed from the original backing.
    pub fn journal_resource(&self) -> &str { self.backing().journal }

    pub(crate) fn root(&self) -> &std::path::Path { self.backing().root }

    pub(crate) fn recheck(&self, cancelled: &dyn Fn()->bool) -> Result<(),GraphReservationError> {
        match &self.platform {
            Platform::Directory(store) => Ok(store.recheck(cancelled)?),
            #[cfg(target_os = "macos")]
            Platform::Mounted(store, deadline) => Ok(store.recheck(*deadline, cancelled)?),
        }
    }
}

impl<'a> GraphImageReadLeases<'a> {
    /// 📎️ Verifies the active root and backing anchor under their original queued grants.
    pub fn observe_directory(&self, filesystem_bytes: u64, maximum_physical_bytes: u64, cancelled: &dyn Fn() -> bool) -> Result<GraphAttachment, GraphReservationError> {
        self.recheck()?;
        let attachment = DirectoryAttachment::observe(&self.keys.image_directory, filesystem_bytes, maximum_physical_bytes, cancelled)?;
        self.recheck()?;
        Ok(GraphAttachment { platform: Platform::Directory(attachment) })
    }

    /// 💽️ Verifies the image receipt and kernel attachment under their original queued grants.
    #[cfg(target_os = "macos")]
    pub fn observe_mounted(&self, filesystem_bytes: u64, maximum_physical_bytes: u64, deadline: Instant, cancelled: &dyn Fn() -> bool) -> Result<GraphAttachment, GraphReservationError> {
        self.recheck()?;
        let attachment = MountedGraphAttachment::observe(&self.keys.image_directory, filesystem_bytes, maximum_physical_bytes, deadline, cancelled)?;
        self.recheck()?;
        Ok(GraphAttachment { platform: Platform::Mounted(attachment, deadline) })
    }

    /// 📖️ Recovers the graph allocation under the exact third grant derived from the verified attachment.
    pub fn recover(self, attachment: GraphAttachment, journal: QueuedRead<'a>, capacity: u64, artifact_bytes: u64,
        cancelled: &dyn Fn() -> bool) -> Result<GraphStoreRead<'a>, GraphReservationError> {
        self.recover_charge(attachment,Some(journal),capacity,artifact_bytes,Charge::Graph,cancelled)
    }

    pub(crate) fn recover_charge(self, attachment:GraphAttachment, journal:Option<QueuedRead<'a>>, capacity:u64, artifact_bytes:u64,
        charge:Charge, cancelled:&dyn Fn()->bool) -> Result<GraphStoreRead<'a>,GraphReservationError> {
        if cancelled() { return Err(GraphReservationError::Cancelled); }
        let backing = attachment.backing();
        if backing.file.parent() != Some(self.keys.image_directory.as_path()) ||
            journal.as_ref().is_some_and(|held| !held.covers(self.directory, backing.journal)) {
            return Err(GraphReservationError::Invalid);
        }
        self.recheck()?;
        attachment.recheck(cancelled)?;
        let ceiling = capacity.min(backing.maximum);
        let reservation = if journal.is_some() {
            backing.identity.read_reservation(backing.root, backing.file, ceiling, artifact_bytes, charge, cancelled)?
        } else {
            backing.identity.read_reservation_snapshot(backing.root, backing.file, ceiling, artifact_bytes, charge, cancelled)?
        };
        let read = GraphStoreRead { image: self, attachment, journal, reservation };
        read.recheck(cancelled)?;
        Ok(read)
    }
}

/// 🔏️ Holds the graph charge, the exact backing attachment, the image and mapping transactions and, for a writer, the journal transaction; a reader of a sealed generation holds no journal transaction and proves its charge from the append-only journal.
pub struct GraphStoreRead<'a> {
    image: GraphImageReadLeases<'a>,
    attachment: GraphAttachment,
    journal: Option<QueuedRead<'a>>,
    reservation: GraphReservation,
}

impl GraphStoreRead<'_> {
    pub(crate) fn admitted_root(&self) -> &std::path::Path { self.attachment.root() }

    pub(crate) fn lease_namespace(&self) -> &std::path::Path { self.image.directory }

    pub(crate) fn allowance(&self) -> u64 { self.reservation.bytes() }

    /// 🔁️ Verifies the physical resources, receipt and original journal before using their projection.
    pub fn recheck(&self, cancelled: &dyn Fn() -> bool) -> Result<(), GraphReservationError> {
        if cancelled() { return Err(GraphReservationError::Cancelled); }
        self.image.recheck()?;
        if self.journal.as_ref().is_some_and(|held| !held.covers(self.image.directory, self.attachment.journal_resource())) { return Err(GraphReservationError::Changed); }
        self.attachment.recheck(cancelled)?;
        let backing = self.attachment.backing();
        self.reservation.recheck(backing.root, backing.file, cancelled)
    }

    /// 🪪️ Observes graph format only while both the opening and closing physical checks still hold.
    pub fn read_graph_marker(&self, cancelled: &dyn Fn() -> bool) -> Result<GraphMarker, GraphReservationError> {
        self.recheck(cancelled)?;
        let backing = self.attachment.backing();
        let marker = backing.identity.read_graph_marker(backing.root, backing.file, cancelled)?;
        self.recheck(cancelled)?;
        Ok(marker)
    }
}

/// 🧬️ Identifies the two content-addressed inventory namespaces owned by the Graph Store.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum GraphInputInventory {
    /// 📋️ Portable Source files captured for an input declaration.
    Source,
    /// 🔒️ Portable Cargo workspace lock and selected manifest.
    CargoLock,
}

impl GraphInputInventory {
    /// 📁️ Names the canonical physical inventory directory.
    pub fn directory(self) -> &'static str {
        match self {
            Self::Source => "build-input-closures",
            Self::CargoLock => "build-lock-closures",
        }
    }
}

/// 📁️ Provides descriptor-anchored generation and inventory reads during a scoped graph query.
pub struct GraphGenerationFiles<'a> {
    directory: semio_framework_filesystem_workspace::Workspace,
    device: u64,
    ceiling: u64,
    cancelled: &'a dyn Fn()->bool,
}

impl<'a> GraphGenerationFiles<'a> {
    /// 🪞️ Opens the same bounded reads over a plain directory that no lease protects, for the retained copy of a sealed generation.
    pub(crate) fn over(directory: semio_framework_filesystem_workspace::Workspace, device: u64, ceiling: u64, cancelled: &'a dyn Fn()->bool) -> Self {
        Self { directory, device, ceiling, cancelled }
    }
}

impl GraphGenerationFiles<'_> {
    /// 🕓️ Reads the modification time used by the local sealed-generation age notice.
    pub fn modified_ms(&self, relative: &str) -> Option<u64> {
        let path = format!("generations/{relative}");
        let entry = self.directory.entry_facts(&path,self.cancelled).ok()??;
        if entry.directory || entry.link_count()!=1 || entry.physical_identity().0!=self.device { return None; }
        entry.modified?.duration_since(std::time::UNIX_EPOCH).ok()?.as_millis().try_into().ok()
    }

    /// 📄️ Streams a bounded regular generation file and verifies that the name still identifies the original.
    pub fn visit(&self, relative: &str, maximum: u64, visitor: &mut dyn FnMut(&[u8])) -> Result<bool,GraphReservationError> {
        self.visit_regular(&format!("generations/{relative}"),maximum,visitor)
    }

    /// 🎯️ Streams only the given ascending byte ranges of a bounded regular generation file under the same name and descriptor checks.
    pub fn visit_ranges(&self, relative: &str, maximum: u64, ranges: &[std::ops::Range<u64>], visitor: &mut dyn FnMut(usize,&[u8])) -> Result<bool,GraphReservationError> {
        use semio_framework_filesystem_workspace::ErrorKind;
        self.directory.observe_owned_file_ranges(&format!("generations/{relative}"), maximum.min(self.ceiling), Some(self.device), ranges, self.cancelled, visitor)
            .map(|facts| facts.is_some()).map_err(|error| match error.kind {
                ErrorKind::Conflict => GraphReservationError::Changed,
                ErrorKind::Boundary | ErrorKind::TooLarge => GraphReservationError::Invalid,
                _ => observation_error(error).into(),
            })
    }

    /// 🔎️ Streams only a typed content-addressed inventory leaf through the same held filesystem descriptor.
    pub fn visit_input_inventory(&self, inventory:GraphInputInventory, digest:&str, maximum:u64, visitor:&mut dyn FnMut(&[u8])) -> Result<bool,GraphReservationError> {
        if digest.len()!=64||!digest.bytes().all(|byte|matches!(byte,b'0'..=b'9'|b'a'..=b'f')) {
            return Err(GraphReservationError::Invalid);
        }
        self.visit_regular(&format!("{}/{digest}.json",inventory.directory()),maximum,visitor)
    }

    fn visit_regular(&self,path:&str,maximum:u64,visitor:&mut dyn FnMut(&[u8])) -> Result<bool,GraphReservationError> {
        use semio_framework_filesystem_workspace::ErrorKind;
        self.directory.observe_owned_file_bytes(path, maximum.min(self.ceiling), Some(self.device), self.cancelled, visitor)
            .map(|facts| facts.is_some()).map_err(|error| match error.kind {
                ErrorKind::Conflict => GraphReservationError::Changed,
                ErrorKind::Boundary | ErrorKind::TooLarge => GraphReservationError::Invalid,
                _ => observation_error(error).into(),
            })
    }
}

impl GraphStoreRead<'_> {
    /// 🗂️ Runs one observation over the current-format store and rechecks its funding and filesystem when it returns.
    pub fn with_generations<R>(&self, cancelled: &dyn Fn()->bool, observe: impl FnOnce(&GraphGenerationFiles<'_>)->Result<R,GraphReservationError>) -> Result<R,GraphReservationError> {
        use semio_framework_filesystem_workspace::Workspace;
        if self.read_graph_marker(cancelled)? != GraphMarker::Current { return Err(GraphReservationError::Unsupported); }
        let AttachmentBacking { root, identity, .. } = self.attachment.backing();
        let directory = Workspace::new(root).map_err(observation_error)?;
        if directory.root_identity().map_err(observation_error)? != identity.physical_root() { return Err(GraphReservationError::Changed); }
        let files = GraphGenerationFiles { directory, device:identity.physical_root().0, ceiling:self.reservation.bytes(), cancelled };
        let value = observe(&files)?;
        self.recheck(cancelled)?;
        Ok(value)
    }
}

impl GraphStoreRead<'_> {
    /// 📌️ Holds the exact published snapshot and its content lease while projecting addressed records.
    pub fn with_snapshot<T>(&self, path: &std::path::Path, digest: &str, maximum: u64, cancelled: &dyn Fn() -> bool,
        progress: &dyn Fn(&str), observe: impl FnOnce(&dyn Fn(&str, u64) -> Result<Vec<u8>, GraphReservationError>) -> T,
    ) -> Result<T, GraphReservationError> {
        use GraphReservationError::{Changed, Invalid, Unavailable};
        if digest.len() != 64 || !digest.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f')) { return Err(Invalid); }
        let manifest = format!("snapshots/{digest}.json");
        if self.attachment.root().join(&manifest).as_os_str() != path.as_os_str() { return Err(Invalid); }
        let resource = format!("build-graph:{}", path.to_str().ok_or(Invalid)?);
        crate::request::with_content_read(self.image.directory, &resource, cancelled, progress, || {
            self.with_generations(cancelled, |files| {
                let parent = || files.directory.entry_facts("snapshots", cancelled).map_err(observation_error)?
                    .filter(|entry| entry.directory && entry.physical_identity().0 == files.device)
                    .map(|entry| entry.physical_identity()).ok_or(Unavailable(semio_framework_repo_cache_store::UnavailableCheck::SnapshotsDirectory));
                let before = parent()?;
                let result = files.directory.with_indexed_entry(&manifest, maximum.min(files.ceiling), cancelled, |facts| {
                    if facts.physical_identity().0 != files.device { return Err(Invalid); }
                    Ok(observe(&|name, limit| {
                        if name != manifest {
                            let hash = name.strip_prefix("snapshots/").and_then(|leaf| leaf.strip_suffix(".gz")).ok_or(Invalid)?;
                            if hash.len() != 64 || !hash.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f')) { return Err(Invalid); }
                        }
                        let mut bytes = Vec::new();
                        if !files.visit_regular(name, limit, &mut |chunk| bytes.extend_from_slice(chunk))? { return Err(Unavailable(semio_framework_repo_cache_store::UnavailableCheck::SnapshotFile)); }
                        Ok(bytes)
                    }))
                }).map_err(observation_error)??;
                if parent()? != before { return Err(Changed); }
                Ok(result)
            })
        })
    }
}
