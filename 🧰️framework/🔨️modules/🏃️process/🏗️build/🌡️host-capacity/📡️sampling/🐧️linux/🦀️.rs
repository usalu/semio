//! 🐧️ Observes Linux procfs and the memory and CPU cgroup hierarchy.

use super::{Counters,Facts,Probe};
use std::{io::Read,path::{Path,PathBuf}};

fn read(path:&Path)->Option<String>{
    let mut text=String::new();
    std::fs::File::open(path).ok()?.take(1<<20).read_to_string(&mut text).ok()?;
    Some(text)
}
fn proc(path:&str)->Option<String>{read(Path::new(path))}
fn value(text:&str,name:&str)->Option<u64>{text.lines().find_map(|line|line.strip_prefix(name))?.split_whitespace().next()?.parse().ok()}

fn group<'a>(membership:&'a str,controller:&str)->Option<(String,&'a str)>{
    membership.lines().filter_map(|line|{
        let mut fields=line.splitn(3,':');
        let number=fields.next()?;
        let devices=fields.next()?;
        let path=fields.next()?;
        if controller.is_empty()&&number=="0"&&devices.is_empty(){Some(("/sys/fs/cgroup".into(),path))}
        else if devices.split(',').any(|device|device==controller){Some((format!("/sys/fs/cgroup/{}",if controller=="memory"{"memory"}else{devices}),path))}else{None}
    }).next()
}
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
    let limit=chain(base,path).into_iter().map_while(|dir|(!cancelled()).then_some(dir)).filter_map(|dir|{
        let max=number(&dir.join(maximum)).filter(|&value|value<1<<62)?;
        Some((max,number(&dir.join(current))))
    }).min_by_key(|&(maximum,current)|i128::from(maximum)-i128::from(current.unwrap_or_default()));
    let physical=memory("MemTotal:")?;
    let available=memory("MemAvailable:").map(|available|limit.and_then(|(max,used)|used.map(|used|available.min(max.saturating_sub(used)))).unwrap_or(available));
    let page=super::super::SCHEMA["definitions"]["Limits"]["const"]["defaultPageBytes"].as_u64()?;
    let traffic=value(&vm,"pswpout ").map(|out|out.saturating_add(value(&vm,"pswpin ").unwrap_or_default()).saturating_mul(page));
    let swap=memory("SwapTotal:").zip(memory("SwapFree:")).map(|(total,free)|total.saturating_sub(free));
    let mut cores=crate::repo_cli::host_profile::cpu_count().unwrap_or(1);
    if let Some((base,path))=v2.or_else(||group(&membership,"cpu")){
        let unified=base=="/sys/fs/cgroup";
        for dir in chain(&base,path){
            if cancelled(){return None;}
            let quota=if unified{read(&dir.join("cpu.max")).and_then(|text|{
                let mut row=text.split_whitespace();Some((row.next()?.parse::<u64>().ok()?,row.next()?.parse::<u64>().ok()?))
            })}else{number(&dir.join("cpu.cfs_quota_us")).zip(number(&dir.join("cpu.cfs_period_us")))};
            if let Some((quota,period))=quota.filter(|(_,period)|*period>0){cores=cores.min(quota.div_ceil(period).max(1));}
        }
    }
    let counters=Counters{available,limit:limit.map(|row|row.0),swap,traffic,stall,open:files.map(|row|row.0),open_max:files.map(|row|row.1),..Default::default()};
    Some(Facts{physical,cores,load:crate::repo_cli::host_profile::load(),counters,platform:"linux"})
}
