//! 🪞️ Copies one stable regular file between physical workspace roots.
use super::{bounded, error, io, native, validate_relative, EntryFacts, Error, ErrorKind, Workspace, SERIAL};
use semio_framework_hash::{hex_lower,Sha256};
use std::fs::File;
use std::io::{self as stream, Read, Seek, SeekFrom, Write};
use std::sync::atomic::Ordering;

fn interrupted(cancel: &dyn Fn() -> bool) -> stream::Result<()> {
    if cancel() { Err(stream::ErrorKind::Interrupted.into()) } else { Ok(()) }
}

fn transfer(mut source: &File, mut stage: &File, mut remaining:u64, cancel: &dyn Fn() -> bool) -> stream::Result<()> {
    let mut buffer = [0; 65536];
    while remaining>0 {
        interrupted(cancel)?;
        let length=remaining.min(buffer.len() as u64) as usize;
        source.read_exact(&mut buffer[..length])?;
        stage.write_all(&buffer[..length])?;
        remaining-=length as u64;
    }
    Ok(())
}

fn staged_digest(mut file:&File, mut remaining:u64, cancel:&dyn Fn()->bool) -> stream::Result<String> {
    let mut hash=Sha256::new();
    let mut buffer=[0;65536];
    while remaining>0 {
        interrupted(cancel)?;
        let length=remaining.min(buffer.len() as u64) as usize;
        file.read_exact(&mut buffer[..length])?;
        hash.update(&buffer[..length]);
        remaining-=length as u64;
    }
    Ok(hex_lower(&hash.finalize()))
}

#[cfg(target_os = "macos")]
fn clone_file(source: &File, parent: &Workspace, name: &str) -> stream::Result<bool> {
    use std::{ffi::{c_char,CString}, os::fd::AsRawFd};
    unsafe extern "C" { fn fclonefileat(source: i32, parent: i32, name: *const c_char, flags: u32) -> i32; }
    let leaf = CString::new(name)?;
    if unsafe { fclonefileat(source.as_raw_fd(),parent.anchor.as_raw_fd(),leaf.as_ptr(),0) } == 0 { return Ok(true); }
    let problem = stream::Error::last_os_error();
    match problem.raw_os_error() { Some(18 | 45 | 102) => Ok(false), _ => Err(problem) }
}

struct Pending<'a> {
    parent: &'a Workspace,
    name: String,
    file: File,
    published: bool,
}

impl Pending<'_> {
    #[cfg(unix)]
    fn owns_name(&self) -> bool {
        let Ok(opened) = EntryFacts::from_handle(&self.file,&self.name) else { return false; };
        self.parent.entry_facts(&self.name,&|| false).ok().flatten().is_some_and(|named| {
            named.physical_identity() == opened.physical_identity()
        })
    }

    fn publish(&mut self, name: &str) -> stream::Result<()> {
        #[cfg(unix)]
        {
            if !self.owns_name() { return Err(stream::ErrorKind::AlreadyExists.into()); }
            native::replace_owned(&self.parent.anchor,&self.name,name)?;
        }
        #[cfg(windows)]
        native::rename_owned_stage(&self.parent.anchor,&self.file,name,true)?;
        self.published = true;
        Ok(())
    }
}

impl Drop for Pending<'_> {
    fn drop(&mut self) {
        if self.published { return; }
        #[cfg(unix)]
        if self.owns_name() { let _ = native::remove_in(&self.parent.root,&self.parent.anchor,&self.name); }
        #[cfg(windows)]
        let _ = native::remove_owned_stage(&self.file);
    }
}

impl Workspace {
    fn ensure_copy_parent(&self, parent: &str, cancel: &dyn Fn() -> bool) -> Result<Self,Error> {
        if parent.is_empty() { return Ok(self.clone()); }
        if let Ok(existing) = self.anchored_directory(parent,cancel) { return Ok(existing); }
        let mut current = self.clone();
        for part in parent.split('/') {
            interrupted(cancel).map_err(|e| io(parent,e))?;
            if let Err(e) = native::create_artifact_directory(&current.root,&current.anchor,part) {
                if e.kind()!=stream::ErrorKind::AlreadyExists { return Err(io(parent,e)); }
            }
            current = current.anchored_directory(part,cancel)?;
        }
        Ok(current)
    }

