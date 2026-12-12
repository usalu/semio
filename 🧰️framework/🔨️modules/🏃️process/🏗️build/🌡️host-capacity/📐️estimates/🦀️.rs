//! 📐️ Evaluates absolute class peaks using the authored host-capacity history contract.
use semio_framework_capacity_schema::{Definition,DOCUMENT,OwnedJsonSchemaValidator};
use serde_json::json;
pub use serde_json::Value;
use std::io::{self,Read};
use std::path::Path;

#[path = "📈️forecast/🦀️.rs"]
mod forecast;
pub use forecast::{Forecast,forecast};

#[path="✍️outcome/🦀️.rs"]
pub mod outcome;

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Source{Measured,Declared,Fallback}

pub struct Bound {pub megabytes:u64,pub source:Source}

struct Ceiling{pattern:OwnedJsonSchemaValidator,megabytes:u64}

pub struct ClassPolicy{
    half_life:u64,
    quantile:u64,
    margin:u64,
    minimum_samples:u64,
    fallback:u64,
    ceilings:Vec<Ceiling>,
}

const UNIT:u64=1_000_000;
pub const MAX_SAFE:u64=9_007_199_254_740_991;

fn integer(value:&Value)->Option<u64>{
    value.as_u64().filter(|value|*value<=MAX_SAFE).or_else(||value.as_f64()
        .filter(|value|value.fract()==0.0 && (0.0..=MAX_SAFE as f64).contains(value)).map(|value|value as u64))
}

impl ClassPolicy{
    pub fn from_host(policy:&Value)->Option<Self>{
        let rules=&policy["estimates"];
        let ceilings=policy["classCeilings"].as_array()?.iter().map(|row|{
            let pattern=OwnedJsonSchemaValidator::compile(&json!({"type":"string","pattern":row["pattern"].as_str()?}).to_string()).ok()?;
            Some(Ceiling{pattern,megabytes:integer(&row["megabytes"])?})
        }).collect::<Option<_>>()?;
        Some(Self {half_life:integer(&rules["halfLifeMilliseconds"]).filter(|value|*value>0)?,
            quantile:integer(&rules["quantileBasisPoints"])?,margin:integer(&rules["marginBasisPoints"])?,
            minimum_samples:integer(&rules["minimumSamples"])?,fallback:integer(&rules["fallbackCeilingMegabytes"])?,ceilings})
    }

    /// 📏️ Resolves only the authored class ceiling before applying a newly measured peak.
    pub fn declared(&self,class:&str)->Option<u64>{
        let name=json!(class).to_string();
        self.ceilings.iter().filter(|row|row.pattern.validate_json(&name).is_ok()).map(|row|row.megabytes).min()
    }

    pub fn bound(&self,class:&str,history:&Value,now:u64)->Bound{
        let declared=self.declared(class);
        match self.measured(history,class,now) {
            Some(peak)=>Bound {megabytes:peak.min(declared.unwrap_or(peak)),source:Source::Measured},
            None=>match declared{
                Some(megabytes)=>Bound{megabytes,source:Source::Declared},
                None=>Bound{megabytes:self.fallback,source:Source::Fallback},
            },
        }
    }

    /// 📏️ The decayed quantile of the absolute peaks of the exact class's own runs plus the margin, once the minimum samples back it.
    pub fn measured(&self,history:&Value,class:&str,now:u64)->Option<u64>{
        let values=history["classes"][class]["samples"].as_array()?;
        let mut peaks:Vec<_>=values.iter().filter_map(|row|{
            let peak=integer(&row["peakMegabytes"])?;
            let at=integer(&row["atMs"])?;
            let weight=sample_weight(at,now,self.half_life);
            Some((peak,at,weight))
        }).collect();
        let total=peaks.iter().map(|row|row.2).sum::<u64>();
        if peaks.is_empty() || total<self.minimum_samples.saturating_mul(UNIT) {return None;}
        peaks.sort_unstable_by_key(|row|(row.0,row.1));
        let target=(u128::from(total)*u128::from(self.quantile)).div_ceil(10_000);
        let mut cumulative=0u128;
        let peak=peaks.iter().find(|row|{cumulative+=u128::from(row.2);cumulative>=target})?.0;
        Some(rounded_basis_points(peak,10_000+self.margin))
    }
}

fn sample_weight(at:u64,now:u64,half_life:u64)->u64{
    let periods=now.saturating_sub(at) as f64/half_life as f64;
    (UNIT as f64*2_f64.powf(-periods)+0.5).floor() as u64
}

pub fn rounded_basis_points(value:u64,ratio:u64)->u64 {
    ((u128::from(value)*u128::from(ratio)+5000)/10_000).min(u128::from(u64::MAX)) as u64
}

fn protocol(name:&str)->&'static Value {&DOCUMENT["definitions"]["Protocol"]["const"][name]}

pub fn history(bytes:&[u8])->Option<Value>{
    if bytes.len() as u64>protocol("maximumEstimateBytes").as_u64()? {return None;}
    let document=std::str::from_utf8(bytes).ok()?;
    let control=semio_framework_schema_validator::ValidationControl::new(protocol("maximumEstimateBytes").as_u64()? as usize);
    Definition::EstimateStore.validator().validate_json_with_control(document,&control).ok()?;
    let value:Value=serde_json::from_slice(bytes).ok()?;
    (value["measure"]==DOCUMENT["definitions"]["Observers"]["const"]["measure"]).then_some(value)
}

pub fn read_history(directory:&Path)->io::Result<Vec<u8>>{
    let path=directory.join(protocol("estimatesFile").as_str().expect("estimate history filename"));
    let maximum=protocol("maximumEstimateBytes").as_u64().expect("estimate history bound");
    let metadata=path.symlink_metadata()?;
    if !metadata.is_file() || metadata.len()>maximum {return Err(io::ErrorKind::InvalidData.into());}
    let mut options=std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]{
        use std::os::unix::fs::OpenOptionsExt;
        #[cfg(target_os="macos")]
        const FLAGS:i32=0x0100|0x0004;
        #[cfg(all(target_os="linux",target_arch="aarch64"))]
        const FLAGS:i32=0x8000|0x0800;
        #[cfg(not(any(target_os="macos",all(target_os="linux",target_arch="aarch64"))))]
        const FLAGS:i32=0x20000|0x0800;
        options.custom_flags(FLAGS);
    }
    #[cfg(windows)] {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x0020_0000);
    }
    let file=options.open(&path)?;
    if !file.metadata()?.is_file() {return Err(io::ErrorKind::InvalidData.into());}
    let mut bytes=Vec::new();
    file.take(maximum+1).read_to_end(&mut bytes)?;
    if bytes.len() as u64>maximum {return Err(io::ErrorKind::InvalidData.into());}
    Ok(bytes)
}
