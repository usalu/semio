//! 🧪️ Matches the final Rust tick to the same neutral vectors as the live TypeScript overlay.
#[path = "../🦀️.rs"]
mod owner;

use owner::{Action, ActionKind, Decision, Level, Limits, Safety, SafetyDepth, Subject, Tick};
use serde_json::{json, Value};

fn field(row: &Value, name: &str) -> u64 { row[name].as_u64().unwrap() }
fn text<'a>(row: &'a Value, name: &str) -> &'a str { row[name].as_str().unwrap() }
fn level(text: &str) -> Level {
    match text { "calm" => Level::Calm, "guard" => Level::Guard, "danger" => Level::Danger, _ => panic!("unknown level") }
}
fn level_name(level: Level) -> &'static str {
    match level { Level::Calm => "calm", Level::Guard => "guard", Level::Danger => "danger" }
}
fn action(row: &Value) -> Action<'_> {
    let kind = match text(row, "action") {
        "suspend" => ActionKind::Suspend, "resume" => ActionKind::Resume,
        "cancel" => ActionKind::Cancel, "report" => ActionKind::Report, _ => panic!("unknown action"),
    };
    Action {kind, id: text(row, "id"), reason: text(row, "reason"), cap_megabytes: row["capMegabytes"].as_u64()}
}
fn action_json(row: &Action<'_>) -> Value {
    let kind = match row.kind {
        ActionKind::Suspend => "suspend", ActionKind::Resume => "resume",
        ActionKind::Cancel => "cancel", ActionKind::Report => "report",
    };
    let mut value = json!({"action":kind,"id":row.id,"reason":row.reason});
    if let Some(cap) = row.cap_megabytes { value["capMegabytes"] = json!(cap); }
    value
}
fn decision(row: &Value) -> Decision<'_> {
    Decision {
        level: level(text(row,"level")), hold: row["hold"].as_bool().unwrap(), trigger: row["trigger"].as_str(),
        calm_ticks: field(row,"calmTicks"), swap_milliseconds: field(row,"swapMilliseconds"),
        limits: Limits { guard: field(row,"guardMegabytes"), danger: field(row,"dangerMegabytes"),
            resume: field(row,"resumeMegabytes"), swap_room: row["swapRoomMegabytes"].as_u64(),
            headroom: row["headroomMegabytes"].as_u64(), headroom_guard: field(row,"headroomGuardMegabytes"),
            headroom_danger: field(row,"headroomDangerMegabytes") },
        actions: row["actions"].as_array().unwrap().iter().map(action).collect(),
    }
}
fn safety(row: &Value) -> Safety<'_> {
    let depth = match field(row,"depth") {
        0=>SafetyDepth::Calm, 1=>SafetyDepth::Guard, 2=>SafetyDepth::Danger, _=>panic!("unknown depth"),
    };
    Safety { depth, trigger: row["trigger"].as_str(),
        terminate: row["terminate"].as_array().unwrap().iter().map(|item| (text(item,"id"),text(item,"trigger"))).collect(),
        suspend: row["suspend"].as_array().unwrap().iter().map(|item|item.as_str().unwrap()).collect(),
        in_flight_megabytes: field(row,"inFlightMegabytes"), suspend_blocked: row["suspendBlocked"]==true,
        resume_blocked: row["resumeBlocked"]==true, under_service_minimum_megabytes: field(row,"underServiceMinimumMegabytes") }
}
fn subject(row: &Value) -> Subject<'_> {
    Subject { id:text(row,"id"), megabytes:field(row,"megabytes"),
        nonresident_megabytes:row["nonresidentMegabytes"].as_u64(), stopped_footprint_megabytes:row["stoppedFootprintMegabytes"].as_u64(),
        interactive_service:row["interactiveService"]==true, service:row["service"]==true, under_service:row["underService"]==true }
}
fn overlay(base: &Value, delta: &Value) -> Value {
    let mut value=base.clone();
    if let Some(delta)=delta.as_object() { value.as_object_mut().unwrap().extend(delta.clone()); }
    value
}
fn tick_json(tick: Tick<'_>) -> Value {
    let d=tick.decision;
    let previous=tick.previous;
    json!({"decision":{"level":level_name(d.level),"hold":d.hold,"trigger":d.trigger,
        "calmTicks":d.calm_ticks,"swapMilliseconds":d.swap_milliseconds,"guardMegabytes":d.limits.guard,
        "dangerMegabytes":d.limits.danger,"resumeMegabytes":d.limits.resume,"swapRoomMegabytes":d.limits.swap_room,
        "headroomMegabytes":d.limits.headroom,"headroomGuardMegabytes":d.limits.headroom_guard,"headroomDangerMegabytes":d.limits.headroom_danger,
        "actions":d.actions.iter().map(action_json).collect::<Vec<_>>()},
        "terminated":tick.terminated,"previous":{"level":level_name(previous.level),"calmTicks":previous.calm_ticks,
        "swapMilliseconds":previous.swap_milliseconds,"calmMilliseconds":previous.calm_milliseconds}})
}

#[test]
fn final_tick_matches_shared_vectors() {
    let fixture:Value=serde_json::from_str(include_str!("final-tick.json")).unwrap();
    let schema:Value=serde_json::from_str(include_str!("../../🧬️schema/🔣️.json")).unwrap();
    let tight=field(&schema["definitions"]["Policy"]["const"],"tightMilliseconds");
    for sequence in fixture["sequences"].as_array().unwrap() {
        let mut calm=field(sequence,"priorCalmMilliseconds");
        for row in sequence["ticks"].as_array().unwrap() {
            let input=overlay(&fixture["base"],&row["priorDecision"]);
            let law=overlay(&fixture["law"],&row["safety"]);
            let subjects:Vec<_>=row["subjects"].as_array().into_iter().flatten().map(subject).collect();
            let interval=row["intervalMilliseconds"].as_u64().unwrap_or(tight);
            let actual=tick_json(owner::final_tick(decision(&input),&safety(&law),&subjects,calm,interval));
            let mut delta=row["expected"].clone();
            let terminated=delta.as_object_mut().unwrap().remove("terminated").unwrap();
            let expected_calm=delta.as_object_mut().unwrap().remove("calmMilliseconds").unwrap();
            let want=overlay(&input,&delta);
            assert_eq!(actual,json!({"decision":want,"terminated":terminated,"previous":{
                "level":want["level"],"calmTicks":want["calmTicks"],"swapMilliseconds":want["swapMilliseconds"],
                "calmMilliseconds":expected_calm}}),"{}",text(sequence,"name"));
            calm=actual["previous"]["calmMilliseconds"].as_u64().unwrap();
        }
    }
}
