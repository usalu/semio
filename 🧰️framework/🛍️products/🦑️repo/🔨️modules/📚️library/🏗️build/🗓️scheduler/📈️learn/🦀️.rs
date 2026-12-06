//! 📈️ Translates a measured host class into the scheduler's typed job estimate.
use serde_json::{json,Value};
use std::{io,path::Path,sync::LazyLock};

use semio_framework_capacity_estimates as host;

static POLICY:LazyLock<host::ClassPolicy>=LazyLock::new(||{
    let build:Value=serde_json::from_str(include_str!("../../🔣️policy.json")).expect("build policy");
    host::ClassPolicy::from_host(&build["hostCapacity"]).expect("checked host class policy")
});
static RULES:LazyLock<Value>=LazyLock::new(||{
    let limits:Value=serde_json::from_str(include_str!("../../🧱️job-limits/🧬️schema/🔣️.json")).expect("job limit schema");
    limits["definitions"]["Rules"]["const"].clone()
});

/// 📏️ The reservation learned for one scheduler class.
#[derive(Clone,Debug,Eq,PartialEq)]
pub struct JobEstimate{
    pub class:String,
    pub floor_megabytes:u64,
    pub learned_peak_megabytes:Option<u64>,
    pub limit_megabytes:u64,
}

impl JobEstimate{
    pub fn document(&self)->Value{
        let mut row=json!({"class":self.class,"floorMegabytes":self.floor_megabytes,"limitMegabytes":self.limit_megabytes});
        if let Some(peak)=self.learned_peak_megabytes {row["learnedPeakMegabytes"]=peak.into();}
        row
    }
}

pub fn from_history(class:&str,floor_megabytes:u64,history:Option<&[u8]>,now_ms:u64)->io::Result<JobEstimate>{
    let learned_peak_megabytes=history.and_then(host::history).and_then(|store|{
        let bound=POLICY.bound(class,&store,now_ms);
        (bound.source==host::Source::Measured).then_some(bound.megabytes)
    });
    let headroom=RULES["headroomBasisPoints"].as_u64().expect("job limit headroom");
    let minimum=RULES["minimumLimitMegabytes"].as_u64().expect("job limit minimum");
    let grown=learned_peak_megabytes.map_or(0,|peak|host::rounded_basis_points(peak,headroom));
    let limit_megabytes=floor_megabytes.max(minimum).max(grown);
    if class.is_empty() || limit_megabytes>host::MAX_SAFE {return Err(io::ErrorKind::InvalidInput.into());}
    Ok(JobEstimate {class:class.into(),floor_megabytes,learned_peak_megabytes,limit_megabytes})
}

pub fn from_directory(directory:&Path,class:&str,floor_megabytes:u64,now_ms:u64)->io::Result<JobEstimate>{
    let history=host::read_history(directory).ok();
    from_history(class,floor_megabytes,history.as_deref(),now_ms)
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
