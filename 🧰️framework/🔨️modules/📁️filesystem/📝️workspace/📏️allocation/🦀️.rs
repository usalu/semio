//! 📏️ Counts physical blocks through held directory descriptors.

use super::{bounded,error,io,native,Error,ErrorKind,Workspace};
use std::collections::HashSet;
use std::fs::File;
#[cfg(any(target_os = "linux", windows))]
use std::fs::ReadDir;
#[cfg(target_os = "linux")]
use std::os::fd::AsRawFd;
#[cfg(unix)]
use std::fs::Metadata;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::{Path,PathBuf};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;
#[cfg(any(windows, test))]
mod windows_records;
#[cfg(windows)]
use windows::Probe;

/// 🎚️ Bounds one physical allocation census by its source contract.
pub struct AllocationBounds {
    pub maximum_entries:u64,
    pub maximum_depth:usize,
    pub maximum_bytes:u64,
    pub maximum_links:usize,
}

/// 🧮️ The allocated bytes of the tree and the number of entries observed.
#[derive(Default,Debug,Eq,PartialEq)]
pub struct Allocation { pub bytes:u64,pub entries:u64 }

struct Directory {
    relative:PathBuf,
    file:File,
    entries:Cursor,
    observed:Revision,
}

#[cfg(unix)]
type Revision=(u64,u64,i64,i64,i64,i64);
#[cfg(windows)]
type Revision=super::Stamp;

struct Facts {
    identity: Revision,
    key: (u64,u64),
    bytes: u64,
    links: u64,
    regular: bool,
    directory: bool,
}

#[cfg(unix)]
fn unix_facts(metadata:&Metadata)->std::io::Result<Facts> {
    let bytes=metadata.blocks().checked_mul(512).ok_or(std::io::ErrorKind::InvalidData)?;
    Ok(Facts { identity:identity(metadata), key:(metadata.dev(),metadata.ino()), bytes, links:metadata.nlink(),
        regular:metadata.is_file(), directory:metadata.is_dir() })
}

#[cfg(unix)]
fn identity(metadata:&Metadata)->Revision {
    (metadata.dev(),metadata.ino(),metadata.mtime(),metadata.mtime_nsec(),metadata.ctime(),metadata.ctime_nsec())
}

#[cfg(unix)]
#[derive(Default)]
struct Probe;

#[cfg(unix)]
impl Probe {
    fn facts(&mut self,file:&File)->std::io::Result<Facts>{unix_facts(&file.metadata()?)}
}

#[cfg(unix)]
fn directory_revision(file:&File)->std::io::Result<Revision>{
    let metadata=file.metadata()?;
    if !metadata.is_dir(){return Err(std::io::ErrorKind::NotADirectory.into());}
    Ok(identity(&metadata))
}

#[cfg(windows)]
fn directory_revision(file:&File)->std::io::Result<Revision>{
    let stamp=native::stamp(file)?;
    if stamp.mode&0o170000!=0o040000{return Err(std::io::ErrorKind::NotADirectory.into());}
    Ok(stamp)
}

#[cfg(target_os = "linux")]
type Cursor=ReadDir;
#[cfg(target_os = "macos")]
type Cursor=native::Directory;
#[cfg(windows)]
type Cursor=ReadDir;

#[cfg(target_os = "linux")]
fn entries(file:&File)->std::io::Result<Cursor>{
    std::fs::read_dir(format!("/proc/self/fd/{}",file.as_raw_fd()))
}

#[cfg(target_os = "macos")]
fn entries(file:&File)->std::io::Result<Cursor>{native::Directory::open(file)}

#[cfg(windows)]
fn entries(file:&File)->std::io::Result<Cursor>{
    let path=native::actual(file)?;
    if native::stamp(file)?.identity!=native::stamp(&native::directory(&path)?)?.identity {
        return Err(std::io::Error::other("Allocation directory was replaced"));
    }
    std::fs::read_dir(path)
}

struct Entry {
    name:String,
    relative:PathBuf,
    facts:Facts,
    opened:Option<File>,
}

impl Directory {
    fn open(relative:PathBuf,file:File,observed:Revision)->std::io::Result<Self>{
        let entries=entries(&file)?;
        Ok(Self{relative,file,entries,observed})
    }

    #[cfg(target_os = "linux")]
    fn next_entry(&mut self,root:&str,_probe:&mut Probe)->Result<Option<Entry>,Error>{
        let Some(entry)=self.entries.next().transpose().map_err(|failure|io(root,failure))? else{return Ok(None);};
        let name=entry.file_name().into_string().map_err(|_|error(ErrorKind::Boundary,root,"Unicode allocation entry required"))?;
        let relative=self.relative.join(&name);
        bounded(&Path::new(root).join(&relative))?;
        let facts=std::fs::symlink_metadata(entry.path()).and_then(|row|unix_facts(&row)).map_err(|failure|io(root,failure))?;
        Ok(Some(Entry{name,relative,facts,opened:None}))
    }

    #[cfg(target_os = "macos")]
    fn next_entry(&mut self,root:&str,_probe:&mut Probe)->Result<Option<Entry>,Error>{
        let Some(name)=self.entries.next_name().map_err(|failure|io(root,failure))? else{return Ok(None);};
        let relative=self.relative.join(&name);
        bounded(&Path::new(root).join(&relative))?;
        let facts=macos::facts(&self.file,&name).map_err(|failure|io(root,failure))?;
        Ok(Some(Entry{name,relative,facts,opened:None}))
    }

