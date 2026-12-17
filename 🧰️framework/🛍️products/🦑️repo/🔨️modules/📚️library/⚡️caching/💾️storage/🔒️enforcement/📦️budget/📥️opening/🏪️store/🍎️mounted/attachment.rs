//! 🗻️ Opens an attached graph image bound by its original receipt and settled kernel roster.

use super::{canonical_absolute, receipt::{PhysicalBinding,MAX_RECEIPT_BYTES}, witness::{nested_mounts,Witness}, MountedGraphRoster};
use crate::{observation_error, StoreIdentity, StoreIdentityError};
use semio_framework_filesystem_workspace::{EntryFacts, IndexedRead, Workspace};
use std::fs::{self, OpenOptions};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{MetadataExt,OpenOptionsExt};
use std::path::{Path,PathBuf};
use std::time::Instant;

#[derive(Clone, Debug, Eq, PartialEq)]
struct Observation {
    identity: StoreIdentity,
    directory: (u64,u64),
    parents: Vec<(u64,u64)>,
    receipt: EntryFacts,
    filesystem_bytes: u64,
    ceiling: u64,
    device: String,
}

fn original_directory(path: &Path) -> Result<(u64,u64),StoreIdentityError> {
    let facts = path.symlink_metadata().map_err(|_|StoreIdentityError::Unavailable)?;
    if !facts.is_dir() { return Err(StoreIdentityError::Unavailable); }
    Ok((facts.dev(),facts.ino()))
}

fn settled(directory: &Path) -> Result<(),StoreIdentityError> {
    let publication = crate::reservation::storage_definitions()["ImageProtocol"]["const"]["publicationDirectory"].as_str().unwrap();
    let mut entries = vec![directory.join(publication)];
    for suffix in [".retire.json",".retire.json.pending",".retired"] {
        let mut path = directory.as_os_str().to_os_string();
        path.push(suffix);
        entries.push(path.into());
    }
    for path in entries {
        match fs::symlink_metadata(path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
            _ => return Err(StoreIdentityError::Unavailable),
        }
    }
    Ok(())
}

fn geometry(root: &Path, identity: (u64,u64)) -> Result<(String,u64),StoreIdentityError> {
    use StoreIdentityError::Unavailable;
    let file = OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_DIRECTORY).open(root).map_err(|_|Unavailable)?;
    let held = file.metadata().map_err(|_|Unavailable)?;
    if (held.dev(),held.ino()) != identity { return Err(StoreIdentityError::Changed); }
    let mut result = std::mem::MaybeUninit::uninit();
    if unsafe { libc::fstatfs(file.as_raw_fd(),result.as_mut_ptr()) } != 0 { return Err(Unavailable); }
    let stats = unsafe { result.assume_init() };
    fn field(bytes: &[libc::c_char]) -> Result<String,StoreIdentityError> {
        let end = bytes.iter().position(|byte|*byte==0).ok_or(StoreIdentityError::Unavailable)?;
        String::from_utf8(bytes[..end].iter().map(|value| *value as u8).collect()).map_err(|_|StoreIdentityError::Unavailable)
    }
    if root.to_str() != Some(field(&stats.f_mntonname)?.as_str()) { return Err(Unavailable); }
    let bytes = stats.f_blocks.checked_mul(u64::from(stats.f_bsize)).ok_or(Unavailable)?;
    Ok((field(&stats.f_mntfromname)?,bytes))
}

/// 💽️ The graph image admitted by its published receipt, live physical bounds and original kernel association.
#[derive(Debug)]
pub struct MountedGraphAttachment {
    directory: PathBuf,
    root: PathBuf,
    backing: PathBuf,
    filesystem_bytes: u64,
    maximum_physical_bytes: u64,
    observed: Observation,
    journal: String,
}

