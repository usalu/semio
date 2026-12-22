//! 📡️ Turns the live platform counters into a read-only host-capacity observation.

pub use serde_json::Value;
use serde_json::json;


#[path="../🪞️profile/🦀️.rs"]
pub mod profile;

pub use semio_framework_capacity_schema::{contract as schema_contract,without_annotations,DOCUMENT as SCHEMA,SOURCE as SCHEMA_SOURCE};

/// 🌡 A fresh observation and the cumulative counter needed for its next swap-rate measurement.
pub struct Sample {
    pub host: Value,
    pub swapped_out_megabytes: Option<u64>,
}

impl Sample {
    /// 🗂 Preserves the host timestamp and counter together for the next observation.
    pub fn into_record(self) -> Value {
        json!({"host": self.host, "swappedOutMegabytes": self.swapped_out_megabytes})
    }
}

#[cfg(all(test,not(target_os="linux")))]
#[path="🐧️linux/🧱️memory/🦀️.rs"]
mod linux_memory_tests;

#[cfg(all(test,not(target_os="linux")))]
#[path="🐧️linux/🎛️controllers/🦀️.rs"]
mod linux_controller_tests;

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
pub type Probe<'a>=dyn Fn(&str,&[&str])->Option<String>+'a;

#[derive(Default)]
pub(crate) struct Counters {
    available:Option<u64>,compressed:Option<u64>,limit:Option<u64>,swap:Option<u64>,traffic:Option<u64>,
    pressure:Option<&'static str>,stall:Option<f64>,open:Option<u64>,open_max:Option<u64>,images:Option<u64>,partial:bool,
}

pub(crate) struct Facts { physical:u64,cores:u64,load:Option<f64>,counters:Counters,platform:&'static str }

const PRESSURE:[&str;3]=["normal","warn","critical"];

fn scale(bytes:Option<u64>)->Option<u64>{bytes.map(|bytes|bytes/MIB)}
fn round(value:f64)->f64{(value*100.+0.5).floor()/100.}

/// 🔁️ The previous swap-out counter and the time it was read: the baseline of the swap-out rate, the twin of `previous` in the TypeScript warden sampler.
/// @see ../🛡️warden/🔁️loop/🟦️.ts
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct SwapBaseline { pub at_ms:Option<u64>, pub swapped_out_megabytes:Option<u64> }

impl SwapBaseline {
    /// 📼️ Reads the baseline of a recorded sample (`host.atMs`, `swappedOutMegabytes`); a record without them yields no rate.
    pub fn from_record(record:&Value)->Self{
        Self { at_ms:record["host"]["atMs"].as_u64(), swapped_out_megabytes:record["swappedOutMegabytes"].as_u64() }
    }
}

/// 🌡️ Measures the running host, using the platform counters and declaration from the same observation.
pub fn sample(policy:&Value, previous:SwapBaseline, total:Option<u64>, cores:Option<u64>, now:&dyn Fn()->u64, query:&Probe<'_>,cancelled:&dyn Fn()->bool)->Option<Sample>{
    if cancelled(){return None;}
    let facts=platform::facts(query,cancelled)?;
    if cancelled(){return None;}
    let available=facts.counters.available?;
    let swapped_out_megabytes=scale(facts.counters.traffic);
    let host=reduce(policy,facts,available,previous,total,cores,now());
    Some(Sample { host, swapped_out_megabytes })
}

fn reduce(policy:&Value,facts:Facts,available_bytes:u64,previous:SwapBaseline,total:Option<u64>,cores:Option<u64>,now:u64)->Value{
    let c=facts.counters;
    let physical=facts.physical/MIB;
    let total=physical.min(total.unwrap_or(physical)).min(scale(c.limit).unwrap_or(physical));
    let pressure_total=physical.min(scale(c.limit).unwrap_or(physical));
    let share=(available_bytes/MIB)as f64*10_000./pressure_total as f64;
    let squeeze=c.compressed.unwrap_or(0)as f64*10_000./(physical as f64*MIB as f64);
    let limits=&policy["pressure"];
    let level=|name:&str|limits[name].as_f64().unwrap_or_default();
    let from_available=if share<level("availableCriticalBasisPoints"){2}else if share<level("availableWarnBasisPoints"){1}else{0};
    let from_stall=c.stall.map(|stall|if stall>=level("psiCriticalPercent"){2}else if stall>=level("psiWarnPercent"){1}else{0});
    let beyond=|value:f64,warn:&str,critical:&str|match(limits[warn].as_f64(),limits[critical].as_f64()){(Some(warn),Some(critical)) if share<level("availableWarnBasisPoints")=>if value>=critical{2}else if value>=warn{1}else{0},_=>0};
    let swapped=c.swap.unwrap_or(0)as f64*10_000./(physical as f64*MIB as f64);
    let from_swap=beyond(swapped,"swapWarnBasisPoints","swapCriticalBasisPoints");
    let from_backing=beyond(squeeze+swapped,"backingWarnBasisPoints","backingCriticalBasisPoints");
    let from_compressed=if share>=level("availableWarnBasisPoints"){0}else if squeeze>=level("compressedCriticalBasisPoints"){2}else if squeeze>=level("compressedWarnBasisPoints"){1}else{0};
    let probed=c.pressure.and_then(|pressure|PRESSURE.iter().position(|&word|word==pressure)).or(from_stall).unwrap_or_default();
    let traffic=scale(c.traffic);
    let rate=previous.at_ms.zip(previous.swapped_out_megabytes).zip(traffic)
        .and_then(|((last,counter),current)|now.checked_sub(last).filter(|time|*time>0).map(|time|round((current as f64-counter as f64)*1000./time as f64).max(0.)));
    let worst=probed.max(from_available).max(from_compressed).max(from_swap).max(from_backing);
    let reclaimable=policy["memory"]["compressedReclaimBasisPoints"].as_u64().zip(scale(c.compressed)).filter(|_|worst==0&&facts.platform!="darwin").map_or(0,|(basis,compressed)|compressed*basis/10_000);
    let available=total.min((available_bytes/MIB).saturating_add(reclaimable));
    let mut host=json!({"version":1,"atMs":now,"platform":facts.platform,"cores":facts.cores.min(cores.unwrap_or(facts.cores)),
        "totalMegabytes":total,"availableMegabytes":available,"pressure":PRESSURE[worst],
        "swapUsedMegabytes":scale(c.swap),"swapOutMegabytesPerSecond":rate,"load":facts.load.map(round),"openFiles":c.open,
        "openFilesMaximum":c.open_max,"attachedImages":c.images});
    if let Some(compressed)=scale(c.compressed){host["compressedMegabytes"]=json!(compressed);}
    if c.partial{host["counters"]=json!("partial");}
    host
}

#[cfg(test)]
#[path="../🧪️tests/📡️sampling/🦀️.rs"]
mod sample_tests;