    #[cfg(windows)]
    fn next_entry(&mut self,root:&str,probe:&mut Probe)->Result<Option<Entry>,Error>{
        let Some(entry)=self.entries.next().transpose().map_err(|failure|io(root,failure))? else{return Ok(None);};
        let name=entry.file_name().into_string().map_err(|_|error(ErrorKind::Boundary,root,"Unicode allocation entry required"))?;
        super::validate_relative(&name)?;
        let relative=self.relative.join(&name);
        bounded(&Path::new(root).join(&relative))?;
        let opened=native::open_in(Path::new(root),&self.file,&name).map_err(|failure|io(root,failure))?;
        let facts=probe.facts(&opened).map_err(|failure|io(root,failure))?;
        Ok(Some(Entry{name,relative,opened:facts.directory.then_some(opened),facts}))
    }
}

impl Workspace {
    /// 📂️ Checks whether the kernel exposes this held directory to the census.
    pub fn allocation_available(&self)->bool {
        #[cfg(windows)]
        if !native::ntfs(&self.anchor).unwrap_or(false) { return false; }
        entries(&self.anchor).is_ok()
    }

    /// 📊️ Counts blocks without following links or crossing the original volume.
    pub fn observe_allocation(&self,bounds:AllocationBounds,cancelled:&dyn Fn()->bool,progress:&mut dyn FnMut(u64))->Result<Allocation,Error> {
        let root=self.root.to_str().ok_or_else(||error(ErrorKind::Boundary,"","Unicode allocation root required"))?;
        let check=||if cancelled(){Err(error(ErrorKind::Cancelled,root,"Allocation census cancelled"))}else{Ok(())};
        check()?;
        #[cfg(windows)]
        if !native::ntfs(&self.anchor).map_err(|failure|io(root,failure))? {
            return Err(error(ErrorKind::Unsupported,root,"NTFS allocation records required"));
        }
        let mut probe=Probe::default();
        let facts=probe.facts(&self.anchor).map_err(|failure|io(root,failure))?;
        let original=facts.key;
        let mut measured=Allocation::default();
        let mut links=HashSet::new();
        let mut count=|facts:&Facts|->Result<u64,Error>{
            let (device,inode)=facts.key;
            if device!=original.0{return Err(error(ErrorKind::Boundary,root,"Same-device allocation census required"));}
            measured.entries=measured.entries.checked_add(1).filter(|count|*count<=bounds.maximum_entries)
                .ok_or_else(||error(ErrorKind::TooManyEntries,root,"Allocation census entry bound exceeded"))?;
            let unique=if facts.regular&&facts.links>1 {
                if links.contains(&inode){false}else{
                    let exceeded=||error(ErrorKind::TooLarge,root,"Allocation census link bound exceeded");
                    if links.len()>=bounds.maximum_links{return Err(exceeded());}
                    links.try_reserve(1).map_err(|_|exceeded())?;
                    links.insert(inode)
                }
            }else{true};
            if unique{
                measured.bytes=measured.bytes.checked_add(facts.bytes)
                    .filter(|sum|*sum<=bounds.maximum_bytes).ok_or_else(||error(ErrorKind::TooLarge,root,"Allocation census byte bound exceeded"))?;
            }
            Ok(measured.entries)
        };
        progress(count(&facts)?);
        if bounds.maximum_depth==0{return Err(error(ErrorKind::TooManyEntries,root,"Allocation census depth bound exceeded"));}
        let opened=self.anchor.try_clone().map_err(|failure|io(root,failure))?;
        let mut stack=vec![Directory::open(PathBuf::new(),opened,facts.identity).map_err(|failure|io(root,failure))?];
        loop {
            check()?;
            let depth=stack.len();
            let Some(current)=stack.last_mut() else { break; };
            let Some(Entry{name,relative,facts,opened})=current.next_entry(root,&mut probe)? else {
                if directory_revision(&current.file).map_err(|failure|io(root,failure))?!=current.observed {
                    return Err(error(ErrorKind::Conflict,root,"Directory changed during allocation census"));
                }
                stack.pop();
                continue;
            };
            progress(count(&facts)?);
            if facts.directory{
                if depth>=bounds.maximum_depth{return Err(error(ErrorKind::TooManyEntries,root,"Allocation census depth bound exceeded"));}
                let child=match opened {
                    Some(file)=>file,
                    None=>native::open_in(Path::new(root),&current.file,&name).map_err(|failure|io(root,failure))?,
                };
                let selected=directory_revision(&child).map_err(|failure|io(root,failure))?;
                if selected!=facts.identity{
                    return Err(error(ErrorKind::Conflict,root,"Directory changed during allocation census"));
                }
                stack.push(Directory::open(relative,child,selected).map_err(|failure|io(root,failure))?);
            }
        }
        check()?;
        if Workspace::new(&self.root)?.root_identity()? != original {
            return Err(error(ErrorKind::Conflict,root,"Allocation census root changed"));
        }
        Ok(measured)
    }
}

#[cfg(all(test, unix))]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
#[cfg(all(test, windows))]
#[path = "🧪️tests/windows_scope.rs"]
mod windows_scope_tests;
