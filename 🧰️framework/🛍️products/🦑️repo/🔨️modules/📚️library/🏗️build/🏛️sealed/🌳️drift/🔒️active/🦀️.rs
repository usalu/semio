//! 🔒️ Keeps one physical drift walk per checkout active until its readers leave.

use std::{collections::HashSet, io, path::{Path, PathBuf}, sync::{Arc, LazyLock, Mutex}};

static ACTIVE: LazyLock<Mutex<HashSet<PathBuf>>> = LazyLock::new(Mutex::default);

pub(super) struct ActiveWalk(PathBuf);

impl ActiveWalk {
    /// 🎟️ Reserves the checkout for the collect call and any physical workers it starts.
    pub(super) fn acquire(root: PathBuf) -> io::Result<Arc<Self>> {
        if !ACTIVE.lock().expect("active drift walks").insert(root.clone()) {
            return Err(io::Error::new(io::ErrorKind::WouldBlock, "a sealed drift walk is still active for this checkout"));
        }
        Ok(Arc::new(Self(root)))
    }

    pub(super) fn root(&self) -> &Path { &self.0 }
}

impl Drop for ActiveWalk {
    fn drop(&mut self) { ACTIVE.lock().expect("active drift walks").remove(&self.0); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_physical_worker_retains_the_slot_after_its_collector_leaves() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
        let here = std::env::temp_dir().join("drift-walk-primary");
        let owner = ActiveWalk::acquire(here.clone()).unwrap();
        assert_eq!(ActiveWalk::acquire(here.clone()).is_ok(), cases[0]["canStart"].as_bool().unwrap());
        let worker = Arc::clone(&owner);
        assert_eq!(worker.root(), here);
        drop(owner);
        assert_eq!(ActiveWalk::acquire(here.clone()).is_ok(), cases[1]["canStart"].as_bool().unwrap());
        let elsewhere = ActiveWalk::acquire(here.with_file_name("drift-walk-secondary")).unwrap();
        drop(worker);
        assert_eq!(ActiveWalk::acquire(here).is_ok(), cases[2]["canStart"].as_bool().unwrap());
        drop(elsewhere);
    }
}