fn capture(directory: &Path, root: &Path, backing: &Path, filesystem_bytes: u64, maximum_physical_bytes: u64,
    cancelled: &dyn Fn()->bool) -> Result<Observation,StoreIdentityError> {
    use StoreIdentityError::{Cancelled,Changed,Unavailable};
    if cancelled() { return Err(Cancelled); }
    settled(directory)?;
    let mut parents = Vec::new();
    for path in directory.ancestors().skip(1) {
        if cancelled() { return Err(Cancelled); }
        if parents.len() >= 64 { return Err(Unavailable); }
        parents.push(original_directory(path)?);
    }
    let folder = original_directory(directory)?;
    let workspace = Workspace::new(directory).map_err(observation_error)?;
    if workspace.root_identity().map_err(observation_error)? != folder { return Err(Changed); }
    let identity = StoreIdentity::observe(root,backing,cancelled)?;
    let file = workspace.entry_facts("fixed.dmg",cancelled).map_err(observation_error)?.ok_or(Unavailable)?;
    if file.directory || file.link_count()!=1 || file.physical_identity()!=identity.backing || file.byte_length()!=identity.backing_bytes { return Err(Changed); }
    let (device,bytes) = geometry(root,identity.root)?;
    let receipt = workspace.entry_facts("image.json",cancelled).map_err(observation_error)?.ok_or(Unavailable)?;
    if receipt.directory || receipt.link_count()!=1 || receipt.byte_length()>MAX_RECEIPT_BYTES as u64 { return Err(Unavailable); }
    let mut record = Vec::with_capacity(receipt.byte_length() as usize);
    let status = workspace.observe_entry_bytes("image.json",MAX_RECEIPT_BYTES as u64,&receipt,cancelled,&mut |part|record.extend_from_slice(part)).map_err(observation_error)?;
    if status != IndexedRead::Observed { return Err(Changed); }
    let facts = PhysicalBinding {
        folder:Some(folder.0), backing:Some((identity.backing.0,identity.backing.1,identity.backing_bytes)),
        mounted:Some((identity.root.0,bytes)), ancestors:parents.iter().map(|&(_,ino)|ino).collect(),
        receipt_bytes:receipt.byte_length(), receipt_stable:true,
    };
    let ceiling = facts.validate(std::str::from_utf8(&record).map_err(|_|Unavailable)?,filesystem_bytes,maximum_physical_bytes,cancelled)?;
    Ok(Observation {identity,directory:folder,parents,receipt,filesystem_bytes:bytes,ceiling,device})
}

impl MountedGraphAttachment {
    /// 📥️ Verifies an existing mounted image under the caller’s queued image and mapping grants.
    pub fn observe(directory: &Path, filesystem_bytes: u64, maximum_physical_bytes: u64, deadline: Instant, cancelled: &dyn Fn()->bool) -> Result<Self,StoreIdentityError> {
        if !directory.to_str().is_some_and(canonical_absolute) { return Err(StoreIdentityError::Unavailable); }
        let root = directory.join("m");
        let backing = directory.join("fixed.dmg");
        let observed = capture(directory,&root,&backing,filesystem_bytes,maximum_physical_bytes,cancelled)?;
        let journal = observed.identity.mounted_journal_resource()?;
        let attachment = Self {directory:directory.into(),root,backing,filesystem_bytes,maximum_physical_bytes,observed,journal};
        attachment.recheck(deadline,cancelled)?;
        Ok(attachment)
    }

    /// 🔁️ Rechecks physical observations on both sides of the settled leaf-image kernel inventory.
    pub fn recheck(&self, deadline: Instant, cancelled: &dyn Fn()->bool) -> Result<(),StoreIdentityError> {
        let verify = || {
            if capture(&self.directory,&self.root,&self.backing,self.filesystem_bytes,self.maximum_physical_bytes,cancelled)? == self.observed { Ok(()) } else { Err(StoreIdentityError::Changed) }
        };
        verify()?;
        self.prove(deadline,cancelled)?;
        verify()
    }

    fn prove(&self, deadline: Instant, cancelled: &dyn Fn()->bool) -> Result<(),StoreIdentityError> {
        let witness = Witness::of(&self.root,&self.backing,&format!("{:?}",self.observed));
        if witness.as_ref().is_some_and(Witness::holds) && nested_mounts(&self.root)==Some(false) { return Ok(()); }
        let roster = MountedGraphRoster::observe(self.root.to_str().unwrap(),self.backing.to_str().unwrap(),&self.observed.device,deadline,cancelled)?;
        if roster.descendants()!=0 { return Err(StoreIdentityError::Unavailable); }
        if let Some(witness) = witness { witness.record(); }
        Ok(())
    }

    /// 🔠️ Requires the original mounted APFS root to be case-sensitive under this same image authority.
    pub fn require_case_sensitive(&self, deadline: Instant, cancelled: &dyn Fn()->bool) -> Result<(),StoreIdentityError> {
        use StoreIdentityError::{Cancelled,Changed,Unavailable};
        self.recheck(deadline,cancelled)?;
        let supported=crate::directory::darwin_case::observe(&self.root,self.observed.identity.physical_root(),Some(&self.root)).map_err(|error|match error { crate::DirectoryAttachmentError::Cancelled=>Cancelled, crate::DirectoryAttachmentError::Changed=>Changed, _=>Unavailable })?;
        if !supported { return Err(Unavailable); }
        self.recheck(deadline,cancelled)
    }

    /// 🪪️ Returns the checked backing and root identities.
    pub fn identity(&self) -> StoreIdentity { self.observed.identity }
    /// 📁️ Returns the active filesystem root.
    pub fn root(&self) -> &Path { &self.root }
    /// 📎️ Returns the original image backing.
    pub fn backing(&self) -> &Path { &self.backing }
    /// 🎟️ Returns the journal resource bound by the observed backing.
    pub fn journal_resource(&self) -> &str { &self.journal }
    /// 📏️ Returns the accepted physical limit in the original receipt.
    pub fn maximum_physical_bytes(&self) -> u64 { self.observed.ceiling }
}
