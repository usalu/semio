//! 📡️ Turns the live platform counters into a read-only host-capacity observation.

use serde_json::{Value,json};

#[path="🐧️linux/🦀️.rs"]
#[cfg(target_os="linux")]
mod platform;
#[path="🍎️darwin/🦀️.rs"]
#[cfg(target_os="macos")]
mod platform;
#[path="🪟️windows/🦀️.rs"]
#[cfg(windows)]
mod platform;

pub(crate) const MIB:u64=1<<20;
type Probe<'a>=dyn Fn(&str,&[&str])->Option<String>+'a;

#[derive(Default)]
pub(crate) struct Counters {
    available:Option<u64>,compressed:Option<u64>,limit:Option<u64>,swap:Option<u64>,traffic:Option<u64>,
    pressure:Option<&'static str>,stall:Option<f64>,open:Option<u64>,open_max:Option<u64>,images:Option<u64>,partial:bool,
}

pub(crate) struct Facts { physical:u64,cores:u64,load:Option<f64>,counters:Counters,platform:&'static str }

const PRESSURE:[&str;3]=["normal","warn","critical"];

fn scale(bytes:Option<u64>)->Option<u64>{bytes.map(|bytes|bytes/MIB)}
fn round(value:f64)->f64{(value*100.+0.5).floor()/100.}

/// 🌡️ Measures the running host, using the platform counters and declaration from the same observation.
pub(crate) fn sample(policy:&Value, previous:&Value, total:Option<u64>, cores:Option<u64>, now:&dyn Fn()->u64, query:&Probe<'_>,cancelled:&dyn Fn()->bool)->Option<Value>{
    if cancelled(){return None;}
    let facts=platform::facts(query,cancelled)?;
    if cancelled(){return None;}
    Some(reduce(policy,facts,previous,total,cores,now()))
}

fn reduce(policy:&Value,facts:Facts,previous:&Value,total:Option<u64>,cores:Option<u64>,now:u64)->Value{
    let c=facts.counters;
    let physical=facts.physical/MIB;
    let total=physical.min(total.unwrap_or(physical)).min(scale(c.limit).unwrap_or(physical));
    let pressure_total=physical.min(scale(c.limit).unwrap_or(physical));
    let share=scale(c.available).unwrap_or(pressure_total)as f64*10_000./pressure_total as f64;
    let squeeze=c.compressed.unwrap_or(0)as f64*10_000./(physical as f64*MIB as f64);
    let limits=&policy["pressure"];
    let level=|name:&str|limits[name].as_f64().unwrap_or_default();
    let from_available=if share<level("availableCriticalBasisPoints"){2}else if share<level("availableWarnBasisPoints"){1}else{0};
    let from_stall=c.stall.map(|stall|if stall>=level("psiCriticalPercent"){2}else if stall>=level("psiWarnPercent"){1}else{0});
    let from_compressed=if share>=level("availableWarnBasisPoints"){0}else if squeeze>=level("compressedCriticalBasisPoints"){2}else if squeeze>=level("compressedWarnBasisPoints"){1}else{0};
    let probed=c.pressure.and_then(|pressure|PRESSURE.iter().position(|&word|word==pressure)).or(from_stall).unwrap_or_default();
    let traffic=scale(c.traffic);
    let rate=previous["host"]["atMs"].as_u64().zip(previous["swappedOutMegabytes"].as_u64()).zip(traffic)
        .and_then(|((last,counter),current)|now.checked_sub(last).filter(|time|*time>0).map(|time|round((current as f64-counter as f64)*1000./time as f64).max(0.)));
    let worst=probed.max(from_available).max(from_compressed);
    let reclaimable=policy["memory"]["compressedReclaimBasisPoints"].as_u64().zip(scale(c.compressed)).filter(|_|worst==0).map_or(0,|(basis,compressed)|compressed*basis/10_000);
    let available=total.min(scale(c.available).unwrap_or(total)+reclaimable);
    let mut host=json!({"version":1,"atMs":now,"platform":facts.platform,"cores":facts.cores.min(cores.unwrap_or(facts.cores)),
        "totalMegabytes":total,"availableMegabytes":available,"pressure":PRESSURE[worst],
        "swapUsedMegabytes":scale(c.swap),"swapOutMegabytesPerSecond":rate,"load":facts.load.map(round),"openFiles":c.open,
        "openFilesMaximum":c.open_max,"attachedImages":c.images});
    if let Some(compressed)=scale(c.compressed){host["compressedMegabytes"]=json!(compressed);}
    if c.partial{host["counters"]=json!("partial");}
    host
}