    /// ⚖️ Compares stable regular file bytes through both physical workspace anchors.
    pub fn regular_bytes_equal(&self, other: &Workspace, path: &str, cancel: &dyn Fn() -> bool) -> Result<bool, Error> {
        validate_relative(path)?;
        bounded(&self.root.join(path))?;
        bounded(&other.root.join(path))?;
        interrupted(cancel).map_err(|e| io(path,e))?;
        let open = |workspace: &Workspace| native::open_in(&workspace.root,&workspace.anchor,path).map_err(|e| io(path,e));
        let (left,right) = (open(self)?,open(other)?);
        let before = (EntryFacts::from_handle(&left,path)?,EntryFacts::from_handle(&right,path)?);
        if before.0.directory || before.1.directory {
            return Err(error(ErrorKind::NotFile,path,"Regular overlay files required"));
        }
        let equal = if before.0.byte_length() != before.1.byte_length() { false }
            else if before.0.physical_identity() == before.1.physical_identity() { true }
            else {
                let (mut left,mut right) = (&left,&right);
                let (mut a,mut b) = ([0;65536],[0;65536]);
                let mut left_bytes = before.0.byte_length();
                loop {
                    interrupted(cancel).map_err(|e| io(path,e))?;
                    let length = left_bytes.min(a.len() as u64) as usize;
                    if length==0 { break true; }
                    left.read_exact(&mut a[..length]).map_err(|e| io(path,e))?;
                    right.read_exact(&mut b[..length]).map_err(|e| io(path,e))?;
                    if a[..length]!=b[..length] { break false; }
                    left_bytes-=length as u64;
                }
            };
        if EntryFacts::from_handle(&left,path)?!=before.0 || EntryFacts::from_handle(&right,path)?!=before.1
            || self.entry_facts(path,cancel)?.as_ref()!=Some(&before.0) || other.entry_facts(path,cancel)?.as_ref()!=Some(&before.1) {
            return Err(error(ErrorKind::Conflict,path,"Overlay comparison source changed"));
        }
        Ok(equal)
    }

    /// 📦️ Hashes a private sibling copy and rechecks the physical files and destination parent before publication.
    pub fn copy_regular_to(&self, target: &Workspace, path: &str, cancel: &dyn Fn() -> bool) -> Result<Option<(EntryFacts,String)>, Error> {
        validate_relative(path)?;
        bounded(&self.root.join(path))?;
        bounded(&target.root.join(path))?;
        interrupted(cancel).map_err(|e| io(path,e))?;
        let source = match native::open_in(&self.root,&self.anchor,path) {
            Ok(file) => file,
            Err(e) if e.kind()==stream::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(io(path,e)),
        };
        let before = EntryFacts::from_handle(&source,path)?;
        if before.directory { return Err(error(ErrorKind::NotFile,path,"Regular copy source required")); }
        let (parent,leaf) = path.rsplit_once('/').unwrap_or(("",path));
        let directory = target.ensure_copy_parent(parent,cancel)?;
        let name = format!(".copy-{:x}-{:x}",std::process::id(),SERIAL.fetch_add(1,Ordering::Relaxed));
        bounded(&directory.root.join(&name))?;
        #[cfg(target_os = "macos")]
        let cloned = clone_file(&source,&directory,&name).map_err(|e| io(path,e))?;
        #[cfg(not(target_os = "macos"))]
        let cloned = false;
        #[cfg(unix)]
        let opened = if cloned { native::open_in(&directory.root,&directory.anchor,&name) }
            else { native::create_artifact(&directory.root,&directory.anchor,&name) };
        #[cfg(windows)]
        let opened = native::create_owned_stage(&directory.anchor,&name);
        let file = opened.map_err(|e| io(path,e))?;
        let mut stage = Pending {parent:&directory,name,file,published:false};
        if !cloned {
            transfer(&source,&stage.file,before.byte_length(),cancel).map_err(|failure| {
                if failure.kind()==stream::ErrorKind::UnexpectedEof { error(ErrorKind::Conflict,path,"Copy source changed") } else { io(path,failure) }
            })?;
            (&stage.file).seek(SeekFrom::Start(0)).map_err(|e| io(path,e))?;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            stage.file.set_permissions(std::fs::Permissions::from_mode(before.native_mode()&0o777)).map_err(|e| io(path,e))?;
        }
        let staged=EntryFacts::from_handle(&stage.file,path)?;
        if staged.byte_length()!=before.byte_length() || staged.link_count()!=1 {
            return Err(error(ErrorKind::Conflict,path,"Private snapshot copy changed"));
        }
        let digest=staged_digest(&stage.file,staged.byte_length(),cancel).map_err(|e| io(path,e))?;
        let named = self.entry_facts(path,cancel)?;
        if EntryFacts::from_handle(&source,path)? != before || named.as_ref()!=Some(&before) {
            return Err(error(ErrorKind::Conflict,path,"Copy source changed"));
        }
        let current = if parent.is_empty() { target.clone() } else { target.anchored_directory(parent,cancel)? };
        if current.root_identity()? != directory.root_identity()? { return Err(error(ErrorKind::Conflict,parent,"Copy destination parent changed")); }
        interrupted(cancel).map_err(|e| io(path,e))?;
        if EntryFacts::from_handle(&stage.file,path)?!=staged {
            return Err(error(ErrorKind::Conflict,path,"Private snapshot copy changed"));
        }
        stage.publish(leaf).map_err(|e| io(path,e))?;
        Ok(Some((before,digest)))
    }
}
