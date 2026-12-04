//! 📖️ Renders the authored cache status catalogue in either supported language.

use super::{AreaRow, Measured, Report, LEDGER, RUNTIME};
use serde_json::Value;
use std::sync::LazyLock;

static TEXTS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../⚡️caching/💾️storage/🧾️ledger/📖️texts/🔣️.json")).expect("authored cache text catalogue"));

pub(crate) fn text(language: &str, key: &str, values: &[(&str,String)]) -> String {
    let source = TEXTS["messages"][key][language].as_str().expect("authored cache text");
    let mut rendered = String::new();
    let mut tail = source;
    while let Some((before,after)) = tail.split_once('{') {
        rendered.push_str(before);
        if let Some((name,rest))=after.split_once('}').filter(|(name,_)|!name.is_empty()&&name.bytes().all(|byte|byte.is_ascii_lowercase())) {
            let value = values.iter().find(|(key,_)|*key==name).expect("authored cache text variable");
            rendered.push_str(&value.1);
            tail = rest;
        } else {
            rendered.push('{');
            tail = after;
        }
    }
    rendered.push_str(tail);
    rendered
}

pub(crate) fn both(key: &str, values: &[(&str,String)]) -> String { format!("{}\n{}",text("en",key,values),text("de",key,values)) }

pub(crate) fn bytes(number: u64) -> String {
    if number < 1024 { return format!("{number} B"); }
    let mut scale = 1024;
    let mut units = "KiB";
    for next in ["MiB","GiB","TiB"] {
        if number / scale < 1024 { break; }
        scale *= 1024;
        units = next;
    }
    let hundredths = (u128::from(number) * 100 + u128::from(scale / 2)) / u128::from(scale);
    format!("{}.{:02} {units}",hundredths / 100,hundredths % 100)
}

fn unit(language: &str, row: Measured, plain: bool, now: u64) -> String {
    let mut value = row.used_bytes.map_or_else(|| "?".to_owned(),bytes);
    if row.used_bytes.is_some() && row.partial { value.push_str(&text(language,"note.partial",&[])); }
    if plain { return value; }
    if row.source == "unknown" && row.used_bytes.is_none() { value.push_str(&text(language,"note.unrecorded",&[])); }
    if row.source == "recorded" {
        if let Some(recorded) = row.recorded_at_ms {
            let minutes = (now.saturating_sub(recorded)+30_000)/60_000;
            let (key,count) = if minutes<60 { ("age.minutes",minutes) } else if minutes<2880 { ("age.hours",(minutes+30)/60) } else { ("age.days",(minutes+720)/1440) };
            let age = text(language,key,&[("count",count.to_string())]);
            value.push_str(&text(language,"note.recorded",&[("age",age)]));
        }
    }
    value
}

fn percent(used: u64, budget: u64) -> String {
    if budget==0 { return "0".into(); }
    ((u128::from(used)*100+u128::from(budget/2))/u128::from(budget)).to_string()
}

fn area_line(language: &str, row: &AreaRow, now: u64) -> String {
    let mut note = String::new();
    if row.over { note.push_str(&text(language,"note.over",&[])); }
    if let Some(owner) = row.owner.as_ref().filter(|owner| *owner!="image") { note.push_str(&text(language,"note.managed",&[("owner",owner.clone())])); }
    if !row.measurable { note.push_str(&text(language,"note.unknown",&[])); }
    let id = row.partition.as_ref().map_or_else(||row.id.clone(),|partition|format!("{} ({partition})",row.id));
    let used = unit(language,row.measure,row.budget_bytes.is_some() && row.measure.used_bytes.is_none() && (!row.present||!row.measurable),now);
    let mut values = vec![("id",id),("used",used),("note",note)];
    let key = if let Some(budget) = row.budget_bytes {
        values.push(("budget",bytes(budget)));
        if let Some(used) = row.measure.used_bytes { values.push(("percent",percent(used,budget))); "row.area" } else { "row.areaUnmeasured" }
    } else { "row.unbudgeted" };
    text(language,key,&values)
}

