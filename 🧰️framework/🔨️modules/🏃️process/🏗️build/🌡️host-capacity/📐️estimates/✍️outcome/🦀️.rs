//! 📬️ Applies a settled capacity owner's bounded evidence to the shared estimate history.
use semio_framework_capacity_schema::OwnedJsonSchemaValidator;
use serde_json::{json, Map, Value};
use std::sync::LazyLock;

mod footprint;
mod store;
pub use footprint::trees;
pub use store::update;

static SCHEMA: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    OwnedJsonSchemaValidator::compile(include_str!("🧬️schema/🔣️.json")).expect("capacity outcome schema")
});

fn integer(row: &Value, key: &str) -> u64 { row[key].as_u64().unwrap_or_default() }

struct Sample {
    peak: u64,
    default: u64,
    active: u64,
    near: u64,
    time: u64,
    keep_peak: bool,
}

fn append(classes: &mut Map<String, Value>, key: &str, sample: Sample, limit: u64) {
    let high = u128::from(sample.peak) * 10_000;
    let default = u128::from(sample.default);
    let ratio = ((high + default / 2) / default).max(1);
    let Ok(ratio) = u64::try_from(ratio) else { return };
    let mut row = json!({"atMs":sample.time,"ratioBasisPoints":ratio,"activeMilliseconds":sample.active,
        "peakAtMilliseconds":sample.near.min(sample.active)});
    if sample.keep_peak { row["peakMegabytes"] = sample.peak.max(1).into(); }
    let rows = classes.entry(key.to_owned()).or_insert_with(|| json!({"samples":[]}))["samples"]
        .as_array_mut().expect("validated estimate rows");
    rows.push(row);
    rows.sort_by_key(|row| (std::cmp::Reverse(integer(row,"atMs")),integer(row,"ratioBasisPoints"),
        integer(row,"activeMilliseconds"),row["peakAtMilliseconds"].as_u64().unwrap_or_else(||integer(row,"activeMilliseconds"))));
    rows.truncate(limit as usize);
}

fn newest(row: &Value) -> u64 {
    row["samples"].as_array().expect("validated estimate rows").iter().map(|row|integer(row,"atMs")).max().unwrap_or_default()
}

struct Phase<'a> {
    name: &'a str,
    start: u64,
    active: u64,
    peak: u64,
    near: u64,
}

fn rebuilt(phases: &[Phase<'_>], at: u64) -> u64 {
    phases.iter().filter(|row|row.name=="rebuild").map(|row|at.saturating_sub(row.start).min(row.active)).sum()
}

fn strongest<'a>(phases: &'a [Phase<'a>], name: &str) -> Option<&'a Phase<'a>> {
    phases.iter().enumerate().filter(|(index,row)| row.name==name && row.peak>0 &&
        !(name=="plan" && index.checked_sub(1).is_some_and(|before|phases[before].name=="rebuild")))
        .min_by_key(|(_, row)|(std::cmp::Reverse(row.peak),row.start)).map(|(_, row)|row)
}

/// ✍️ Returns changed class history from a closed, eligible event, or no write for unlearnable outcomes.
pub fn record(policy: &Value, history: &Value, event: &Value) -> Option<Value> {
    SCHEMA.validate_json(&event.to_string()).ok()?;
    let measured = integer(event,"peakMegabytes");
    let need = integer(event,"needMegabytes");
    if (event["pressured"]==true && event["overran"]!=true) || (event["status"]!="ok" && event["limited"]!=true && need<=measured) { return None; }
    let peak = measured.max(need);
    if peak==0 { return None; }
    let operation=event["operation"].as_str()?;
    let lineage=event.get("lineage").and_then(Value::as_array);
    if let Some(names)=lineage {
        if operation!="cargo" || names.first()?.as_str()!=Some(operation) || event["status"]!="ok"
            || event.get("phases").is_some() || event.get("needMegabytes").is_some() { return None; }
        for pair in names.windows(2) {
            let suffix=pair[1].as_str()?.strip_prefix(pair[0].as_str()?)?.strip_prefix(':')?;
            if suffix.is_empty() {return None;}
        }
    }
    let rules=&policy["estimates"];
    let limit=integer(rules,"maximumSamples");
    let class_limit=integer(rules,"maximumClasses");
    let reference=integer(rules,"phaseReferenceMegabytes");
    if limit==0 || class_limit==0 || reference==0 { return None; }
    let mut classes=history["classes"].as_object()?.clone();
    let ceiling=integer(event,"ceilingMegabytes");
    let rebuild_ceiling=integer(event,"rebuildCeilingMegabytes").min(ceiling);
    let time=integer(event,"endedAtMs");
    let default=integer(event,"defaultMegabytes");
    let active=integer(event,"activeMilliseconds");
    let mut add=|name:&str,peak,default,active,near,keep_peak|append(&mut classes,name,Sample{peak,default,active,near,time,keep_peak},limit);
    let phases:Vec<_>=event["phases"].as_array().into_iter().flatten().map(|row|{
        let name=row["phase"].as_str().expect("closed phase");
        Phase {name,start:integer(row,"startMilliseconds"),active:integer(row,"activeMilliseconds"),
            peak:integer(row,"peakMegabytes").min(if name=="rebuild"{rebuild_ceiling}else{ceiling}),
            near:integer(row,"peakAtMilliseconds")}
    }).collect();
    if phases.is_empty() || need>measured {
        let mut sample=|name:&str|add(name,peak.min(ceiling),default,active,integer(event,"peakAtMilliseconds"),true);
        if let Some(names)=lineage {
            for key in names {sample(key.as_str()?);}
        } else {sample(operation);}
    }
    if !phases.is_empty() {
        let own=active.saturating_sub(rebuilt(&phases,active));
        let near=|phase:&Phase<'_>|phase.near.saturating_sub(rebuilt(&phases,phase.near));
        if need<=measured {
            if let Some(run)=strongest(&phases,"execution").or_else(||strongest(&phases,"plan")) {
                add(operation,run.peak,default,own,near(run),true);
            }
        }
        for (phase,class) in [("assembly","phase:assembly"),("plan","phase:plan")] {
            if let Some(row)=strongest(&phases,phase) {
                add(class,row.peak,reference,row.active.max(near(row)),near(row),false);
            }
        }
        if let Some(row)=strongest(&phases,"rebuild") {
            add("phase:rebuild",row.peak,reference,row.active,row.near.saturating_sub(row.start),false);
        }
    }
    if history["classes"].as_object()==Some(&classes) { return None; }
    let mut ordered:Vec<_>=classes.into_iter().collect();
    ordered.sort_by(|(left_key,left),(right_key,right)| newest(right).cmp(&newest(left))
        .then_with(||left_key.encode_utf16().cmp(right_key.encode_utf16())));
    ordered.truncate(class_limit as usize);
    Some(json!({"version":1,"classes":ordered.into_iter().collect::<Map<_,_>>()}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neutral_outcomes() {
        let vectors:Value=serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        let policy=json!({"estimates":{"maximumSamples":16,"maximumClasses":20,"phaseReferenceMegabytes":1024}});
        for row in vectors.as_array().unwrap() {
            let history=json!({"version":1,"classes":{}});
            let actual=record(&policy,&history,&row["event"]).unwrap_or(history);
            for (name,class) in actual["classes"].as_object().unwrap() {
                assert_eq!(class["samples"],row["samples"][name],"{}",row["name"]);
            }
            assert_eq!(actual["classes"].as_object().unwrap().len(),row["samples"].as_object().unwrap().len(),"{}",row["name"]);
        }
    }
}
