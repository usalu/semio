//! 📦️ Host-owned catalog sources awaiting document persistence.

use semio_framework_blob_folder::{BlobError, BlobFolder, NativeBlobBinding, NativeBlobRegistration, OwnedBlobSource};
use semio_framework_replication_mutation::{byte_link, byte_links, ByteTreeLink, StoredReference};
use std::collections::{HashMap, HashSet};

use semio_os_store_sync::{CatalogFileOutcome, CatalogSourceScope};
pub use semio_framework_replication_mutation::StoredReference as CatalogStoredReference;

#[path = "🧩️membership.rs"]
mod membership;
pub use membership::{CatalogClaim, CatalogClaimView, CatalogRosterDemand, CatalogRosterSearch, CatalogRosterStep, CatalogRootProbe, CatalogRootPresent, CatalogSecuredTree, CatalogTreeBounds};

/// 💾️ Whether a folder mutation acquired retryable archive custody.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PersistenceAdmission { NoFolder, MissingBaseline, AlreadyPresent, Refused, Pending, Persisted, Uncertain }
impl PersistenceAdmission {
    pub fn accepted(self) -> bool { matches!(self, Self::Pending | Self::Persisted) }
    pub fn as_str(self) -> &'static str { match self { Self::NoFolder => "noFolder", Self::MissingBaseline => "missingBaseline", Self::AlreadyPresent => "alreadyPresent", Self::Refused => "refused", Self::Pending => "pending", Self::Persisted => "persisted", Self::Uncertain => "uncertain" } }
}

/// 🧾️ Confirms that the actor has retained the source before dispatch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogSourceAdmission {
    pub scope: CatalogSourceScope,
}

struct QuarantinedSource {
    scope: CatalogSourceScope,
    source: OwnedBlobSource,
}

struct Entry {
    scope: CatalogSourceScope,
    source: OwnedBlobSource,
    registration: Option<NativeBlobRegistration>,
    allowed: HashSet<StoredReference>,
    allowed_roster: Vec<StoredReference>,
    references: HashSet<StoredReference>,
    operations: HashMap<String, semio_os_spr::MutationEnvelope>,
    accepted: bool,
    secured: bool,
}

/// 🗃️ Holds admitted sources until the corresponding operations are persisted.
pub struct CatalogSourceCustody {
    document: String,
    generation: u64,
    entries: Vec<Entry>,
    orphaned: Vec<QuarantinedSource>,
}

impl CatalogSourceCustody {
    /// 🏷️ Creates custody for one exact document actor generation.
    pub fn new(document: String, generation: u64) -> Self {
        Self { document, generation, entries: Vec::new(), orphaned: Vec::new() }
    }

    /// 📥️ Retains a private source before dispatch, or returns it on refusal.
    pub fn admit(&mut self, scope: CatalogSourceScope, source: OwnedBlobSource, allowed: Vec<StoredReference>) -> Result<CatalogSourceAdmission, OwnedBlobSource> {
        if scope.document != self.document || scope.generation != self.generation || scope.pick.is_empty() || allowed.is_empty() || allowed.iter().any(|reference| !matches!(reference, StoredReference::Bytes(_))) || self.entries.iter().any(|entry| entry.scope == scope || entry.registration.is_some() && entry.source.same_source(&source)) {
            return Err(source);
        }
        self.entries.push(Entry { scope: scope.clone(), source, registration: None, allowed: allowed.iter().copied().collect(), allowed_roster: allowed, references: HashSet::new(), operations: HashMap::new(), accepted: false, secured: false });
        Ok(CatalogSourceAdmission { scope })
    }

    /// 🧷️ Adopts an already-issued guard for its exact admitted source and binding.
    /// The caller must separately authenticate that binding against the live document actor.
    pub fn attach_existing_registration(&mut self, scope: &CatalogSourceScope, binding: &NativeBlobBinding, registration: &mut Option<NativeBlobRegistration>) -> bool {
        let Some(index) = self.entries.iter().position(|entry| &entry.scope == scope) else { return false };
        let entry = &self.entries[index];
        let Some(guard) = registration.as_ref() else { return false };
        if entry.registration.is_some() || scope.plugin != binding.plugin_id || scope.instance != binding.instance_id || !guard.matches(binding, &entry.source)
            || self.entries.iter().enumerate().any(|(other, candidate)| other != index && candidate.source.same_source(&entry.source))
            || self.orphaned.iter().any(|orphan| orphan.source.same_source(&entry.source)) { return false; }
        self.entries[index].registration = registration.take();
        true
    }