pub(super) fn format(language: &str, report: &Report) -> String {
    let message = |key:&str, variables: &[(&str,String)]| text(language,key,variables);
    let now = report.generated_at_ms;
    let mut lines = vec![message("status.title",&[("root",report.workspace.to_string_lossy().into_owned())]),String::new(),message("status.partitions",&[])];
    for row in &report.partitions {
        let mut note=String::new();
        if row.owner!="control" && row.owner!="image" { note.push_str(&message("note.managed",&[("owner",row.owner.clone())])); }
        if let Some((actual,declared)) = row.envelope_bytes.zip(row.declared_bytes).filter(|(actual,declared)|row.recreate && actual!=declared) {
            note.push_str(&message("note.recreate",&[("actual",bytes(actual)),("declared",bytes(declared))]));
        }
        let plain = row.budget_bytes.is_some() && row.measure.used_bytes.is_none() && matches!(row.state,"detached"|"absent");
        let mut values=vec![("id",row.id.clone()),("used",unit(language,row.measure,plain,now)),("note",note)];
        let key = if let Some(budget) = row.budget_bytes {
            values.push(("budget",bytes(budget)));
            values.push(("state",message(&format!("state.{}",row.state),&[])));
            if let Some(used) = row.measure.used_bytes { values.push(("percent",percent(used,budget))); "row.partition" } else { "row.partitionUnmeasured" }
        } else { "row.unbudgeted" };
        lines.push(format!("  {}",message(key,&values)));
        if let Some((reclaimable,allocated)) = row.reclaimable_bytes.zip(row.host_allocated_bytes).filter(|(reclaimable,_)| *reclaimable>=RUNTIME["hostReclaimableReportBytes"].as_u64().unwrap()) {
            lines.push(format!("    {}",message("row.hostBlocks",&[("allocated",bytes(allocated)),("reclaimable",bytes(reclaimable))])));
        }
    }
    if report.areas.iter().any(|row|row.partition.is_some()) {
        lines.extend([String::new(),message("status.nested",&[])]);
        lines.extend(report.areas.iter().filter(|row|row.partition.is_some()).map(|row|format!("  {}",area_line(language,row,now))));
    }
    for root in &report.roots {
        let mut used=bytes(root.used_bytes);
        if root.partial { used.push_str(&message("note.partial",&[])); }
        lines.extend([String::new(),message("status.loose",&[("root",root.directory.clone()),("used",used),("budget",bytes(root.budget_bytes))])]);
        lines.extend(report.areas.iter().filter(|row|row.partition.is_none() && row.root==root.id).map(|row|format!("  {}",area_line(language,row,now))));
    }
    lines.push(String::new());
    let sizes = report.partitions.iter().map(|row|row.measure).chain(report.areas.iter().map(|row|row.measure)).chain(report.retired.iter().chain(&report.undeclared).map(|row|row.measure));
    if sizes.into_iter().any(|row|matches!(row.source,"recorded"|"unknown")) { lines.extend([message("status.deepHint",&[]),String::new()]); }
    if !report.retired.is_empty() { lines.push(message("status.retired",&[])); }
    let entry = |row: &super::EntryRow| format!("  {}",message("row.entry",&[("path",row.path.clone()),("used",unit(language,row.measure,false,now)),("note",String::new())]));
    lines.extend(report.retired.iter().map(entry));
    if !report.undeclared.is_empty() {
        let days = (LEDGER.roots.iter().find(|(id,_)|id=="repository").unwrap().1.undeclared_unused_age_ms+43_200_000)/86_400_000;
        lines.push(message("status.undeclared",&[("days",days.to_string())]));
        lines.extend(report.undeclared.iter().map(entry));
    }
    if report.retired.is_empty() && report.undeclared.is_empty() { lines.push(message("status.clean",&[])); }
    lines.push(String::new());
    machine_lines(language,&report.machine,&mut lines);
    lines.join("\n")
}

fn machine_lines(language: &str, plan: &super::machine::Plan, lines: &mut Vec<String>) {
    let message = |key:&str, variables: &[(&str,String)]|text(language,key,variables);
    let derived = plan.host_budget_bytes.filter(|bytes|plan.source=="default" && *bytes<plan.total_bytes);
    let source = if derived.is_some() { "derived" } else { plan.source };
    let total = derived.map_or(plan.total_bytes,|bytes|bytes.max(plan.effective_total_bytes));
    lines.push(message("machine.title",&[("total",bytes(total)),("source",message(&format!("machine.source.{source}"),&[])),("used",bytes(plan.used_bytes)),("footprint",bytes(plan.footprint_bytes))]));
    if plan.pressure_bytes>0 { lines.push(message("machine.pressure",&[("missing",bytes(plan.pressure_bytes)),("reserve",bytes(plan.reserve_bytes)),("effective",bytes(plan.effective_total_bytes))])); }
    for row in &plan.stores {
        let mut notes=String::new();
        if let Some(envelope) = row.envelope_bytes { notes.push_str(&message("machine.note.image",&[("image",bytes(envelope))])); }
        for (key,value) in [("machine.note.evict",row.evict_bytes),("machine.note.blocked",row.blocked_bytes)] {
            if value>0 { notes.push_str(&message(key,&[("bytes",bytes(value))])); }
        }
        if let Some(resize) = row.resize_to_bytes { notes.push_str(&message("machine.note.resize",&[("bytes",bytes(resize))])); }
        lines.push(format!("  {}",message("machine.row",&[("id",row.id.clone()),("used",bytes(row.used_bytes)),("quota",bytes(row.quota_bytes)),("notes",notes)])));
    }
    let key=if plan.over_bytes>0 { "machine.over" } else { "machine.within" };
    lines.push(message(key,&[("over",bytes(plan.over_bytes)),("evict",bytes(plan.evict_bytes)),("blocked",bytes(plan.blocked_bytes))]));
}
