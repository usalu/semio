//! 🖨️ Localized lease reports driven by the shared status, standing and order catalogues.

use super::{array, number, text, ORDER, STANDING, STATUS};
use serde_json::Value;

fn render(schema:&Value,language:&str,key:&str,values:&[(&str,String)])->String {
    let source=text(&schema["definitions"]["Messages"]["const"][key][language]);
    let mut output=String::new();
    let mut remaining=source;
    while let Some((head,tail))=remaining.split_once('{') {
        output.push_str(head);
        let Some((slot,rest))=tail.split_once('}') else{output.push('{');output.push_str(tail);return output;};
        if let Some((_,value))=values.iter().find(|(name,_)|*name==slot){output.push_str(value);}
        else{output.push('{');output.push_str(slot);output.push('}');}
        remaining=rest;
    }
    output.push_str(remaining);
    output
}

fn value(row:&Value,key:&str)->String {
    row[key].as_str().map_or_else(|| if row[key].is_null(){String::new()}else{row[key].to_string()},str::to_owned)
}

fn joined(rows:&Value,separator:&str)->String {
    array(rows).iter().map(|row|row.as_str().map_or_else(||row.to_string(),str::to_owned)).collect::<Vec<_>>().join(separator)
}

fn short(resource:&str)->String {
    let limit=number(&ORDER["definitions"]["Protocol"]["const"]["maximumReportedResourceCharacters"]) as usize;
    let encoded:Vec<_>=resource.encode_utf16().collect();
    if encoded.len()>limit { format!("…{}",String::from_utf16_lossy(&encoded[encoded.len()+1-limit..])) } else {resource.to_owned()}
}

fn mode(schema:&Value,language:&str,name:&str)->String {
    match name {"shared"=>render(schema,language,"modeShared",&[]),"exclusive"=>render(schema,language,"modeExclusive",&[]),_=>name.to_owned()}
}

fn violation(language:&str,row:&Value)->String {
    let say=|key:&str,values:&[(&str,String)]|render(&ORDER,language,key,values);
    let age=value(row,"blockerHeldSeconds");
    let age=if age.is_empty(){"0".into()}else{age};
    let blocker=if row["blockerPid"].is_null() {
        if row["boundMilliseconds"].is_null(){String::new()}else{say("blockerUnknown",&[])}
    } else if row["blockerSelf"]==true {say("blockerSelf",&[("heldSeconds",age)])}
    else if !text(&row["blockerCommand"]).is_empty(){
        say("blockerCommand",&[("pid",value(row,"blockerPid")),("command",value(row,"blockerCommand")),("heldSeconds",age)])
    }else{say("blocker",&[("pid",value(row,"blockerPid")),("heldSeconds",age)])};
    let key=match text(&row["kind"]){
        "out-of-order"=>"outOfOrder","self-deadlock"=>"selfDeadlock","hold-and-wait" if row["boundMilliseconds"].is_null()=>"holdAndWait",
        "hold-and-wait"=>"waitBound",_=>"cycle",
    };
    let bound=number(&row["boundMilliseconds"]);
    let factor=row["speedFactor"].as_f64().unwrap_or(1.);
    let held=short(text(&row["held"]));
    say(key,&[
        ("held",held.clone()),("heldClass",value(row,"heldClass")),("heldRank",value(row,"heldRank")),("heldMode",mode(&ORDER,language,text(&row["heldMode"]))),
        ("requested",short(text(&row["requested"]))),("requestedClass",value(row,"requestedClass")),("requestedRank",value(row,"requestedRank")),("requestedMode",mode(&ORDER,language,text(&row["requestedMode"]))),
        ("seconds",(number(&row["waitedMilliseconds"])/1000).to_string()),("cycle",joined(&row["cycle"]," → ")),("blocker",blocker),
        ("bound",(bound/1000).to_string()),("base",(bound as f64/factor/1000.).round().to_string()),("factor",factor.to_string()),
        ("holds",if row["held"]==row["requested"]{say("holdsNothing",&[])}else{held}),
    ])
}

fn standing(language:&str,row:&Value)->String {
    let say=|key:&str,values:&[(&str,String)]|render(&STANDING,language,key,values);
    let state=text(&row["state"]);
    if state=="unknown"{return say("status.unknown",&[("state",say("state.unknown",&[]))]);}
    let phase=value(row,"phase");
    let progress=if row["phase"].is_null(){say("holderIdle",&[])}
    else if row["done"].is_null(){say("holderPhase",&[("phase",phase)])}
    else if number(&row["total"])==0{say("holderCount",&[("phase",phase),("done",value(row,"done"))])}
    else{say("holderProgress",&[("phase",phase),("done",value(row,"done")),("total",value(row,"total"))])};
    let eta=if !row["etaMinutes"].is_null(){format!(" · {}",say("eta",&[("minutes",value(row,"etaMinutes"))]))}
    else if row["etaOverdue"]==true{format!(" · {}",say("etaOverdue",&[]))}else{String::new()};
    let state=match state{
        "silent"=>say("state.silent",&[("seconds",number(&row["silentSeconds"]).to_string())]),
        "stuck"=>say("state.stuck",&[("minutes",((number(&row["silentSeconds"]) as f64/60.).round() as u64).to_string())]),
        "stale"=>say("state.stale",&[("ids",joined(&row["staleIds"],", "))]),
        other=>say(&format!("state.{other}"),&[]),
    };
    let chain=if !array(&row["chain"]).is_empty(){say("status.chain",&[("chain",joined(&row["chain"]," > "))])}
    else if !row["parentPid"].is_null(){say("status.chain",&[("chain",value(row,"parentPid"))])}else{String::new()};
    let request=&row["yieldRequest"];
    let request=if request.is_object(){say("status.request",&[("pid",value(request,"requesterPid")),("reason",value(request,"reason"))])}else{String::new()};
    let priority=if row["priority"].is_null(){"?".into()}else{say(&format!("priority.{}",text(&row["priority"])),&[])};
    say("status.standing",&[("priority",priority),("age",number(&row["implementationAgeSeconds"]).to_string()),("progress",progress),("eta",eta),("state",state),("chain",chain),("request",request)])
}