    /// 🌳️ Adopts the existing guard only after this scope has actual bound mutation roots.
    pub fn attach_rooted_registration(&mut self, scope: &CatalogSourceScope, binding: &NativeBlobBinding, registration: &mut Option<NativeBlobRegistration>) -> bool {
        if !self.entries.iter().any(|entry| &entry.scope == scope && !entry.operations.is_empty() && !entry.references.is_empty()) { return false; }
        self.attach_existing_registration(scope, binding, registration)
    }

    /// 📤️ Returns the same guard to an empty host recipient without revoking its source.
    pub fn return_existing_registration(&mut self, scope: &CatalogSourceScope, binding: &NativeBlobBinding, output: &mut Option<NativeBlobRegistration>) -> bool {
        if output.is_some() { return false; }
        let Some(entry) = self.entries.iter_mut().find(|entry| &entry.scope == scope) else { return false };
        if !entry.registration.as_ref().is_some_and(|guard| guard.matches(binding, &entry.source)) { return false; }
        *output = entry.registration.take();
        true
    }

    /// 🔁️ Detects actor-known mutations before any scope is admitted or bound.
    pub fn has_known_operations(envelopes: &[semio_os_spr::MutationEnvelope], known: &HashSet<String>) -> bool {
        envelopes.iter().any(|envelope| known.contains(&envelope.mutation_id.0))
    }

    /// 🧬️ Associates actual actor-decoded mutation envelopes with the admitted catalog roots.
    pub fn bind_envelopes(&mut self, scope: &CatalogSourceScope, envelopes: &[semio_os_spr::MutationEnvelope]) -> Option<bool> {
        let target = self.entries.iter().position(|entry| &entry.scope == scope)?;
        let mut batch = HashMap::new();
        for envelope in envelopes {
            let id = &envelope.mutation_id.0;
            if batch.insert(id, envelope).is_some_and(|existing| existing != envelope) || self.entries.iter().any(|entry| entry.operations.get(id).is_some_and(|existing| existing != envelope)) { return None; }
        }
        let entry = &self.entries[target];
        let mut matched = HashMap::new();
        let mut roots = HashSet::new();
        for envelope in envelopes {
            if envelope.document_id.0 != self.document { return None; }
            let operation = envelope.mutation_id.0.clone();
            let references: HashSet<_> = envelope.stored_references()?.into_iter().collect();
            let catalog: Vec<_> = references.intersection(&entry.allowed).copied().collect();
            if catalog.is_empty() { continue; }
            matched.insert(operation, envelope.clone());
            roots.extend(catalog);
        }
        if self.entries.iter().enumerate().any(|(index, other)| index != target && matched.keys().any(|id| other.operations.contains_key(id))) { return None; }
        if entry.accepted {
            return if !matched.is_empty() && envelopes.iter().all(|envelope| entry.operations.get(&envelope.mutation_id.0) == Some(envelope)) && roots.is_subset(&entry.references) { Some(true) } else { None };
        }
        if matched.is_empty() { return Some(false); }
        let entry = &mut self.entries[target];
        let has_new_roots = !roots.is_subset(&entry.references);
        entry.operations.extend(matched);
        entry.references.extend(roots);
        if has_new_roots { entry.secured = false; }
        Some(true)
    }

    /// ✅️ Records the exact successful File receipt after mutation binding.
    pub fn accept(&mut self, scope: &CatalogSourceScope) -> bool {
        let Some(entry) = self.entries.iter_mut().find(|entry| &entry.scope == scope) else { return false };
        if entry.operations.is_empty() { return false; }
        entry.accepted = true;
        true
    }

