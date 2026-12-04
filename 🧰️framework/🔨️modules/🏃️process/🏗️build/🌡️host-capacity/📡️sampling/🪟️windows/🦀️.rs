//! 🪟️ Observes physical and commit availability using the Windows memory manager.

use super::{Counters,Facts,Probe};

pub(super) fn facts(_:&Probe<'_>,_:&dyn Fn()->bool)->Option<Facts>{
    #[repr(C)]
    struct Memory { length:u32,load:u32,total:u64,available:u64,commit:u64,commit_available:u64,remaining:[u64;3] }
    #[link(name="kernel32")]
    unsafe extern "system"{fn GlobalMemoryStatusEx(memory:*mut Memory)->i32;}
    let mut memory=Memory{length:size_of::<Memory>() as u32,load:0,total:0,available:0,commit:0,commit_available:0,remaining:[0;3]};
    if unsafe{GlobalMemoryStatusEx(&mut memory)}==0{return None;}
    let counters=Counters{available:Some(memory.available.min(memory.commit_available)),..Default::default()};
    Some(Facts{physical:memory.total,cores:crate::repo_cli::host_profile::cpu_count().unwrap_or(1),load:None,counters,platform:"win32"})
}
