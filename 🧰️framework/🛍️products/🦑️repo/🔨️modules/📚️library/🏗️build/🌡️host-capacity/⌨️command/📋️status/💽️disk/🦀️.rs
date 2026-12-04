//! 💽️ Reads and presents the disk warden's current watermark publication.

use super::{fill,number,rows,seconds,text};
use crate::repo_cli::{lease_status::snapshot,session_store};
use serde_json::{Value,json};
use std::{path::Path,sync::LazyLock};

static SCHEMA:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("../../../🧹️disk-watermark/🧬️schema/🔣️.json")).unwrap());
static POLICY:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("../../../🧹️disk-watermark/🔣️.json")).unwrap());

pub(super) fn state(directory:&Path,now:u64)->Option<Value> {
    let rules=&POLICY["state"];
    snapshot::document(&directory.join(text(&rules["file"]))).filter(|row|session_store::validates(row,&SCHEMA["$defs"]["State"],&SCHEMA)
        &&now.saturating_sub(number(&row["atMs"]))<=number(&rules["staleMilliseconds"]))
}

fn fmt_bytes(value:&Value)->String {
    let mut bytes=value.as_f64().unwrap_or_default().max(0.);
    let units=["B","KiB","MiB","GiB","TiB"];
    let mut unit=0;
    while bytes>=1024.&&unit<units.len()-1 {bytes/=1024.;unit+=1;}
    let value=if unit==0{bytes.round()}else{(bytes*100.).round()/100.};
    format!("{value} {}",units[unit])
}

pub(super) fn lines(state:&Value,language:&str,now:u64,lines:&mut Vec<String>) {
    let catalog=&SCHEMA["$defs"]["Messages"]["const"]["messages"];
    let word=|name:&str|text(&catalog[name][language]);
    let say=|name:&str,values:Value|fill(&catalog[name][language],&values);
    let level=|row:&Value|word(&format!("level.{}",text(&row["level"])));
    if state.is_null(){lines.push(word("statusAbsent").into());return;}
    if state["enabled"]==false{lines.push(word("statusDisabled").into());return;}
    let disk=&state["volume"];
    let marks=&state["thresholds"];
    let gc=&state["gc"];
    if !disk.is_null()&&!marks.is_null(){
        lines.push(say("status",json!({"free":fmt_bytes(&disk["freeBytes"]),"total":fmt_bytes(&disk["totalBytes"]),"partition":disk["partition"],
            "soft":fmt_bytes(&marks["softBytes"]),"hard":fmt_bytes(&marks["hardBytes"]),"target":fmt_bytes(&marks["targetBytes"]),
            "level":level(state),"state":word(&format!("gc.{}",text(&gc["state"]))),"mode":state["mode"]})));
    }
    if gc.get("level").is_some() {
        let ago=|key:&str|gc.get(key).map(|from|seconds(now,from).max(0)).unwrap_or_default();
        if gc["state"]=="running"{
            lines.push(say("statusRunning",json!({"level":level(gc),"seconds":ago("startedMs"),"startFree":fmt_bytes(&gc["startFreeBytes"]),
                "reclaim":fmt_bytes(&gc["reclaimBytes"]),"progress":gc["progress"].as_str().unwrap_or_else(||word("progress.starting"))})));
        }else if gc["state"]=="cooling"{
            let seconds=gc["nextMs"].as_u64().map(|from|(from.saturating_sub(now)+500)/1000).unwrap_or_default();
            lines.push(say("statusCooling",json!({"level":level(gc),"seconds":seconds})));
        }
    }
    if let Some(last)=state.get("last"){
        lines.push(say("statusLast",json!({"level":level(last),"seconds":seconds(now,&last["endedMs"]).max(0),
            "outcome":word(&format!("outcome.{}",text(&last["outcome"]))),"freed":fmt_bytes(&last["freedBytes"])})));
    }
    for image in rows(&state["images"]){
        lines.push(say("statusImage",json!({"id":image["id"],"free":fmt_bytes(&image["freeBytes"]),"capacity":fmt_bytes(&image["capacityBytes"]),
            "soft":fmt_bytes(&image["softBytes"]),"hard":fmt_bytes(&image["hardBytes"]),"allocated":image.get("allocatedBytes").map(fmt_bytes).unwrap_or_else(||"?".into()),
            "reclaimable":fmt_bytes(&image["reclaimableBytes"]),"level":level(image)})));
    }
    let unmanaged=rows(&state["unmanaged"]);
    if !unmanaged.is_empty(){
        let total:f64=unmanaged.iter().filter_map(|row|row["bytes"].as_f64()).sum();
        let list=unmanaged.iter().map(|row|format!("{} {}",text(&row["path"]),fmt_bytes(&row["bytes"]))).collect::<Vec<_>>().join(", ");
        lines.push(say("statusUnmanaged",json!({"total":fmt_bytes(&json!(total)),"list":list})));
    }
    let counters=&state["counters"];
    if ["started","escalated","cancelled","failed","futile"].iter().any(|key|number(&counters[key])>0){
        lines.push(fill(&catalog["statusCounters"][language],counters));
    }
}
