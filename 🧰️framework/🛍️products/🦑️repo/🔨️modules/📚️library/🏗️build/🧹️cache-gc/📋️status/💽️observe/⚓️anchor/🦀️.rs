//! ⚓️ Reads the bound canonical anchor and physical identities for a directory partition.

use super::{check, ProbeError, ANCHOR};
use semio_framework_filesystem_workspace::Workspace;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Deserialize, Eq, PartialEq, Serialize)]
pub(super) struct Identity {
    dev: String,
    ino: String,
    mode: u32,
}

impl Identity {
    fn new(device:u64,inode:u64,mode:u32)->Self {
        Self { dev:device.to_string(),ino:inode.to_string(),mode }
    }

    pub fn same_device(&self,other:&Self)->bool { self.dev==other.dev }
    pub fn same_inode(&self,other:&Self)->bool { self.ino==other.ino }
}

#[derive(Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all="camelCase")]
pub(super) struct Anchor {
    version:u8,
    kind:String,
    pub filesystem_bytes:u64,
    pub maximum_physical_bytes:u64,
    pub underlying:Identity,
    #[serde(skip_serializing_if="Option::is_none")]
    case_fold:Option<String>,
}

#[derive(Eq,PartialEq)]
pub(super) struct Proof {
    pub anchor:Anchor,
    file:(u64,u64,u64),
}

pub(super) fn read(workspace:&Workspace,path:&Path,maximum:u64,cancelled:&dyn Fn()->bool)->Result<Proof,ProbeError> {
    check(cancelled)?;
    let relative=path.file_name().and_then(|name|name.to_str()).ok_or(ProbeError::Unavailable)?;
    let before=single_file(path).filter(|(_,_,len)|*len>0&&*len<=maximum).ok_or(ProbeError::Unavailable)?;
    let mut bytes=Vec::new();
    let result=workspace.observe_bytes(relative,maximum,cancelled,&mut |part|bytes.extend_from_slice(part));
    check(cancelled)?;
    result.map_err(|_|ProbeError::Unavailable)?;
    if bytes.len() as u64!=before.2 || single_file(path)!=Some(before) { return Err(ProbeError::Unavailable); }
    let wire=std::str::from_utf8(&bytes).map_err(|_|ProbeError::Unavailable)?;
    ANCHOR.validate_json(wire).map_err(|_|ProbeError::Unavailable)?;
    let anchor:Anchor=serde_json::from_str(wire).map_err(|_|ProbeError::Unavailable)?;
    let mut canonical=serde_json::to_vec(&anchor).map_err(|_|ProbeError::Unavailable)?;
    canonical.push(b'\n');
    if bytes!=canonical { return Err(ProbeError::Unavailable); }
    Ok(Proof { anchor,file:before })
}

#[cfg(unix)]
pub(super) fn identity(path:&Path)->Option<Identity> {
    use std::os::unix::fs::MetadataExt;
    let facts=path.symlink_metadata().ok()?;
    facts.is_dir().then(||Identity::new(facts.dev(),facts.ino(),facts.mode()))
}

#[cfg(unix)]
fn single_file(path:&Path)->Option<(u64,u64,u64)> {
    use std::os::unix::fs::MetadataExt;
    let facts=path.symlink_metadata().ok()?;
    (facts.is_file()&&facts.nlink()==1).then(||(facts.dev(),facts.ino(),facts.len()))
}

#[cfg(not(any(unix,windows)))]
pub(super) fn identity(_path:&Path)->Option<Identity> { None }

#[cfg(not(any(unix,windows)))]
fn single_file(_path:&Path)->Option<(u64,u64,u64)> { None }

#[cfg(windows)]
pub(super) fn identity(path:&Path)->Option<Identity> {
    let information=windows_file(path)?;
    let mode=0o040000|if information.attributes&1==1{0o444}else{0o666};
    (information.attributes&0x410==0x10).then(||Identity::new(u64::from(information.serial),words(information.index),mode))
}

#[cfg(windows)]
fn single_file(path:&Path)->Option<(u64,u64,u64)> {
    let information=windows_file(path)?;
    (information.attributes&0x410==0&&information.links==1).then(||(u64::from(information.serial),words(information.index),words(information.size)))
}

#[cfg(windows)]
#[repr(C)]
struct Information { attributes:u32, timestamps:[u32;6], serial:u32, size:[u32;2], links:u32, index:[u32;2] }

#[cfg(windows)]
fn words([high,low]:[u32;2])->u64 { (u64::from(high)<<32)|u64::from(low) }

#[cfg(windows)]
fn windows_file(path:&Path)->Option<Information> {
    use std::{mem::MaybeUninit,os::windows::{fs::OpenOptionsExt,io::{AsRawHandle,RawHandle}}};
    #[link(name="kernel32")]
    unsafe extern "system" { fn GetFileInformationByHandle(file:RawHandle,info:*mut Information)->i32; }
    let file=std::fs::OpenOptions::new().access_mode(0x80).custom_flags(0x02200000).open(path).ok()?;
    let mut facts=MaybeUninit::uninit();
    (unsafe{GetFileInformationByHandle(file.as_raw_handle(),facts.as_mut_ptr())}!=0).then(||unsafe{facts.assume_init()})
}
