//! 📋️ Presents the machine admission snapshot alongside its read-only publications.

use crate::{host_capacity,session_store::{self,number,rows,text},status_arguments::Mode};
use serde_json::{Value,json};
use std::path::Path;

#[path="📥️sections/🦀️.rs"]
mod sections;
#[path="💽️disk/🦀️.rs"]
mod disk;
#[path="📉️summary/🦀️.rs"]
mod summary;
use semio_framework_repo_sealed_status as sealed;
pub(super) use sealed::fill;

fn integer(value:&Value)->i64 { value.as_i64().unwrap_or_default() }
fn seconds(now:u64,from:&Value)->i64 { (((now as f64-number(from) as f64)/1000.)+0.5).floor() as i64 }
fn present(value:&Value,otherwise:&str)->Value { if value.is_null(){json!(otherwise)}else{value.clone()} }

pub(super) fn compact(observation:host_capacity::Observation,directory:&Path,now:u64,policy:&Value)->Value {
    let disk=disk::state(&host_capacity::warden_directory(directory),now).unwrap_or(Value::Null);
    let maximum_age=number(&policy["wait"]["sampleMaximumAgeMilliseconds"]);
    summary::project(&observation.snapshot,&disk,observation.warden.as_ref().unwrap_or(&Value::Null),now,maximum_age)
}

pub(super) fn charges(observation:host_capacity::Observation)->Option<Value>{
    let snapshot=observation.snapshot;
    let evaluation=snapshot.get("evaluation")?;
    Some(json!({
        "sampleAtMs":snapshot["host"]["atMs"],
        "headroomMegabytes":evaluation["headroomMegabytes"],
        "grantCharges":evaluation.get("grantCharges")?,
    }))
}

pub(super) fn model(observation:host_capacity::Observation,directory:&Path,workspace:&Path,policy:&Value,env:session_store::Environment<'_>,now:u64,mode:Mode,cancelled:&dyn Fn()->bool)->Option<Value> {
    let mut snapshot=observation.snapshot;
    let grants=rows(&snapshot["grants"]);
    let idle:Vec<_>=grants.iter().filter_map(|grant| {
        let mut idle=host_capacity::idle_report(policy,grant,now)?;
        let values=idle.as_object_mut()?;
        for field in ["id","pid","operation","reservedMegabytes","observedMegabytes"] {values.insert(field.into(),grant[field].clone());}
        values.insert("ageSeconds".into(),json!(seconds(now,&grant["admittedAtMs"])));
        values.insert("reclaimable".into(),json!(host_capacity::reclaim(policy,grant,now,true)==Some("idle")));
        Some(idle)
    }).collect();
    let sessions=sections::sessions(grants,rows(&snapshot["waiters"]),&session_store::registry(env),now,cancelled)?;
    let unit_waits=sections::unit_waits(directory,now,cancelled)?;
    let all=|name:&str|snapshot[name].as_array().cloned().unwrap_or_default();
    let queue=host_capacity::wait_reports(policy,&snapshot["host"],&all("grants"),&all("waiters"),&snapshot["evaluation"],now as f64);
    let deadlocks=host_capacity::wait_for_cycles(policy,&all("grants"),&all("waiters"),now);
    snapshot["queue"]=json!(queue);
    snapshot["deadlocks"]=json!(deadlocks);
    snapshot["idleGrants"]=json!(idle);
    snapshot["warden"]=observation.warden.unwrap_or(Value::Null);
    snapshot["disk"]=disk::state(&host_capacity::warden_directory(directory),now).unwrap_or(Value::Null);
    snapshot["sealed"]=sealed::state(workspace,cancelled)?;
    snapshot["sessions"]=json!(sessions);
    snapshot["unitWaits"]=json!(unit_waits);
    if let Some(estimates)=mode.estimate_store(|| sections::estimates(directory)){
        snapshot["estimates"]=estimates;
    }
    (!cancelled()).then_some(snapshot)
}