    /// 🔐️ Copies every bound byte tree, retaining the source on failure.
    pub fn secure(&mut self, scope: &CatalogSourceScope, destination: &BlobFolder, other_sources: &[&BlobFolder], cancelled: &dyn Fn() -> bool, progress: &mut dyn FnMut(semio_framework_blob_folder::BlobProgress)) -> Result<bool, BlobError> {
        let Some(entry) = self.entries.iter_mut().find(|entry| &entry.scope == scope) else { return Ok(false) };
        if entry.references.is_empty() { return Ok(false); }
        let mut roots = Vec::new();
        for reference in &entry.references {
            if let StoredReference::Bytes(file) = reference {
                let link = byte_link(file).map_err(|_| BlobError::Malformed(file.root))?;
                roots.push((link.hash, link.kind));
            }
        }
        let children = |hash, kind, bytes: &[u8]| byte_links(&ByteTreeLink { hash, kind }, bytes).ok().map(|links| links.into_iter().map(|link| (link.hash, link.kind)).collect());
        OwnedBlobSource::secure_into(destination, &[&entry.source], other_sources, &roots, &children, cancelled, progress, &mut HashSet::new())?;
        entry.secured = true;
        Ok(true)
    }

    /// 💾️ Releases only after exact accepted operations appear in an acknowledged archive.
    pub fn confirm_persisted(&mut self, scope: &CatalogSourceScope, envelopes: &[semio_os_spr::MutationEnvelope]) -> bool {
        let Some(index) = self.entries.iter().position(|entry| &entry.scope == scope) else { return false };
        if !Self::persisted(&self.entries[index], envelopes) || self.registration_has_orphan(index) { return false; }
        self.entries.remove(index);
        true
    }

    fn registration_has_orphan(&self, index: usize) -> bool {
        let entry = &self.entries[index];
        entry.registration.is_some() && self.orphaned.iter().any(|orphan| orphan.source.same_source(&entry.source))
    }

    fn persisted(entry: &Entry, envelopes: &[semio_os_spr::MutationEnvelope]) -> bool {
        entry.accepted && entry.secured && entry.operations.values().all(|expected|
            !expected.transaction.as_ref().is_some_and(|transaction| semio_os_spr::atomic_group::is_atomic_backbone_tool(&transaction.tool)) &&
            envelopes.iter().any(|envelope| envelope == expected))
    }

    /// 🛟️ Retains a refused source when the mutation outcome is uncertain.
    pub fn quarantine(&mut self, scope: CatalogSourceScope, source: OwnedBlobSource) { self.orphaned.push(QuarantinedSource { scope, source }); }

    /// 📤️ Returns an exact quarantined owner to an empty recipient while preserving admitted aliases.
    pub fn return_quarantined(&mut self, scope: &CatalogSourceScope, source: &OwnedBlobSource, output: &mut Option<OwnedBlobSource>) -> bool {
        if output.is_some() || self.entries.iter().any(|entry| entry.source.same_source(source)) { return false; }
        let Some(index) = self.orphaned.iter().position(|orphan| &orphan.scope == scope && orphan.source.same_source(source)) else { return false };
        *output = Some(self.orphaned.remove(index).source);
        true
    }

    /// 📦️ Reports whether shutdown still owns any admitted or quarantined private source.
    pub fn has_retained_sources(&self) -> bool { !self.entries.is_empty() || !self.orphaned.is_empty() }

    /// 📚️ Borrows the private sources while a document secures its references.
    pub fn sources(&self) -> Vec<&OwnedBlobSource> { self.entries.iter().map(|entry| &entry.source).collect() }

    /// 📥️ Reads from retained private sources while the document remains open.
    pub fn read(&self, address: &[u8; 32]) -> Option<Vec<u8>> {
        self.entries.iter().find_map(|entry| match entry.source.read(address) { Ok(semio_framework_blob_folder::BlobRead::Present(bytes)) => Some(bytes), _ => None })
    }

    /// 🗂️ Returns every bound catalog reference that still needs securing.
    pub fn pending_references(&self) -> Vec<StoredReference> { self.entries.iter().filter(|entry| !entry.secured).flat_map(|entry| entry.references.iter().copied()).collect() }

    /// 🔒️ Records successful securing of the actor’s complete pending reference set.
    pub fn mark_secured(&mut self) { for entry in &mut self.entries { if !entry.references.is_empty() { entry.secured = true; } } }

