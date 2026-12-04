//! 🗃️ Updates the user's PATH through the Windows registry and refreshes the shell environment.

use super::{maximum_units,rewrite,POLICY};
use std::{ffi::c_void,io,os::windows::ffi::OsStrExt,path::Path,ptr};

type KeyHandle = *mut c_void;
const CURRENT_USER: KeyHandle = 0x80000001_u32 as i32 as isize as KeyHandle;
const QUERY_SET: u32 = 0x0001 | 0x0002;
const STRING: u32 = 1;
const EXPAND_STRING: u32 = 2;
const MISSING: i32 = 2;
const MORE_DATA: i32 = 234;

#[link(name = "advapi32")]
unsafe extern "system" {
    fn RegCreateKeyExW(root: KeyHandle, name: *const u16, reserved: u32, class: *mut u16, options: u32, access: u32,
        security: *const c_void, handle: *mut KeyHandle, disposition: *mut u32) -> i32;
    fn RegOpenKeyExW(root: KeyHandle, name: *const u16, options: u32, access: u32, key: *mut KeyHandle) -> i32;
    fn RegQueryValueExW(key: KeyHandle, name: *const u16, reserved: *mut u32, kind: *mut u32, data: *mut u8, size: *mut u32) -> i32;
    fn RegSetValueExW(key: KeyHandle, name: *const u16, reserved: u32, kind: u32, data: *const u8, size: u32) -> i32;
    fn RegCloseKey(key: KeyHandle) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn ExpandEnvironmentStringsW(source:*const u16,destination:*mut u16,size:u32)->u32;
    fn CompareStringOrdinal(left: *const u16, left_units: i32, right: *const u16, right_units: i32, ignore_case: i32) -> i32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn SendMessageTimeoutW(window: *mut c_void, message: u32, parameter: usize, data: isize,
        flags: u32, milliseconds: u32, result: *mut usize) -> isize;
}

fn terminated(text: &str) -> Vec<u16> { text.encode_utf16().chain(Some(0)).collect() }
fn win(result: i32) -> io::Result<()> {
    if result==0 { Ok(()) } else { Err(io::Error::from_raw_os_error(result)) }
}
pub(super) fn same(left:&[u16],right:&[u16])->bool {
    if left.is_empty()||right.is_empty() { return left==right; }
    unsafe { CompareStringOrdinal(left.as_ptr(),left.len() as i32,right.as_ptr(),right.len() as i32,1)==2 }
}

fn check_directory(kind:u32,directory:&[u16]) -> io::Result<()> {
    if kind!=EXPAND_STRING||!directory.contains(&(b'%' as u16)) { return Ok(()); }
    let source=directory.iter().copied().chain(Some(0)).collect::<Vec<_>>();
    let mut expanded=vec![0u16;maximum_units()];
    let count=unsafe { ExpandEnvironmentStringsW(source.as_ptr(),expanded.as_mut_ptr(),expanded.len() as u32) } as usize;
    if count==0 { return Err(io::Error::last_os_error()); }
    if expanded.get(..count)!=Some(source.as_slice()) {
        return Err(io::Error::other("Windows would expand the repository PATH directory / Windows würde das Repo-PATH-Verzeichnis expandieren"));
    }
    Ok(())
}

struct Key(KeyHandle);
impl Key {
    fn open(parent: KeyHandle, path: &[u16], options: u32) -> io::Result<Self> {
        let mut handle = ptr::null_mut();
        win(unsafe { RegCreateKeyExW(parent,path.as_ptr(),0,ptr::null_mut(),options,QUERY_SET,ptr::null(),&mut handle,ptr::null_mut()) })?;
        Ok(Self(handle))
    }

    fn existing(parent:KeyHandle,path:&[u16]) -> io::Result<Option<Self>> {
        let mut handle=ptr::null_mut();
        let result=unsafe { RegOpenKeyExW(parent,path.as_ptr(),0,QUERY_SET,&mut handle) };
        if result==MISSING { return Ok(None); }
        win(result).map(|()|Some(Self(handle)))
    }

    fn read(&self, name:&[u16]) -> io::Result<Option<Value>> {
        let mut units=vec![0u16;maximum_units()];
        let mut size=(units.len()*2) as u32;
        let mut kind=0;
        let result=unsafe { RegQueryValueExW(self.0,name.as_ptr(),ptr::null_mut(),&mut kind,units.as_mut_ptr().cast(),&mut size) };
        if result==MISSING { return Ok(None); }
        if result==MORE_DATA||size%2!=0||size as usize>units.len()*2 {
            return Err(io::Error::other("Bounded Windows user PATH registry value required"));
        }
        win(result)?;
        if !matches!(kind,STRING|EXPAND_STRING) { return Err(io::Error::other("Windows user PATH registry value must be text")); }
        units.truncate(size as usize/2);
        let terminated=units.last()==Some(&0);
        if terminated { units.pop(); }
        if units.contains(&0) { return Err(io::Error::other("Windows user PATH contains an embedded terminator")); }
        Ok(Some(Value{kind,units,terminated}))
    }