pub(super) fn lines(report:&Value,language:&str,now:u64,cancelled:&dyn Fn()->bool)->Option<Vec<String>> {
    let host=&report["host"];
    let evaluation=&report["evaluation"];
    let messages=&host_capacity::SCHEMA["definitions"]["Messages"]["const"][language];
    let say=|key:&str,row:Value|fill(&messages[key],&row);
    let grants=rows(&report["grants"]);
    let waiters=rows(&report["waiters"]);
    let mut lines=vec![say("status",json!({"available":host["availableMegabytes"],"total":host["totalMegabytes"],
        "floor":evaluation["floorMegabytes"],"spare":evaluation["headroomMegabytes"],"pressure":host["pressure"],
        "swap":present(&host["swapUsedMegabytes"],"n/a"),"load":present(&host["load"],"n/a"),"files":present(&host["openFiles"],"n/a"),
        "grants":grants.len(),"waiters":waiters.len()}))];
    if host["counters"]=="partial" {
        lines.push(say("countersPartial",json!({"platform":host["platform"],"reason":if language=="de"{"Probe fehlgeschlagen"}else{"probe failed"}})));
    }
    sections::warden_lines(&report["warden"],language,&mut lines);
    disk::lines(&report["disk"],language,now,&mut lines);
    if !report["sealed"].is_null(){lines.extend(sealed::lines(&report["sealed"],language,now));}
    let idle:std::collections::HashMap<_,_>=rows(&report["idleGrants"]).iter().map(|row|(text(&row["id"]),row)).collect();
    for grant in grants {
        if cancelled(){return None;}
        if let Some(foreign)=grant.get("foreign") {
            let relation=fill(&messages["foreignRelations"][text(&foreign["relation"])],&json!({"format":present(&foreign["format"],"none"),"current":host_capacity::SCHEMA["definitions"]["Protocol"]["const"]["grantFormat"]}));
            lines.push(say("grantForeign",json!({"id":grant["id"],"pid":if number(&grant["pid"])>0{grant["pid"].clone()}else{json!("?")},
                "reserved":grant["reservedMegabytes"],"seconds":seconds(now,&grant["admittedAtMs"]),"relation":relation,
                "basis":messages["foreignBases"][if foreign["declared"]==true{"declared"}else{"assumed"}]})));
            continue;
        }
        let status=idle.get(text(&grant["id"])).copied().unwrap_or(&Value::Null);
        let key=if status["reclaimable"]==true{"grantReclaimable"}else if status["kind"]=="orphaned"{"grantOrphaned"}else if !status.is_null(){"grantIdle"}
            else if grant.get("lentSinceMs").is_some(){"grantLent"}else if grant["quiet"]==true{"grantQuiet"}else{"grant"};
        let mut line=say(key,json!({"id":grant["id"],"operation":grant["operation"],"jobs":grant["jobs"],"cpu":grant["cpu"],
            "reserved":grant["reservedMegabytes"],"observed":present(&grant["observedMegabytes"],"n/a"),"pid":grant["pid"],
            "idle":(integer(&status["idleMilliseconds"])+500)/1000,"charged":status.get("chargedMegabytes").unwrap_or(&grant["reservedMegabytes"]),
            "seconds":seconds(now,grant.get("lentSinceMs").unwrap_or(&grant["admittedAtMs"]))}));
        if let Some(phase)=grant["phase"].as_str(){line.push_str(&format!(" [{phase}]"));}
        lines.push(line);
    }
    for waiter in waiters {
        if cancelled(){return None;}
        let request=&waiter["request"];
        let need=number(&request["fixedMegabytes"]).saturating_add(number(&request["minimumJobs"]).saturating_mul(number(&request["perJobMegabytes"])));
        lines.push(say(if waiter["upgrade"]==true{"waiterUpgrade"}else{"waiter"},json!({"id":request["id"],"operation":request["operation"],
            "jobs":request["preferredJobs"],"need":need,"pid":waiter["pid"],"seconds":seconds(now,&waiter["arrivedAtMs"])})));
    }
    for row in rows(&report["queue"]) {
        if cancelled(){return None;}
        lines.push(wait_line(row,messages,&say));
    }
    for cycle in rows(&report["deadlocks"]) {
        let ids:Vec<_>=rows(&cycle["blocked"]).iter().map(|grant|text(&grant["id"]).chars().take(6).collect::<String>()).collect();
        lines.push(say("deadlockCycle",json!({"waiter":cycle["waiter"],"parent":cycle["parent"],"seconds":(integer(&cycle["waitedMilliseconds"])+500)/1000,"need":cycle["needMegabytes"],
            "blocked":rows(&cycle["blocked"]).len(),"charged":cycle["blockedChargedMegabytes"],"observed":cycle["blockedObservedMegabytes"],"ids":ids.join(", ")})));
    }
    sections::wait_lines(rows(&report["unitWaits"]),language,now,&mut lines,cancelled)?;
    sections::session_lines(rows(&report["sessions"]),language,&mut lines);
    Some(lines)
}

/// 🗣️ One report of the queue as a line of the chosen language: the reason, the wait so far, what is short, when it starts and whom it is held back by.
/// @see ../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/⏳️eta/🟦️.ts (`describeHostWaitReportV1`)
fn wait_line(row:&Value,messages:&Value,say:&dyn Fn(&str,Value)->String)->String {
    let eta=if row["etaMilliseconds"].is_null(){say("etaUnknown",json!({"basis":messages["etaBases"][text(&row["basis"])]}))}
        else if integer(&row["etaMilliseconds"])==0{say("etaNow",json!({}))}
        else{say("etaIn",json!({"seconds":(integer(&row["etaMilliseconds"])+999)/1000,"label":row["releasedBy"].get("label").cloned().unwrap_or(json!("?")),"pid":row["releasedBy"].get("pid").cloned().unwrap_or(json!(0))}))};
    let blockers=rows(&row["blockers"]);
    let behind=if blockers.is_empty(){text(&messages["blockerHost"]).to_owned()}else{
        blockers.iter().map(|each|fill(&messages["blocker"],&json!({"label":each["label"],"state":messages["blockerStates"][text(&each["state"])],"jobs":each["jobs"],"megabytes":each["megabytes"]}))).collect::<Vec<_>>().join(", ")};
    say("waitReport",json!({"id":row["id"],"operation":row["operation"],"reason":messages["reasons"][text(&row["reason"])],"seconds":(integer(&row["waitedMilliseconds"])+500)/1000,
        "need":row["needMegabytes"],"short":row["shortMegabytes"],"eta":eta,"behind":behind}))
}