    /// 📨️ Records a terminal receipt; uncertainty retains the source.
    pub fn settle(&mut self, scope: &CatalogSourceScope, outcome: CatalogFileOutcome) -> bool {
        match outcome {
            CatalogFileOutcome::Success | CatalogFileOutcome::Failed => self.accept(scope),
            CatalogFileOutcome::Uncertain => false,
            CatalogFileOutcome::Drained => self.accept(scope) || self.cancel_unbound(scope),
        }
    }

    /// 💾️ Releases settled sources whose bound operations are all in the acknowledged archive.
    pub fn release_persisted(&mut self, envelopes: &[semio_os_spr::MutationEnvelope]) {
        let orphaned = &self.orphaned;
        self.entries.retain(|entry| !Self::persisted(entry, envelopes) || entry.registration.is_some() && orphaned.iter().any(|orphan| orphan.source.same_source(&entry.source)));
    }

    /// 🗑️ Cancels only a source for which no mutation has been observed.
    pub fn cancel_unbound(&mut self, scope: &CatalogSourceScope) -> bool {
        let Some(index) = self.entries.iter().position(|entry| &entry.scope == scope && entry.operations.is_empty()) else { return false };
        if self.registration_has_orphan(index) { return false; }
        self.entries.remove(index);
        true
    }
}

#[cfg(test)]
#[path = "🧪️.rs"]
mod tests;

pub fn secure_folder_references(
    folder: &BlobFolder, sources: &[&BlobFolder], references: &[StoredReference],
    images: &mut HashSet<([u8; 32], semio_framework_pixels_tiles::TileBlobKind)>,
    files: &mut HashSet<([u8; 32], semio_framework_replication_mutation::ByteTreeKind)>,
) -> Result<(), BlobError> {
    secure_folder_references_with_sources(folder, &[], sources, references, images, files)
}

pub fn secure_folder_references_with_sources(
    folder: &semio_framework_blob_folder::BlobFolder, private: &[&OwnedBlobSource], sources: &[&semio_framework_blob_folder::BlobFolder],
    references: &[semio_framework_replication_mutation::StoredReference],
    images: &mut HashSet<(semio_framework_blob_folder::BlobAddress, semio_framework_pixels_tiles::TileBlobKind)>,
    files: &mut HashSet<(semio_framework_blob_folder::BlobAddress, semio_framework_replication_mutation::ByteTreeKind)>,
) -> Result<(), semio_framework_blob_folder::BlobError> {
    use semio_framework_pixels_tiles::{blob_links, image_link, TileLink, TiledImageRef};
    let mut image_roots = Vec::new();
    let mut file_roots = Vec::new();
    for reference in references {
        match reference {
            StoredReference::Image(image) => { let link = image_link(&TiledImageRef { width: image.width, height: image.height, root: image.root }); image_roots.push((link.hash, link.kind)); }
            StoredReference::Bytes(file) => { let link = byte_link(file).map_err(|_| semio_framework_blob_folder::BlobError::Malformed(file.root))?; file_roots.push((link.hash, link.kind)); }
        }
    }
    let image_children = |hash, kind, bytes: &[u8]| blob_links(&TileLink { hash, kind }, bytes).ok().map(|links| links.into_iter().map(|link| (link.hash, link.kind)).collect());
    let file_children = |hash, kind, bytes: &[u8]| byte_links(&ByteTreeLink { hash, kind }, bytes).ok().map(|links| links.into_iter().map(|link| (link.hash, link.kind)).collect());
    OwnedBlobSource::secure_into(folder, private, sources, &image_roots, &image_children, &|| false, &mut |_| {}, images)?;
    OwnedBlobSource::secure_into(folder, private, sources, &file_roots, &file_children, &|| false, &mut |_| {}, files)
}


/// 📍️ The on-disk path a folder binding writes to: the `<document_id>.<extension>` text blob
/// itself, or the folder's append-only event log, the single canonical `<folder>/.semio/events.semio`.
pub async fn folder_watch_path_for(path: &std::path::Path) -> std::path::PathBuf {
    if path.extension().is_some() {
        path.to_path_buf()
    } else {
        crate::FolderEventLogStorage::new(path.to_path_buf()).event_path()
    }
}