/// 📢️ Formats holders, waiters, cycles, violations and machine admission using the authored texts.
pub fn lines(language:&str,report:&Value)->Vec<String>{
    let say=|key:&str,values:&[(&str,String)]|render(&STATUS,language,key,values);
    let count=|key:&str|array(&report[key]).len().to_string();
    let directory=value(report,"directory");
    let mut lines=vec![say("header",&[("directory",directory.clone()),("holders",count("holders")),("waiters",count("waiters")),("cycles",count("cycles")),("violations",count("violations"))])];
    if array(&report["holders"]).is_empty()&&array(&report["waiters"]).is_empty(){lines.push(say("empty",&[("directory",directory)]));}
    let name=|row:&Value|if text(&row["resource"]).is_empty(){say("unnamed",&[("hash",text(&row["hash"]).chars().take(12).collect())])}else{short(text(&row["resource"]))};
    let command=|row:&Value|{
        let mut own=String::new();
        if let Some(session)=row["session"].as_str(){
            own=say("sessionTag",&[("session",session.split_once('.').map_or(session,|(_,id)|id).into()),("agent",row["agent"].as_str().unwrap_or("?").into())]);
        }
        let name=text(&row["command"]);
        if !name.is_empty(){own.push_str("  ");own.push_str(&String::from_utf16_lossy(&name.encode_utf16().take(80).collect::<Vec<_>>()));}
        own
    };
    for row in array(&report["holders"]){
        lines.push(say("holder",&[("mode",mode(&STATUS,language,text(&row["mode"]))),("resource",name(row)),("pid",value(row,"pid")),("seconds",value(row,"heldSeconds")),
            ("class",format!("{} {}",text(&row["class"]),number(&row["rank"]))),("command",command(row))]));
        let view=&row["standing"];
        if view.is_object()&&(row["mode"]=="exclusive"||matches!(text(&view["state"]),"stale"|"stuck")){lines.push(standing(language,view));}
    }
    for row in array(&report["waiters"]){
        let position=if row["position"].is_null(){String::new()}else{say("position",&[("position",value(row,"position")),("queued",row["queued"].as_u64().unwrap_or(number(&row["position"])).to_string())])};
        let behind=if array(&row["blockers"]).is_empty(){String::new()}else{say("behind",&[("blockers",joined(&row["blockers"],", "))])};
        let priority=if row["priority"].is_null(){String::new()}else{format!("  [{}]",render(&STANDING,language,&format!("priority.{}",text(&row["priority"])),&[]))};
        lines.push(say("waiter",&[("mode",mode(&STATUS,language,text(&row["mode"]))),("resource",name(row)),("pid",value(row,"pid")),("seconds",value(row,"waitedSeconds")),
            ("position",position),("behind",behind),("command",priority+&command(row))]));
    }
    for row in array(&report["cycles"]){lines.push(say("cycle",&[("members",format!("{} ({})",joined(&row["members"]," → "),text(&row["victim"])))]));}
    for row in array(&report["violations"]){lines.push(say("violation",&[("message",violation(language,row))]));}
    for row in array(&report["incompatible"]){lines.push(say("incompatible",&[("count",value(row,"count")),("kind",value(row,"kind")),("writer",value(row,"writerVersion")),("supported",value(row,"supportedVersion"))]));}
    if let Some(admission)=report.get("admission") {
        lines.push(say("admissionHeader",&[("spare",value(admission,"headroomMegabytes")),("floor",value(admission,"floorMegabytes")),("grants",array(&admission["grants"]).len().to_string()),("waiters",array(&admission["waiters"]).len().to_string())]));
        for grant in array(&admission["grants"]){lines.push(say("admissionGrant",&[("operation",value(grant,"operation")),("pid",value(grant,"pid")),("jobs",value(grant,"jobs")),("reserved",value(grant,"reservedMegabytes")),("observed",grant["observedMegabytes"].as_i64().map_or_else(||"n/a".into(),|size|size.to_string())),("seconds",value(grant,"heldSeconds"))]));}
        for waiter in array(&admission["waiters"]){lines.push(say("admissionWaiter",&[("operation",value(waiter,"operation")),("pid",value(waiter,"pid")),("need",value(waiter,"needMegabytes")),("seconds",value(waiter,"waitedSeconds")),("reason",value(waiter,"reasonText"))]));}
    }
    lines
}
