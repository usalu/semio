//! 📥️ Observes compilation waits, learned estimates, sessions and warden publications.

use super::{fill,host_capacity,number,present,rows,seconds,session_store,text};
use crate::repo_cli::lease_status::snapshot;
use serde_json::{Value,json};
use std::{collections::{BTreeMap,HashMap},path::Path,sync::LazyLock};

static WAITS:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("../../../⏳️unit-waits/🧬️schema/🔣️.json")).unwrap());
static ADMISSION:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json")).unwrap());

fn maximum_entries()->usize {number(&host_capacity::SCHEMA["definitions"]["StatusReader"]["const"]["maximumRosterEntries"]) as usize}

pub(super) fn estimates(directory:&Path)->Value {
    let schema=&host_capacity::SCHEMA;
    let policy=&schema["definitions"]["Protocol"]["const"];
    let path=directory.join(text(&policy["estimatesFile"]));
    let value=snapshot::document(&path).filter(|row|session_store::validates(row,&schema["definitions"]["EstimateStore"],schema)
        && row["measure"]==schema["definitions"]["Observers"]["const"]["measure"]);
    value.unwrap_or_else(||json!({"version":1,"classes":{}}))
}

pub(super) fn unit_waits(directory:&Path,now:u64,cancelled:&dyn Fn()->bool)->Option<Vec<Value>> {
    let mut found=Vec::new();
    let mut starts=HashMap::new();
    let expiry=3*number(&ADMISSION["definitions"]["Policy"]["const"]["waits"]["publishMilliseconds"]);
    for (count,entry) in std::fs::read_dir(directory.join("unit-waits")).into_iter().flatten().filter_map(Result::ok).enumerate() {
        if count>=maximum_entries()||cancelled(){return None;}
        if !entry.file_type().is_ok_and(|kind|kind.is_file()){continue;}
        let Some(row)=snapshot::document(&entry.path()).filter(|row|session_store::validates(row,&WAITS,&WAITS))else{continue};
        let pid=number(&row["pid"]);
        if entry.file_name()!=format!("{pid}.json").as_str(){continue;}
        if now.checked_sub(number(&row["atMs"])).is_some_and(|age|age<=expiry)
            &&snapshot::alive(pid,number(&row["startMs"]),&mut starts){found.push(row);}
    }
    found.sort_by_key(|row|number(&row["pid"]));
    Some(found)
}

pub(super) fn wait_lines(records:&[Value],language:&str,now:u64,lines:&mut Vec<String>,cancelled:&dyn Fn()->bool)->Option<()> {
    let messages=&ADMISSION["definitions"]["Messages"]["const"][language]["waits"];
    for record in records {
        let elapsed=seconds(now,&record["atMs"]).max(0) as u64;
        for row in rows(&record["rows"]) {
            if cancelled(){return None;}
            let reason=text(&row["reason"]);
            let values=json!({"unit":row["unit"],"predicted":row["predictedMegabytes"],"seconds":number(&row["seconds"])+elapsed,
                "place":row["place"],"count":row["count"],"running":row["running"],"held":row["heldMegabytes"],"budget":row["budgetMegabytes"],"grant":row["grantMegabytes"],"foreign":row["foreignMegabytes"]});
            let unit=fill(&messages[if reason=="queue"{"queued"}else{reason}],&values);
            lines.push(fill(&messages["row"],&json!({"pid":record["pid"],"text":unit})));
        }
    }
    Some(())
}

#[derive(Default)]
struct Counts { grants:u64,reserved:u64,waiters:u64,weight:Option<u64> }

