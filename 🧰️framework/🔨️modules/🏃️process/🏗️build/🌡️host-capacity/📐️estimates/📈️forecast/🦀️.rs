//! 📈️ Forecasts current Cargo demand from the checked, decayed sample lineage.
use super::{UNIT,Value,integer,protocol,sample_weight};

const BASIS_POINTS:u64=10_000;
const EXPECTED_MAXIMUM_MILLISECONDS:u64=86_400_000;

/// 🧮️ Supplies the existing request ratio/ramp inputs and whether the exact class has measured peaks.
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct Forecast {
    pub ratio_basis_points:u64,
    pub ramp_milliseconds:u64,
    pub measured:bool,
    /// ⏱️ How long a run of the class is expected to take (the decayed quantile of the recorded active times plus the margin), once the class has the minimum samples.
    pub expected_milliseconds:Option<u64>,
}

struct Policy {
    half_life:u64,
    quantile:u64,
    margin:u64,
    minimum_samples:u64,
    minimum_ratio:u64,
    maximum_ratio:u64,
    minimum_ramp:u64,
    default_ramp:u64,
    maximum_ramp:u64,
    stale_trust:u64,
}

impl Policy {
    fn from_host(policy:&Value)->Option<Self>{
        let rules=&policy["estimates"];
        let number=|field|integer(&rules[field]);
        Some(Self{
            half_life:number("halfLifeMilliseconds").filter(|value|*value>0)?,
            quantile:number("quantileBasisPoints").filter(|value|(1..=BASIS_POINTS).contains(value))?,
            margin:number("marginBasisPoints")?,
            minimum_samples:number("minimumSamples").filter(|value|*value>0)?,
            minimum_ratio:number("minimumRatioBasisPoints")?,
            maximum_ratio:number("maximumRatioBasisPoints")?,
            minimum_ramp:integer(&policy["memory"]["rampMilliseconds"])?,
            default_ramp:number("defaultRampMilliseconds")?,
            maximum_ramp:number("maximumRampMilliseconds")?,
            stale_trust:rules.get("staleTrustBasisPoints").map_or(Some(0),integer)?,
        })
    }

    fn margin(&self,value:u64)->u64{
        round(value as f64*(BASIS_POINTS as f64+self.margin as f64)/BASIS_POINTS as f64)
    }
}

struct Sample {
    at:u64,
    ratio:u64,
    near_peak:u64,
    active:u64,
    weight:u64,
    measured:bool,
}

impl Sample {
    fn observed(row:&Value,now:u64,half_life:u64)->Option<Self>{
        let at=integer(&row["atMs"])?;
        let near_peak=row.get("peakAtMilliseconds").map_or_else(||integer(&row["activeMilliseconds"]),integer)?;
        Some(Self{at,ratio:integer(&row["ratioBasisPoints"])?,near_peak,active:integer(&row["activeMilliseconds"])?,weight:sample_weight(at,now,half_life),
            measured:integer(&row["peakMegabytes"]).is_some()})
    }
}

fn round(value:f64)->u64{(value+0.5).floor() as u64}

fn discard_spike(samples:&mut Vec<Sample>,factor:u64){
    let mut ranked=samples.iter().enumerate().filter(|(_,sample)|sample.weight>0).collect::<Vec<_>>();
    ranked.sort_unstable_by_key(|(_,sample)|std::cmp::Reverse((sample.ratio,sample.at)));
    if let [(index,top),(_,next),..]=ranked.as_slice(){
        if u128::from(top.ratio)*u128::from(BASIS_POINTS)>u128::from(next.ratio)*u128::from(factor){
            let removed=*index;
            samples.remove(removed);
        }
    }
}

fn select(samples:&mut [Sample],total:u64,quantile:u64,value:impl Fn(&Sample)->u64)->u64{
    let target=(u128::from(total)*u128::from(quantile)).div_ceil(u128::from(BASIS_POINTS)) as u64;
    samples.sort_unstable_by_key(|sample|(value(sample),sample.at));
    let mut cumulative=0;
    for sample in samples{
        cumulative+=sample.weight;
        if cumulative>=target{return value(sample);}
    }
    unreachable!("quantile from positive decayed samples")
}

fn class_samples<'a>(store:&'a Value,key:&str)->&'a [Value]{
    store["classes"][key]["samples"].as_array().map(Vec::as_slice).unwrap_or_default()
}

/// 🧭️ Uses checked policy and history to forecast a request along its general-to-specific class lineage.
pub fn forecast(policy:&Value,history:&Value,lineage:&[String],now_ms:u64)->Option<Forecast>{
    let rules=Policy::from_host(policy)?;
    let spike=protocol("outlierBasisPoints").as_u64()?;
    let (mut ratio,mut ramp)=(BASIS_POINTS,rules.default_ramp);
    let mut measured=false;
    let mut expected=None;
    for key in lineage{
        let mut samples=class_samples(history,key).iter().map(|row|Sample::observed(row,now_ms,rules.half_life)).collect::<Option<Vec<_>>>()?;
        let measured_weight=samples.iter().filter(|sample|sample.measured).map(|sample|sample.weight).sum::<u64>();
        measured=measured_weight>=rules.minimum_samples.saturating_mul(UNIT);
        discard_spike(&mut samples,spike);
        let total=samples.iter().map(|sample|sample.weight).sum::<u64>();
        ratio=ratio.min(BASIS_POINTS);
        ramp=ramp.min(rules.default_ramp);
        if total==0{continue;}
        let peak=rules.margin(select(&mut samples,total,rules.quantile,|sample|sample.ratio));
        let late=rules.margin(select(&mut samples,total,rules.quantile,|sample|sample.near_peak));
        let minimum=rules.minimum_samples as f64;
        let decayed=(total as f64/UNIT as f64/minimum).min(1.0);
        let trust=if peak<ratio{
            decayed.max((samples.len() as f64/minimum).min(1.0)*rules.stale_trust as f64/BASIS_POINTS as f64)
        }else{decayed};
        ratio=round(trust*peak as f64+(1.0-trust)*ratio as f64);
        ramp=round(trust*late as f64+(1.0-trust)*ramp as f64);
        if total as f64/UNIT as f64>=minimum{expected=Some(rules.margin(select(&mut samples,total,rules.quantile,|sample|sample.active)).min(EXPECTED_MAXIMUM_MILLISECONDS));}
    }
    Some(Forecast{ratio_basis_points:ratio.min(rules.maximum_ratio).max(rules.minimum_ratio),
        ramp_milliseconds:ramp.min(rules.maximum_ramp).max(rules.minimum_ramp),measured,expected_milliseconds:expected})
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
