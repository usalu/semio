//! 🪟️ Observes physical and commit availability using the Windows memory manager.

use super::{Counters,Facts,Probe};

pub(super) fn facts(_:&Probe<'_>,_:&dyn Fn()->bool)->Option<Facts>{
    let memory=crate::profile::windows_memory()?;
    let counters=Counters{available:Some(memory.available.min(memory.commit_available)),..Default::default()};
    Some(Facts{physical:memory.total,cores:crate::profile::cpu_count().unwrap_or(1),load:None,counters,platform:"win32"})
}
