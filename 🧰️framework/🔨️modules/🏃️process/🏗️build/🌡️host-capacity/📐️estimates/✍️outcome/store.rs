//! 🔏️ Publishes one bounded update under the retained writer's lock protocol.
use super::record;
use crate::{history, protocol, DOCUMENT};
use semio_framework_filesystem_workspace::{Error, ErrorKind, ObservedDirectory, Workspace};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

const LOCK: &str = "estimates.lock";
static TEMPORARY: AtomicU64 = AtomicU64::new(0);

struct Writer {
    root: PathBuf,
    lock: ObservedDirectory,
    workspace: Workspace,
}

impl Writer {
    fn open(root: &Path, stale: Duration) -> Option<(Self, Instant)> {
        let deadline = Instant::now().checked_add(stale)?;
        let workspace = Workspace::new(root).ok()?;
        let path = root.join(LOCK);
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)] {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        loop {
            let at = Instant::now();
            if at >= deadline || workspace.root_identity().ok() != ObservedDirectory::open(root).ok()?.identity().ok() { return None; }
            match builder.create(&path) {
                Ok(()) => {
                    let lock=ObservedDirectory::open(&path).ok()?;
                    return Some((Self {root:root.to_owned(),lock,workspace},at.checked_add(stale)?));
                }
                Err(error) if error.kind()==std::io::ErrorKind::AlreadyExists => std::thread::sleep(Duration::from_millis(25).min(deadline.saturating_duration_since(at))),
                Err(_) => return None,
            }
        }
    }

    fn current(&self) -> bool {
        let verify=||Some(ObservedDirectory::open(&self.root).ok()?.identity().ok()?==self.workspace.root_identity().ok()?
            && ObservedDirectory::open(&self.root.join(LOCK)).ok()?.identity().ok()?==self.lock.identity().ok()?);
        verify()==Some(true)
    }
}

impl Drop for Writer {
    fn drop(&mut self) {
        if self.current() { let _=fs::remove_dir(self.root.join(LOCK)); }
    }
}

/// 💾️ Writes only learnable evidence to the same validated history used by native and retained readers.
pub fn update(root: &Path, policy: &Value, event: &Value) -> Option<()> {
    explain(root,policy,event).ok()
}

/// 🔎 The same update, answering the step that refused it (never learnable, writer lock, history bytes, publish) so a failure explains itself.
/// @see update
pub fn explain(root: &Path, policy: &Value, event: &Value) -> Result<(),String> {
    let empty=json!({"version":1,"classes":{}});
    record(policy,&empty,event).ok_or("the event teaches nothing")?;
    let stale=Duration::from_millis(policy["wait"]["lockStaleMilliseconds"].as_u64().ok_or("lock stale time")?);
    let (writer,deadline)=Writer::open(root,stale).ok_or("the writer lock was not acquired")?;
    let maximum=protocol("maximumEstimateBytes").as_u64().ok_or("maximum estimate bytes")?;
    let name=protocol("estimatesFile").as_str().ok_or("estimates file name")?;
    let cancelled=||Instant::now()>=deadline;
    let previous=writer.workspace.entry_facts(name,&cancelled).map_err(|error|format!("history facts: {error:?}"))?;
    let mut bytes=Vec::new();
    if let Some(predecessor)=&previous {
        if predecessor.directory || predecessor.link_count()!=1 {return Err("the history is not a plain file".into());}
        if predecessor.byte_length()<=maximum {
            writer.workspace.observe_entry_bytes(name,maximum,predecessor,&cancelled,&mut |chunk|bytes.extend_from_slice(chunk)).map_err(|error|format!("history read: {error:?}"))?;
        }
    }
    let old=history(&bytes).unwrap_or(empty);
    let mut next=record(policy,&old,event).ok_or("the event teaches nothing to the stored history")?;
    next["measure"]=DOCUMENT["definitions"]["Observers"]["const"]["measure"].clone();
    let wire=serde_json::to_vec(&next).map_err(|error|error.to_string())?;
    history(&wire).ok_or("the updated history is not valid")?;
    let serial=TEMPORARY.fetch_add(1,Ordering::Relaxed);
    let temp=format!("{name}.{}.{serial}.tmp",std::process::id());
    writer.workspace.publish_owned_file(name,&temp,&wire,previous.as_ref(),&cancelled,&||{
        if writer.current() { Ok(()) }
        else { Err(Error{kind:ErrorKind::Conflict,path:name.to_owned(),detail:"Learned history writer changed".into(),recovery_path:None}) }
    }).map_err(|error|format!("history publish: {error:?}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn concurrent_owners_keep_each_sample_and_existing_busy_lock() {
        let base=std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").unwrap_or_else(||std::env::temp_dir().into());
        let root=PathBuf::from(base).join(format!("he-{}",std::process::id()));
        fs::create_dir_all(&root).unwrap();
        struct Cleanup(PathBuf);
        impl Drop for Cleanup {fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
        let _owned=Cleanup(root.clone());
        let rows:Value=serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        let event=rows[0]["event"].clone();
        let policy=json!({"wait":{"lockStaleMilliseconds":20000},"estimates":{"maximumSamples":16,"maximumClasses":20,"phaseReferenceMegabytes":1024}});
        std::thread::scope(|scope|{
            for at in 1..=4 {
                let mut event=event.clone();
                event["endedAtMs"]=at.into();
                let (root,policy)=(&root,&policy);
                scope.spawn(move||if let Err(reason)=explain(root,policy,&event){panic!("update {at} refused: {reason}");});
            }
        });
        let file=root.join(protocol("estimatesFile").as_str().unwrap());
        let before=fs::read(&file).unwrap();
        let stored=history(&before).unwrap();
        assert_eq!(stored["classes"]["test"]["samples"].as_array().unwrap().iter().map(|row|row["atMs"].as_u64().unwrap())
            .collect::<Vec<_>>(),[4,3,2,1]);
        fs::create_dir(root.join(LOCK)).unwrap();
        let mut policy=policy;
        policy["wait"]["lockStaleMilliseconds"]=5.into();
        assert!(update(&root,&policy,&event).is_none());
        assert_eq!(fs::read(file).unwrap(),before);
        assert!(root.join(LOCK).is_dir());
    }
}