pub(super) fn sessions(grants:&[Value],waiters:&[Value],registry:&Path,now:u64,cancelled:&dyn Fn()->bool)->Option<Vec<Value>> {
    let mut counts=BTreeMap::<&str,Counts>::new();
    for grant in grants {
        if let Some(address)=grant["session"].as_str(){
            let item=counts.entry(address).or_default();
            item.grants+=1;
            if grant.get("lentSinceMs").is_none(){item.reserved+=number(&grant["reservedMegabytes"]);}
        }
    }
    for waiter in waiters {
        if let Some(address)=waiter["session"].as_str(){
            let item=counts.entry(address).or_default();
            item.waiters+=1;
            if let Some(weight)=waiter["weight"].as_u64(){item.weight=Some(weight);}
        }
    }
    if counts.is_empty(){return Some(Vec::new());}
    let mut agents=BTreeMap::<String,u64>::new();
    let mut known=HashMap::<String,(String,u64)>::new();
    let needed=|tree:&str,id:&str|counts.contains_key(format!("{tree}.{id}").as_str());
    session_store::visit_capacity(registry,now,maximum_entries(),cancelled,&snapshot::document,&needed,&mut |session,tree,live| {
        let agent=text(&session["agent"]["id"]);
        let weight=number(&session["budget"]["weight"]);
        if live {let entry=agents.entry(agent.into()).or_default();*entry=(*entry).max(weight);}
        let address=format!("{tree}.{}",text(&session["id"]));
        if counts.contains_key(address.as_str()){known.insert(address,(agent.into(),weight));}
    })?;
    let mut entries=Vec::new();
    let mut groups=BTreeMap::<String,Vec<(&str,u64)>>::new();
    for (address,count) in counts {
        let (agent,weight)=known.remove(address).unwrap_or_else(||(address.into(),count.weight.unwrap_or(1)));
        let entry=agents.entry(agent.clone()).or_default();*entry=(*entry).max(weight);
        groups.entry(agent.clone()).or_default().push((address,weight));
        entries.push((address,agent,weight,count));
    }
    let by_agent=session_store::share_amounts(&agents.iter().map(|(key,value)|(key.as_str(),*value)).collect::<Vec<_>>(),
        number(&session_store::policy()["resources"]["shareBasisPoints"]));
    let split:BTreeMap<_,_>=groups.into_iter().map(|(key,items)| {
        let amount=by_agent.get(&key).copied().unwrap_or_default();
        (key,session_store::share_amounts(&items,amount))
    }).collect();
    Some(entries.into_iter().map(|(address,agent,weight,count)|json!({"address":address,"agent":agent,"weight":weight,
        "grants":count.grants,"reservedMegabytes":count.reserved,"waiters":count.waiters,"shareBasisPoints":split[&agent][address]})).collect())
}

pub(super) fn session_lines(sessions:&[Value],language:&str,lines:&mut Vec<String>) {
    if sessions.is_empty(){return;}
    lines.push(session_store::message(language,"capacityHeader",&[("count",&sessions.len().to_string())]));
    for session in sessions {
        let address=text(&session["address"]);
        let id=address.split_once('.').map_or(address,|(_,id)|id);
        let share=number(&session["shareBasisPoints"]) as f64/100.;
        let scaled=share*10.;
        let tenths=if scaled.fract()==0.5&&share.mul_add(10.,-scaled)<0.{scaled.floor()}else{scaled.round()};
        let percent=tenths/10.;
        lines.push(session_store::message(language,"capacitySession",&[("id",id),("agent",text(&session["agent"])),
            ("grants",&session["grants"].to_string()),("reserved",&session["reservedMegabytes"].to_string()),("waiters",&session["waiters"].to_string()),
            ("percent",&format!("{percent:.1}")),("weight",&session["weight"].to_string())]));
    }
}

pub(super) fn warden_lines(state:&Value,language:&str,lines:&mut Vec<String>) {
    let messages=&host_capacity::WARDEN["definitions"]["Messages"]["const"][language];
    if state.is_null(){lines.push(text(&messages["statusAbsent"]).into());return;}
    let level=text(&state["level"]);
    let trigger=messages["triggers"][level][text(&state["trigger"])].as_str().unwrap_or_else(||text(&messages["triggerNone"]));
    let host=&state["host"];
    lines.push(fill(&messages["status"],&json!({"level":messages["levels"][level],"mode":state["mode"],"trigger":trigger,
        "available":host["availableMegabytes"],"total":host["totalMegabytes"],"swap":present(&host["swapUsedMegabytes"],"?"),
        "compressed":present(&host["compressedMegabytes"],"?"),"pressure":messages["pressures"][text(&host["pressure"])],
        "suspended":state["counters"]["suspended"],"resumed":state["counters"]["resumed"],"cancelled":state["counters"]["cancelled"]})));
    if let Some(last)=rows(&state["lastAlarms"]).iter().max_by_key(|row|number(&row["atMs"])){
        lines.push(fill(&messages["statusAlarm"],&json!({"text":last["text"][language]})));
    }
    let others:Vec<_>=rows(&state["others"]).iter().map(|row|fill(&messages["statusOther"],row)).collect();
    if !others.is_empty(){lines.push(fill(&messages["statusOthers"],&json!({"others":others.join("; ")})));}
}