    fn write(&self,name:&[u16],kind:u32,mut units:Vec<u16>) -> io::Result<()> {
        units.push(0);
        win(unsafe { RegSetValueExW(self.0,name.as_ptr(),0,kind,units.as_ptr().cast(),(units.len()*2) as u32) })
    }

    fn update(&self,name:&[u16],root:&[u16],directory:&[u16]) -> io::Result<bool> {
        let attempts=POLICY["registryAttempts"].as_u64().expect("authored registry retry limit");
        let mut changed=false;
        for _ in 0..attempts {
            let current=self.read(name)?;
            let units=current.as_ref().map_or(&[][..],|value|value.units.as_slice());
            let next=rewrite(units,root,directory,same)?;
            let kind=current.as_ref().map_or(STRING,|value|value.kind);
            check_directory(kind,directory)?;
            if next==units&&current.as_ref().is_some_and(|value|value.terminated) { return Ok(changed); }
            if self.read(name)?!=current { continue; }
            self.write(name,kind,next.clone())?;
            changed=true;
            if self.read(name)?==Some(Value{kind,units:next,terminated:true}) { return Ok(true); }
        }
        Err(io::Error::other("Windows user PATH changed concurrently / Windows Benutzer-PATH wurde gleichzeitig geändert"))
    }
}
impl Drop for Key { fn drop(&mut self) { unsafe { RegCloseKey(self.0); } } }

#[derive(PartialEq,Eq)]
struct Value { kind:u32,units:Vec<u16>,terminated:bool }

fn key_and_name() -> (Vec<u16>,Vec<u16>) {
    (terminated(POLICY["key"].as_str().expect("authored registry key")),terminated(POLICY["name"].as_str().expect("authored registry value")))
}

fn units(path:&Path) -> Vec<u16> { path.as_os_str().encode_wide().collect() }

/// 🔍️ Checks the current user's registry value before the generation is activated.
pub(crate) fn validate(root:&Path,directory:&Path) -> io::Result<()> {
    let (key,name)=key_and_name();
    let value=Key::existing(CURRENT_USER,&key)?.map(|key|key.read(&name)).transpose()?.flatten();
    let before=value.as_ref().map_or(&[][..],|value|value.units.as_slice());
    let directory=units(directory);
    rewrite(before,&units(root),&directory,same)?;
    check_directory(value.as_ref().map_or(STRING,|value|value.kind),&directory)
}

/// 💾️ Writes only the current user's stable repository PATH and announces a committed change.
pub(crate) fn persist(root:&Path,directory:&Path) -> io::Result<()> {
    let (key,name)=key_and_name();
    if Key::open(CURRENT_USER,&key,0)?.update(&name,&units(root),&units(directory))? {
        let timeout=POLICY["broadcastWindowTimeoutMs"].as_u64().expect("authored broadcast bound") as u32;
        unsafe { SendMessageTimeoutW(0xffff_usize as *mut c_void,0x001a,0,key.as_ptr() as isize,0x0002,timeout,ptr::null_mut()); }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime,UNIX_EPOCH};

    #[link(name = "advapi32")]
    unsafe extern "system" { fn RegDeleteKeyW(key:KeyHandle,name:*const u16)->i32; }

    struct Scratch(Vec<u16>);
    impl Drop for Scratch {
        fn drop(&mut self) { unsafe { RegDeleteKeyW(CURRENT_USER,self.0.as_ptr()); } }
    }

    #[test]
    fn volatile_registry_preserves_raw_strings_and_existing_kind() {
        let unique=SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let scoped=Scratch(terminated(&format!("Software\\SemioPathTest-{}-{unique}",std::process::id())));
        let key=Key::open(CURRENT_USER,&scoped.0,1).unwrap();
        let name=terminated("Path");
        assert!(key.read(&name).unwrap().is_none());
        let root=r"C:\Semio\repo".encode_utf16().collect::<Vec<_>>();
        let desired=r"C:\Semio\repo\bin".encode_utf16().collect::<Vec<_>>();
        let old=r"%LOCALAPPDATA%\tools;C:\SEMIO\repo\BIN\;D:\keep";
        key.write(&name,EXPAND_STRING,old.encode_utf16().collect()).unwrap();
        assert!(key.update(&name,&root,&desired).unwrap());
        assert!(!key.update(&name,&root,&desired).unwrap());
        let result=key.read(&name).unwrap().unwrap();
        assert_eq!(result.kind,EXPAND_STRING);
        assert!(result.terminated);
        assert_eq!(String::from_utf16(&result.units).unwrap(),r"C:\Semio\repo\bin;%LOCALAPPDATA%\tools;D:\keep");
        let malformed=terminated("OtherValue");
        key.write(&malformed,4,vec![42]).unwrap();
        assert!(key.update(&malformed,&root,&desired).is_err());
        if std::env::var_os("SystemRoot").is_some() {
            let percent_path=r"C:\%SYSTEMROOT%\Semio\repo\bin".encode_utf16().collect::<Vec<_>>();
            assert!(check_directory(EXPAND_STRING,&percent_path).is_err());
            assert!(check_directory(STRING,&percent_path).is_ok());
        }
    }
}
