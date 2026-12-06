//! 📏️ Counts physical blocks through held Linux directory descriptors.

use super::{bounded,error,io,native,Error,ErrorKind,Workspace};
use std::collections::HashSet;
use std::fs::{File,Metadata,ReadDir};
use std::os::fd::AsRawFd;
use std::os::unix::fs::MetadataExt;
use std::path::{Path,PathBuf};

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
    entries:ReadDir,
    observed:(u64,u64,i64,i64,i64,i64),
}

fn identity(metadata:&Metadata)->(u64,u64,i64,i64,i64,i64) {
    (metadata.dev(),metadata.ino(),metadata.mtime(),metadata.mtime_nsec(),metadata.ctime(),metadata.ctime_nsec())
}

fn entries(file:&File)->std::io::Result<ReadDir>{
    std::fs::read_dir(format!("/proc/self/fd/{}",file.as_raw_fd()))
}

impl Directory {
    fn open(relative:PathBuf,file:File,metadata:&Metadata)->std::io::Result<Self>{
        let entries=entries(&file)?;
        Ok(Self{relative,file,entries,observed:identity(metadata)})
    }
}

impl Workspace {
    /// 📂️ Checks whether the kernel exposes this held directory to the census.
    pub fn allocation_available(&self)->bool { entries(&self.anchor).is_ok() }

    /// 📊️ Counts blocks without following links or crossing the original volume.
    pub fn observe_allocation(&self,bounds:AllocationBounds,cancelled:&dyn Fn()->bool,progress:&mut dyn FnMut(u64))->Result<Allocation,Error> {
        let root=self.root.to_str().ok_or_else(||error(ErrorKind::Boundary,"","Unicode allocation root required"))?;
        let check=||if cancelled(){Err(error(ErrorKind::Cancelled,root,"Allocation census cancelled"))}else{Ok(())};
        check()?;
        let metadata=self.anchor.metadata().map_err(|failure|io(root,failure))?;
        let dev=metadata.dev();
        let mut measured=Allocation::default();
        let mut links=HashSet::new();
        let mut count=|facts:&Metadata|->Result<u64,Error>{
            if facts.dev()!=dev{return Err(error(ErrorKind::Boundary,root,"Same-device allocation census required"));}
            measured.entries=measured.entries.checked_add(1).filter(|count|*count<=bounds.maximum_entries)
                .ok_or_else(||error(ErrorKind::TooManyEntries,root,"Allocation census entry bound exceeded"))?;
            let unique=if facts.is_file()&&facts.nlink()>1 {
                if links.contains(&facts.ino()){false}else{
                    let exceeded=||error(ErrorKind::TooLarge,root,"Allocation census link bound exceeded");
                    if links.len()>=bounds.maximum_links{return Err(exceeded());}
                    links.try_reserve(1).map_err(|_|exceeded())?;
                    links.insert(facts.ino())
                }
            }else{true};
            if unique{
                measured.bytes=facts.blocks().checked_mul(512).and_then(|bytes|measured.bytes.checked_add(bytes))
                    .filter(|sum|*sum<=bounds.maximum_bytes).ok_or_else(||error(ErrorKind::TooLarge,root,"Allocation census byte bound exceeded"))?;
            }
            Ok(measured.entries)
        };
        progress(count(&metadata)?);
        if bounds.maximum_depth==0{return Err(error(ErrorKind::TooManyEntries,root,"Allocation census depth bound exceeded"));}
        let opened=self.anchor.try_clone().map_err(|failure|io(root,failure))?;
        let mut stack=vec![Directory::open(PathBuf::new(),opened,&metadata).map_err(|failure|io(root,failure))?];
        loop {
            check()?;
            let depth=stack.len();
            let Some(current)=stack.last_mut() else { break; };
            let Some(entry)=current.entries.next() else {
                if identity(&current.file.metadata().map_err(|failure|io(root,failure))?)!=current.observed {
                    return Err(error(ErrorKind::Conflict,root,"Directory changed during allocation census"));
                }
                stack.pop();
                continue;
            };
            let entry=entry.map_err(|failure|io(root,failure))?;
            let name=entry.file_name();
            let name=name.to_str().ok_or_else(||error(ErrorKind::Boundary,root,"Unicode allocation entry required"))?;
            let relative=current.relative.join(name);
            bounded(&self.root.join(&relative))?;
            let facts=std::fs::symlink_metadata(entry.path()).map_err(|failure|io(root,failure))?;
            progress(count(&facts)?);
            if facts.is_dir(){
                if depth>=bounds.maximum_depth{return Err(error(ErrorKind::TooManyEntries,root,"Allocation census depth bound exceeded"));}
                let child=native::open_in(Path::new(root),&current.file,name).map_err(|failure|io(root,failure))?;
                let opened=child.metadata().map_err(|failure|io(root,failure))?;
                if !opened.is_dir()||identity(&opened)!=identity(&facts){
                    return Err(error(ErrorKind::Conflict,root,"Directory changed during allocation census"));
                }
                stack.push(Directory::open(relative,child,&opened).map_err(|failure|io(root,failure))?);
            }
        }
        check()?;
        if Workspace::new(&self.root)?.root_identity()? != (dev,metadata.ino()){
            return Err(error(ErrorKind::Conflict,root,"Allocation census root changed"));
        }
        Ok(measured)
    }
}
