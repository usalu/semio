//! 🐧️ Observes Linux procfs and the memory and CPU cgroup hierarchy.

use super::{Counters,Facts,Probe};
#[path="🎛️controllers/🦀️.rs"]
mod controllers;
use controllers::{group,cpu_group};
#[path="🧱️memory/🦀️.rs"]
mod memory;
use std::{io::Read,path::{Path,PathBuf}};

fn read(path:&Path)->Option<String>{
    let mut text=String::new();
    std::fs::File::open(path).ok()?.take(1<<20).read_to_string(&mut text).ok()?;
    Some(text)
}
fn proc(path:&str)->Option<String>{read(Path::new(path))}
fn value(text:&str,name:&str)->Option<u64>{text.lines().find_map(|line|line.strip_prefix(name))?.split_whitespace().next()?.parse().ok()}

fn chain(base:&str,path:&str)->Vec<PathBuf>{
    let base=Path::new(base);
    let path=base.join(path.trim_start_matches('/'));
    path.ancestors().take_while(|path|path.starts_with(base)).map(Path::to_path_buf).collect()
}
fn number(path:&Path)->Option<u64>{read(path)?.trim().parse().ok()}

pub(super) fn facts(_:&Probe<'_>,cancelled:&dyn Fn()->bool)->Option<Facts>{
    let mem=proc("/proc/meminfo")?;
    let vm=proc("/proc/vmstat")?;
    let memory=|name|value(&mem,name).and_then(|value|value.checked_mul(1024));
    let stall=proc("/proc/pressure/memory").and_then(|text|text.lines().find_map(|line|line.strip_prefix("some avg10="))?.split_whitespace().next()?.parse().ok());
    let files=proc("/proc/sys/fs/file-nr").and_then(|text|{
        let mut row=text.split_whitespace().map(str::parse::<u64>);
        Some((row.next()?.ok()?.saturating_sub(row.next()?.ok()?),row.next()?.ok()?))
    });
    let membership=proc("/proc/self/cgroup").unwrap_or_default();
    let v2=group(&membership,"");
    let v1=group(&membership,"memory");
    let (base,path)=v1.as_ref().or(v2.as_ref()).map(|(base,path)|(base.as_str(),*path)).unwrap_or(("/sys/fs/cgroup",""));
    let (maximum,current)=if v1.is_some(){("memory.limit_in_bytes","memory.usage_in_bytes")}else{("memory.max","memory.current")};
    let (limit,room)=memory::memory_bounds(chain(base,path).into_iter().map_while(|dir| {
        if cancelled(){return None;}
        let cap=number(&dir.join(maximum));
        let used=cap.filter(|&cap|cap<1<<62).and_then(|_|number(&dir.join(current)));
        Some((cap,used))
    }));
    if cancelled(){return None;}
    let physical=memory("MemTotal:")?;
    let available=memory("MemAvailable:")?;
    let available=room.map_or(available,|room|available.min(room));
    let page=crate::SCHEMA["definitions"]["Limits"]["const"]["defaultPageBytes"].as_u64()?;
    let traffic=value(&vm,"pswpout ").map(|out|out.saturating_add(value(&vm,"pswpin ").unwrap_or_default()).saturating_mul(page));
    let swap=memory("SwapTotal:").zip(memory("SwapFree:")).map(|(total,free)|total.saturating_sub(free));
    let mut cores=crate::profile::cpu_count().unwrap_or(1);
    if let Some((base,path))=cpu_group(&membership){
        let unified=base=="/sys/fs/cgroup";
        for dir in chain(&base,path){
            if cancelled(){return None;}
            let quota=if unified{read(&dir.join("cpu.max")).and_then(|text|{
                let mut row=text.split_whitespace();Some((row.next()?.parse::<u64>().ok()?,row.next()?.parse::<u64>().ok()?))
            })}else{number(&dir.join("cpu.cfs_quota_us")).zip(number(&dir.join("cpu.cfs_period_us")))};
            if let Some((quota,period))=quota.filter(|(_,period)|*period>0){cores=cores.min(quota.div_ceil(period).max(1));}
        }
    }
    let counters=Counters{available:Some(available),limit,swap,traffic,stall,open:files.map(|row|row.0),open_max:files.map(|row|row.1),..Default::default()};
    Some(Facts{physical,cores,load:crate::profile::load(),counters,platform:"linux"})
}
