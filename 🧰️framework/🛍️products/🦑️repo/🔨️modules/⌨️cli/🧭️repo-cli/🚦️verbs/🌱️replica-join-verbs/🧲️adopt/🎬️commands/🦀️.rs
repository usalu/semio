//! 🎬️ The command of an adoption: `join --adopt`, with the plan shown in both languages. Twin of `adopt` of `../../../../../../🤝️shared-worktree/🔁️replica/⌨️command/🟦️.ts`.
//! @see ../../../../../../🤝️shared-worktree/🔁️replica/🧬️schema/🔣️.json

use super::{steps::{self, Options, Refused}, survey};
use semio_framework_repo_cli_replica_verbs::{identity::{engine, identify, locked, settings, write_machine, Identity}, Arguments, Context, Voice};
use semio_framework_replica_engine::Replica;
use serde_json::Value;
use std::path::Path;

const CONFLICT_LIMIT: u64 = 50;
const WORK_LIMIT: u64 = 1000;

fn number(value: &Value) -> u64 { value.as_u64().unwrap_or(0) }

pub fn show_plan(context: &mut Context<'_>, voice: &Voice, plan: &Value) -> Result<(), String> {
    let renamed: Vec<&str> = plan["renamed"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    if !renamed.is_empty() {
        voice.say(context, "adopt.plan.renamed", &[("count", renamed.len().to_string())])?;
        for path in renamed.iter().take(20) { voice.say(context, "adopt.plan.renamed.path", &[("path", (*path).to_owned())])?; }
        if renamed.len() > 20 { voice.say(context, "adopt.plan.renamed.more", &[("count", (renamed.len() - 20).to_string())])?; }
    }
    for category in super::CATEGORIES {
        let count = number(&plan["counts"][category]);
        if count == 0 { continue; }
        voice.say(context, "adopt.plan.count", &[("count", count.to_string()), ("label", format!("@adopt.category.{category}"))])?;
        for path in plan["samples"][category].as_array().into_iter().flatten().filter_map(Value::as_str) { voice.say(context, "adopt.plan.sample", &[("path", path.to_owned())])?; }
    }
    for category in ["conflict", "stale", "edit"] {
        let items: Vec<&Value> = plan["decisions"].as_array().into_iter().flatten().filter(|item| item["category"] == category).collect();
        let shown = if category == "conflict" { 1000 } else { 20 };
        for item in items.iter().take(shown) {
            let key = if item["modeOnly"] == true { "adopt.plan.decision.mode" } else { "adopt.plan.decision" };
            voice.say(context, key, &[("path", item["path"].as_str().unwrap_or_default().to_owned()), ("label", format!("@adopt.category.{category}")), ("reason", format!("@adopt.reason.{}", item["reason"].as_str().unwrap_or_default()))])?;
        }
        if items.len() > shown { voice.say(context, "adopt.plan.decisions.more", &[("count", (items.len() - shown).to_string()), ("label", format!("@adopt.category.{category}"))])?; }
    }
    for path in plan["nested"].as_array().into_iter().flatten().filter_map(Value::as_str) { voice.say(context, "adopt.plan.nested", &[("path", path.to_owned())])?; }
    let short = |value: &Value| value.as_str().map_or_else(|| "-".to_owned(), |full| full.chars().take(12).collect());
    voice.say(context, "adopt.plan.git", &[("fleet", short(&plan["git"]["fleetTip"])), ("local", short(&plan["git"]["localTip"])), ("relation", plan["git"]["relation"].as_str().unwrap_or("none").to_owned()), ("staged", plan["git"]["stagedPaths"].as_u64().map_or_else(|| "-".to_owned(), |count| count.to_string()))])?;
    voice.say(context, "adopt.plan.evidence", &[("events", number(&plan["evidence"]["events"]).to_string()), ("commits", number(&plan["evidence"]["commits"]).to_string())])?;
    voice.say(context, "adopt.plan.conflicts", &[("count", number(&plan["counts"]["conflict"]).to_string()), ("limit", CONFLICT_LIMIT.to_string())])?;
    voice.say(context, "adopt.plan.work", &[("count", (number(&plan["counts"]["publish"]) + number(&plan["counts"]["edit"])).to_string()), ("limit", WORK_LIMIT.to_string())])
}

pub fn sample_of(parsed: &Arguments) -> Result<usize, String> {
    parsed.values.get("--sample").map_or(Ok(20), |text| text.parse::<usize>().ok().filter(|count| *count <= 1000).ok_or_else(|| format!("--sample needs a whole number from 0 to 1000: {text}")))
}

pub fn state_exists(worktree: &Path) -> bool { ["state.ckp", "state.wal"].iter().any(|name| worktree.join(".cache").join("f").join(name).exists()) }

fn load_fleet(replica: &mut Replica, cancelled: &dyn Fn() -> bool) -> Result<(), String> {
    let folded = semio_framework_replica_operations::fold_store(&replica.settings.store, &*replica.settings.now, cancelled, &mut |_, _| {}).map_err(engine)?;
    if folded.incomplete || folded.manifest.is_empty() { return Err("Cannot adopt an empty or incomplete fleet history; a complete snapshot is required / Eine leere oder unvollständige Fleet-Historie kann nicht übernommen werden; ein vollständiger Snapshot ist erforderlich".into()); }
    if !folded.hlc.is_empty() { replica.clock = semio_framework_replica_journal::hlc::merge(replica.clock, &folded.hlc, (replica.settings.now)()).map_err(engine)?; }
    replica.manifest = folded.manifest;
    replica.cursors = folded.cursors;
    Ok(())
}

pub fn plan_only(identity: &Identity, sample: usize, cancelled: &dyn Fn() -> bool) -> Result<Value, String> {
    let mut replica = Replica::open(settings(identity)).map_err(engine)?;
    load_fleet(&mut replica, cancelled)?;
    replica.ignore = steps::merged_ignore(&replica);
    let found = survey(&replica, sample, cancelled)?;
    Ok(steps::plan_of(&found, true))
}

pub fn adopt_in(context: &mut Context<'_>, voice: &Voice, identity: &Identity, force: bool, sample: usize) -> Result<Result<(Value, Value, usize), Refused>, String> {
    let cancelled = context.cancelled;
    let resumed = std::fs::read_to_string(identity.worktree.join(".cache").join("f").join("adopt.json")).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()).is_some_and(|marker| marker["step"] != "reported");
    if !resumed && state_exists(&identity.worktree) { return Ok(Err(Refused::Joined)); }
    let _ = voice;
    let outcome = locked(context, identity, |replica| {
        if !resumed { load_fleet(replica, cancelled)?; }
        let fault = |_: &str| false;
        let before = survey_plan(replica, sample, cancelled)?;
        match steps::adopt(replica, &Options { force, sample, fault: &fault }, cancelled)? {
            Ok(done) => Ok(Ok((before, done.report, done.queued))),
            Err(refused) => Ok(Err(refused)),
        }
    })?;
    match outcome { Ok(inner) => Ok(inner), Err(code) => Err(format!("cancelled:{code}")) }
}

