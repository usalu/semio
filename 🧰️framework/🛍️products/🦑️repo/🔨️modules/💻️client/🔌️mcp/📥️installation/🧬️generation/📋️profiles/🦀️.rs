//! 📋️ Installs the managed POSIX PATH block beneath a pinned user-home descriptor.

use super::{path_bound, policy, posix_open, refused, rename, Progress};
use std::collections::hash_map::RandomState;
use std::ffi::{c_char, CStr, CString};
use std::fs::{File, Metadata, OpenOptions, Permissions};
use std::hash::BuildHasher;
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::Path;

unsafe extern "C" {
    fn openat(directory: i32, name: *const c_char, flags: i32, ...) -> i32;
    fn unlinkat(directory: i32, name: *const c_char, flags: i32) -> i32;
    fn fchown(file: i32, user: u32, group: u32) -> i32;
}

const CREATE: i32 = if cfg!(target_os = "macos") { 0x0200 } else { 0x0040 };
const EXCLUSIVE: i32 = if cfg!(target_os = "macos") { 0x0800 } else { 0x0080 };
const CLOSE_ON_EXEC: i32 = if cfg!(target_os = "macos") { 0x01000000 } else { 0x00080000 };

fn maximum() -> u64 { policy()["maximumProfileBytes"].as_u64().expect("shell profile bound") }

fn open(home: &File, name: &CStr, create: bool) -> io::Result<File> {
    let access = if create { 1 | CREATE | EXCLUSIVE } else { 0 };
    let flags = access | CLOSE_ON_EXEC | posix_open::physical_flags(false, true);
    let descriptor = unsafe { openat(home.as_raw_fd(),name.as_ptr(),flags,0o600i32) };
    if descriptor < 0 {return Err(io::Error::last_os_error());}
    let file = unsafe { File::from_raw_fd(descriptor) };
    if !file.metadata()?.is_file() {return Err(refused("Physical shell profile required"));}
    Ok(file)
}

fn unlink(home: &File, name: &CStr) -> io::Result<()> {
    if unsafe { unlinkat(home.as_raw_fd(),name.as_ptr(),0) }==0 {Ok(())} else {Err(io::Error::last_os_error())}
}

struct Stage<'a> { home: &'a File, name: CString, disposable: bool }

impl Drop for Stage<'_> {
    fn drop(&mut self) {
        if self.disposable { let _ = unlink(self.home,&self.name); }
    }
}

fn identity(metadata: &Metadata) -> (u64,u64) { (metadata.dev(),metadata.ino()) }

fn same_contents_metadata(left: &Metadata, right: &Metadata) -> bool {
    identity(left)==identity(right) && left.len()==right.len() && left.mode()==right.mode()
        && left.mtime()==right.mtime() && left.mtime_nsec()==right.mtime_nsec()
        && left.uid()==right.uid() && left.gid()==right.gid()
}

fn same_revision(left: &Metadata, right: &Metadata) -> bool {
    same_contents_metadata(left,right) && left.ctime()==right.ctime() && left.ctime_nsec()==right.ctime_nsec()
}

struct Original { facts: Metadata, bytes: Vec<u8> }

fn read(home: &File, name: &CStr, check: &mut impl FnMut(Progress)->io::Result<()>) -> io::Result<Option<Original>> {
    check(Progress::Profiles)?;
    let mut file = match open(home,name,false) {
        Err(error) if error.kind()==io::ErrorKind::NotFound => return Ok(None),
        result => result?,
    };
    let facts = file.metadata()?;
    if facts.len()>maximum() {return Err(refused("Bounded shell profile required"));}
    let mut reader = (&mut file).take(maximum()+1);
    let mut bytes = Vec::new();
    let mut chunk = [0;16*1024];
    loop {
        check(Progress::Profiles)?;
        let count = reader.read(&mut chunk)?;
        if count==0 {break;}
        bytes.extend_from_slice(&chunk[..count]);
    }
    if bytes.len() as u64>maximum() || bytes.len() as u64!=facts.len() || !same_revision(&facts,&file.metadata()?) {
        return Err(refused("Shell profile changed during bounded read"));
    }
    Ok(Some(Original {facts,bytes}))
}