fn survey_plan(replica: &mut Replica, sample: usize, cancelled: &dyn Fn() -> bool) -> Result<Value, String> {
    replica.ignore = steps::merged_ignore(replica);
    let found = survey(replica, sample, cancelled)?;
    Ok(steps::plan_of(&found, false))
}

pub fn refusal(context: &mut Context<'_>, voice: &Voice, refused: &Refused) -> Result<i32, String> {
    voice.say(context, if *refused == Refused::Joined { "error.adopt.joined" } else { "error.adopt.history" }, &[])?;
    Ok(1)
}

/// 🧲️ Runs `join --adopt [--dry-run] [--force] [--sample N]`: plans, then adopts the existing repository into the store; 0 when nothing stays queued, 1 otherwise or when refused.
pub fn join_adopt(context: &mut Context<'_>, voice: &Voice, parsed: &Arguments) -> Result<i32, String> {
    let identity = identify(context, parsed)?;
    let (dry, force, sample) = (parsed.flags.contains("--dry-run"), parsed.flags.contains("--force"), sample_of(parsed)?);
    voice.say(context, if dry { "join.adopt.start.dry" } else { "join.adopt.start" }, &[("worktree", identity.worktree.to_string_lossy().into_owned()), ("store", identity.store.to_string_lossy().into_owned()), ("origin", identity.origin.clone()), ("group", identity.group.clone())])?;
    if !semio_framework_replica_journal::store::store_paths(&identity.store).root.is_dir() { return Err(format!("Replica store not found: {}", semio_framework_replica_journal::store::store_paths(&identity.store).root.display())); }
    if dry {
        let plan = plan_only(&identity, sample, context.cancelled)?;
        show_plan(context, voice, &plan)?;
        voice.say(context, "adopt.plan.done", &[])?;
        return Ok(0);
    }
    write_machine(&identity)?;
    match adopt_in(context, voice, &identity, force, sample) {
        Err(text) if text.starts_with("cancelled:") => Ok(130),
        Err(text) => Err(text),
        Ok(Err(refused)) => refusal(context, voice, &refused),
        Ok(Ok((plan, report, queued))) => {
            show_plan(context, voice, &plan)?;
            let count = |key: &str| number(&report["counts"][key]).to_string();
            voice.say(context, "adopt.done", &[("same", count("same")), ("materialise", count("materialise")), ("publish", count("publish")), ("edit", count("edit")), ("stale", count("stale")), ("conflict", count("conflict")), ("queued", queued.to_string()), ("report", format!(".cache/f/lost/adopt-{}.md", report["stamp"].as_str().unwrap_or_default()))])?;
            Ok(i32::from(queued > 0))
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