fn render(before: &[u8], directory: &str) -> io::Result<Vec<u8>> {
    let marker = policy()["marker"].as_str().expect("shell profile marker");
    let start = format!("# >>> {marker}");
    let end = format!("# <<< {marker}");
    let mut marks = Vec::with_capacity(2);
    let (mut offset,mut newline) = (0,b"\n".as_slice());
    for line in before.split_inclusive(|&byte|byte==b'\n') {
        let content = line.strip_suffix(b"\n").map_or(line,|rest| {
            newline = if rest.ends_with(b"\r") {b"\r\n"} else {b"\n"};
            rest.strip_suffix(b"\r").unwrap_or(rest)
        });
        if content==start.as_bytes() || content==end.as_bytes() {
            if marks.len()==2 {return Err(refused("Ambiguous managed repository PATH block"));}
            marks.push((content==start.as_bytes(),offset,offset+content.len(),newline));
        }
        offset+=line.len();
    }
    let (prefix,suffix,newline) = match marks.as_slice() {
        [] => (before,b"".as_slice(),newline),
        [(true,start,_,newline),(false,_,end,_)] => (&before[..*start],&before[*end..],*newline),
        _ => return Err(refused("Ambiguous managed repository PATH block")),
    };
    let quote = format!("'{}'",directory.replace('\'',"'\\''"));
    let block = format!("{start}
_semio_repo_remaining=\"$PATH:\"
_semio_repo_path={quote}
while [ -n \"$_semio_repo_remaining\" ]; do
  _semio_repo_entry=${{_semio_repo_remaining%%:*}}
  _semio_repo_remaining=${{_semio_repo_remaining#*:}}
  if [ \"$_semio_repo_entry\" != {quote} ]; then _semio_repo_path=\"$_semio_repo_path:$_semio_repo_entry\"; fi
done
export PATH=\"$_semio_repo_path\"
unset _semio_repo_remaining _semio_repo_path _semio_repo_entry
{end}");
    let mut output = prefix.to_vec();
    if marks.is_empty() && !prefix.is_empty() && !prefix.ends_with(b"\n") {output.extend_from_slice(newline);}
    for (index,line) in block.split('\n').enumerate() {
        if index>0 {output.extend_from_slice(newline);}
        output.extend_from_slice(line.as_bytes());
    }
    if marks.is_empty() {output.extend_from_slice(newline);}
    output.extend_from_slice(suffix);
    if output.len() as u64>maximum() {return Err(refused("Bounded updated shell profile required"));}
    Ok(output)
}

struct Change { name: CString, prior: Option<Original>, bytes: Vec<u8> }

pub(super) struct Profiles { home: File, path: std::path::PathBuf, changes: Vec<Change> }

pub(super) fn prepare(home: &Path, bin: &Path, check: &mut impl FnMut(Progress)->io::Result<()>) -> io::Result<Profiles> {
    let directory = bin.to_str().filter(|value| bin.is_absolute() && !value.contains(':') && path_bound(bin))
        .ok_or_else(||refused("Absolute bounded POSIX PATH directory required"))?;
    let anchored = OpenOptions::new().read(true).custom_flags(posix_open::physical_flags(true,false)).open(home)?;
    let path = home.canonicalize()?;
    if !path_bound(&path) || !path_bound(&path.join(".semio-repo-path-0000000000000000")) || identity(&anchored.metadata()?)!=identity(&std::fs::metadata(&path)?) {
        return Err(refused("Exact bounded profile home required"));
    }
    let mut changes = Vec::new();
    let optional = policy()["existingShellProfiles"].as_array().expect("existing shell profiles policy");
    for name in policy()["shellProfiles"].as_array().expect("shell profiles policy").iter().filter_map(|name|name.as_str()) {
        if !path_bound(&path.join(name)) {return Err(refused("Bounded shell profile path required"));}
        let file = CString::new(name)?;
        let prior = read(&anchored,&file,check)?;
        if prior.is_none() && optional.iter().any(|entry|entry==name) {continue;}
        let before = prior.as_ref().map_or(b"".as_slice(),|prior|prior.bytes.as_slice());
        let bytes = render(before,directory)?;
        if bytes!=before {changes.push(Change {name:file,prior,bytes});}
    }
    Ok(Profiles {home:anchored,path,changes})
}

impl Profiles {
    pub(super) fn publish(self, check: &mut impl FnMut(Progress)->io::Result<()>) -> io::Result<()> {
        for Change {name,prior,bytes} in self.changes {
            check(Progress::Profiles)?;
            let token = RandomState::new().hash_one(std::process::id());
            let temporary = CString::new(format!(".semio-repo-path-{token:016x}"))?;
            let mut file = open(&self.home,&temporary,true)?;
            let mut staged = Stage {home:&self.home,name:temporary,disposable:true};
            for chunk in bytes.chunks(16*1024) {
                check(Progress::Profiles)?;
                file.write_all(chunk)?;
            }
            if let Some(prior) = &prior {
                let staged_facts = file.metadata()?;
                if (prior.facts.uid(),prior.facts.gid()) != (staged_facts.uid(),staged_facts.gid())
                    && unsafe { fchown(file.as_raw_fd(),prior.facts.uid(),prior.facts.gid()) }!=0 {
                    return Err(io::Error::last_os_error());
                }
                file.set_permissions(Permissions::from_mode(prior.facts.mode()&0o777))?;
            }
            file.sync_all()?;
            check(Progress::Profiles)?;
            if identity(&self.home.metadata()?)!=identity(&std::fs::metadata(&self.path)?) {
                return Err(refused("Shell profile home changed before publication"));
            }
            let fd = self.home.as_raw_fd();
            if let Some(prior) = prior {
                if !same_revision(&prior.facts,&open(&self.home,&name,false)?.metadata()?) {
                    return Err(refused("Shell profile changed before publication"));
                }
                let replacing = file.metadata()?;
                rename::publish_profile_at(fd,&staged.name,&name,true)?;
                staged.disposable = false;
                let held = read(&self.home,&staged.name,&mut |_|Ok(()));
                if !matches!(held,Ok(Some(original)) if same_contents_metadata(&original.facts,&prior.facts) && original.bytes==prior.bytes) {
                    if matches!(read(&self.home,&name,&mut |_|Ok(())),Ok(Some(current)) if same_contents_metadata(&current.facts,&replacing) && current.bytes==bytes) {
                        rename::publish_profile_at(fd,&staged.name,&name,true)?;
                    }
                    self.home.sync_all()?;
                    return Err(io::Error::other(format!("Shell profile changed during publication (retained copy: {})",staged.name.to_string_lossy())));
                }
                unlink(&self.home,&staged.name)?;
            } else {
                rename::publish_profile_at(fd,&staged.name,&name,false)?;
                staged.disposable = false;
            }
            self.home.sync_all()?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn exact_markers_keep_user_bytes_and_retain_newlines() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/posix-profiles.json")).unwrap();
        let directory = "/home/a'b/.local/bin";
        for row in fixture["cases"].as_array().unwrap() {
            let name = row["name"].as_str().unwrap();
            let input = row["before"].as_str().unwrap().as_bytes();
            let result = render(input,directory);
            if row["refuse"]==true { assert!(result.is_err(),"{name}");continue; }
            let bytes = result.unwrap();
            let prefix = row["prefix"].as_str().unwrap().as_bytes();
            let suffix = row["suffix"].as_str().unwrap().as_bytes();
            let body = bytes.strip_prefix(prefix).unwrap().strip_suffix(suffix).unwrap();
            let text = std::str::from_utf8(body).unwrap();
            let newline = row["newline"].as_str().unwrap();
            assert!(text.starts_with(&format!("# >>> semio native repo PATH{newline}")),"{name}");
            assert!(text.contains("'/home/a'\\''b/.local/bin'"),"{name}");
            let final_newline = row["hasFinalNewline"].as_bool().unwrap_or(true);
            assert!(text.ends_with(&format!("# <<< semio native repo PATH{}",if final_newline {newline} else {""})),"{name}");
            assert_eq!(render(&bytes,directory).unwrap(),bytes,"{name}");
        }
        let bytes = render(b"\xfflegacy bytes\n",directory).unwrap();
        assert!(bytes.starts_with(b"\xfflegacy bytes\n"));
    }

    #[test]
    fn system_shell_keeps_empty_components_and_moves_only_the_installed_directory() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).unwrap();
        let scratch = super::super::tests::root("profiles-shell");
        let profile = scratch.path.join("profile");
        fs::write(&profile,render(b"","/home/a'b/.local/bin").unwrap()).unwrap();
        for row in fixture["pathCases"].as_array().unwrap() {
            let components = row["components"].as_array().unwrap().iter().map(|value|value.as_str().unwrap()).collect::<Vec<_>>();
            let result = std::process::Command::new("/bin/sh")
                .args(["-ec",r#". "$1"; . "$1"; printf '%s' "$PATH""#,"repo-path-profile"])
                .arg(&profile)
                .env_clear()
                .env("PATH",components.join(":"))
                .output()
                .unwrap();
            assert!(result.status.success(),"{:?}",result.stderr);
            assert_eq!(result.stdout,row["expected"].as_str().unwrap().as_bytes());
        }
    }

    #[test]
    fn no_user_file_changes_during_preflight_or_cancellation() {
        let scratch = super::super::tests::root("profiles");
        let home = &scratch.path;
        let bin = home.join(".local/bin");
        let existing = home.join(".profile");
        let optional = home.join(".bash_profile");
        fs::write(&existing,b"before\n").unwrap();
        fs::set_permissions(&existing,Permissions::from_mode(0o640)).unwrap();
        fs::write(&optional,b"bash_profile\n").unwrap();
        let malformed = home.join(".zshrc");
        fs::write(&malformed,b"# >>> semio native repo PATH\n").unwrap();
        assert!(prepare(home,&bin,&mut |_|Ok(())).is_err());
        assert_eq!(fs::read(&existing).unwrap(),b"before\n");
        assert!(!home.join(".bashrc").exists());
        fs::remove_file(malformed).unwrap();
        let prepared = prepare(home,&bin,&mut |_|Ok(())).unwrap();
        let mut steps = 0;
        assert!(prepared.publish(&mut |_|{
            steps+=1;
            if steps==3 {Err(io::Error::from(io::ErrorKind::Interrupted))} else {Ok(())}
        }).is_err());
        assert_eq!(fs::read(&existing).unwrap(),b"before\n");
        assert!(!fs::read_dir(home).unwrap().flatten().any(|entry|entry.file_name().to_string_lossy().starts_with(".semio-repo-path-")));
        let prepared = prepare(home,&bin,&mut |_|Ok(())).unwrap();
        let mut steps = 0;
        assert!(prepared.publish(&mut |_|{
            steps+=1;
            if steps==4 {Err(io::Error::from(io::ErrorKind::Interrupted))} else {Ok(())}
        }).is_err());
        let first = fs::read(&existing).unwrap();
        assert_eq!(first,render(b"before\n",bin.to_str().unwrap()).unwrap());
        assert_eq!(fs::read(&optional).unwrap(),b"bash_profile\n");
        let prepared = prepare(home,&bin,&mut |_|Ok(())).unwrap();
        prepared.publish(&mut |_|Ok(())).unwrap();
        assert_eq!(fs::read(&existing).unwrap(),first);
        let facts = fs::metadata(&existing).unwrap();
        assert_eq!(facts.mode()&0o777,0o640);
        assert!(fs::read(&optional).unwrap().starts_with(b"bash_profile\n"));
        assert!(!home.join(".bash_login").exists());
        let again = prepare(home,&bin,&mut |_|Ok(())).unwrap();
        assert!(again.changes.is_empty());
        again.publish(&mut |_|Ok(())).unwrap();
        assert!(same_revision(&facts,&fs::metadata(&existing).unwrap()));
    }

    #[test]
    fn symlinks_fifos_and_large_profiles_do_not_escape_or_block_the_reader() {
        let scratch = super::super::tests::root("path-bound");
        let home = &scratch.path;
        let bin = home.join(".local/bin");
        let profile = home.join(".profile");
        let other = home.join("other");
        fs::write(&other,b"untouched").unwrap();
        std::os::unix::fs::symlink(&other,&profile).unwrap();
        assert!(prepare(home,&bin,&mut |_|Ok(())).is_err());
        assert_eq!(fs::read(&other).unwrap(),b"untouched");
        fs::remove_file(&profile).unwrap();
        #[cfg(target_os="macos")]
        type Mode = u16;
        #[cfg(not(target_os="macos"))]
        type Mode = u32;
        unsafe extern "C" {fn mkfifo(path:*const c_char,mode:Mode)->i32;}
        use std::os::unix::ffi::OsStrExt;
        let path = CString::new(profile.as_os_str().as_bytes()).unwrap();
        assert_eq!(unsafe {mkfifo(path.as_ptr(),0o600)},0);
        assert!(prepare(home,&bin,&mut |_|Ok(())).is_err());
        fs::remove_file(&profile).unwrap();
        File::create(&profile).unwrap().set_len(maximum()+1).unwrap();
        let mut reads = 0;
        let failure = prepare(home,&bin,&mut |_|{reads+=1;Ok(())});
        assert!(failure.is_err());
        assert_eq!(reads,1);
    }

    #[test]
    fn concurrent_profile_edits_and_foreign_temporaries_survive() {
        let scratch = super::super::tests::root("path-identity");
        let home = &scratch.path;
        let bin = home.join(".local/bin");
        let profile = home.join(".profile");
        fs::write(&profile,b"before\n").unwrap();
        let foreign = home.join(".semio-repo-path-0000000000000000");
        fs::write(&foreign,b"foreign entry").unwrap();
        let prepared = prepare(home,&bin,&mut |_|Ok(())).unwrap();
        let mut steps = 0;
        assert!(prepared.publish(&mut |_|{
            steps+=1;
            if steps==3 {fs::write(&profile,b"live editor replacement\n")?;}
            Ok(())
        }).is_err());
        assert_eq!(fs::read(&profile).unwrap(),b"live editor replacement\n");
        assert_eq!(fs::read(&foreign).unwrap(),b"foreign entry");
    }
}
