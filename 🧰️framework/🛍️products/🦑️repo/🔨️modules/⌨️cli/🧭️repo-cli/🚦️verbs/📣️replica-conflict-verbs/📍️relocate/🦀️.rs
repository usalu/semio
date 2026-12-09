//! 📍️ `repo replica relocate`: moves the machine to another worktree of the same repository, crash-safe and re-runnable, adopting the store there. Twin of `relocateV1` of `../../../../../🤝️shared-worktree/🔁️replica/📍️relocate/🟦️.ts`.
//! @see ../../../../../🤝️shared-worktree/🔁️replica/🧬️schema/🔣️.json

use semio_framework_repo_cli_replica_verbs::{both, identity::{write_machine, Identity}, locate, machine_of, notice_languages, parse, Context, Voice};
use semio_framework_replica_join_verbs::adopt::commands::{adopt_in, plan_only, refusal, sample_of, show_plan};
use semio_framework_replica_lock::{acquire, paths, wall_ms, Refusal};
use semio_framework_replica_verify_verbs::verify::check;
use serde_json::{json, Value};
use std::{fs, path::{Path, PathBuf}};

const PHASES: [&str; 4] = ["prepare", "move", "finish", "all"];
const REACHED: [&str; 4] = ["prepared", "moved", "adopted", "finished"];

fn read_json(file: &Path) -> Option<Value> { serde_json::from_str(&fs::read_to_string(file).ok()?).ok() }

fn write_json(file: &Path, value: &Value) -> Result<(), String> {
    if let Some(parent) = file.parent() { fs::create_dir_all(parent).map_err(|error| error.to_string())?; }
    let temporary = file.with_extension("tmp");
    fs::write(&temporary, value.to_string()).and_then(|()| fs::rename(&temporary, file)).map_err(|error| error.to_string())
}

fn directory(worktree: &Path) -> PathBuf { worktree.join(".cache").join("f") }

fn inside(parent: &Path, child: &Path) -> bool { child != parent && child.starts_with(parent) }

fn alive(worktree: &Path, origin: &str) -> bool {
    match acquire(&paths(worktree), origin, &|| false) { Err(Refusal::Busy(_)) => true, Ok(guard) => { guard.release(); false } Err(_) => false }
}

fn machine_json(worktree: &Path) -> Option<Value> { read_json(&directory(worktree).join("machine.json")) }

/// 🧳️ Takes the build cache images of the old tree (`.cache/b`) along to a new tree on the same volume that has none: the directory is renamed as a whole and a hint names the move; never fails.
pub fn carry_images(from: &Path, to: &Path) -> &'static str {
    let (source, target) = (from.join(".cache").join("b"), to.join(".cache").join("b"));
    let Ok(origin) = fs::symlink_metadata(&source) else { return "none" };
    if !origin.is_dir() { return "none"; }
    if fs::read_dir(&target).is_ok_and(|mut entries| entries.next().is_some()) { return "kept"; }
    let _ = fs::remove_dir(&target);
    if let Some(parent) = target.parent() { let _ = fs::create_dir_all(parent); }
    if fs::rename(&source, &target).is_err() { return "foreign"; }
    let _ = fs::write(target.join("image-relocation.json"), json!({"version": 1, "movedFrom": source.to_string_lossy(), "movedTo": target.to_string_lossy()}).to_string());
    "carried"
}

fn identity_in(machine: &Value, worktree: PathBuf) -> Identity {
    Identity { worktree, store: PathBuf::from(machine["storeRoot"].as_str().unwrap_or_default()), origin: machine["originId"].as_str().unwrap_or_default().to_owned(), group: machine["groupId"].as_str().unwrap_or_default().to_owned(), key: machine["key"].as_str().map_or_else(String::new, str::to_owned) }
}

/// 📍️ Runs `relocate --to <path> [--worktree <path>] [--phase prepare|move|finish|all] [--wait N] [--dry-run] [--force] [--sample N]`.
pub fn relocate(context: &mut Context<'_>, args: &[String]) -> Result<i32, String> {
    let parsed = parse("relocate", args)?;
    let voice = Voice { languages: notice_languages(parsed.values.get("--language").map(String::as_str), context.environment)? };
    let phase = parsed.values.get("--phase").map_or("all", String::as_str).to_owned();
    let Some(target) = parsed.values.get("--to") else { return Err(both("error.relocate.to", &[])) };
    if !PHASES.contains(&phase.as_str()) { return Err(both("error.relocate.phase", &[])); }
    let (from, to) = (locate(&context.root, parsed.values.get("--worktree").map_or(".", String::as_str)), locate(&context.root, target));
    voice.say(context, "relocate.start", &[("from", from.to_string_lossy().into_owned()), ("to", to.to_string_lossy().into_owned()), ("phase", phase.clone())])?;
    let refuse = |context: &mut Context<'_>, reason: &str| -> Result<i32, String> { voice.say(context, &format!("error.relocate.{reason}"), &[])?; Ok(1) };
    let Some(machine) = machine_json(&from).filter(|_| machine_of(&from).is_ok_and(|held| held.is_some())) else { return refuse(context, "not-joined") };
    if from == to { return refuse(context, "same-path"); }
    if inside(&from, &to) || inside(&to, &from) { return refuse(context, "nested"); }
    if machine_json(&to).is_some_and(|there| there["originId"] != machine["originId"]) { return refuse(context, "target-joined"); }
    let identity = identity_in(&machine, to.clone());
    let (dry, force, sample) = (parsed.flags.contains("--dry-run"), parsed.flags.contains("--force"), sample_of(&parsed)?);
    let wait: u64 = parsed.values.get("--wait").map_or(Ok(0), |text| text.parse::<u64>().ok().filter(|seconds| *seconds <= 86_400).ok_or_else(|| format!("--wait needs a whole number of seconds from 0 to 86400: {text}")))?;
    if dry {
        let plan = plan_only(&identity, sample, context.cancelled)?;
        show_plan(context, &voice, &plan)?;
        voice.say(context, "adopt.plan.done", &[])?;
        return Ok(0);
    }
    let mut marker = read_json(&directory(&to).join("relocate.json")).or_else(|| read_json(&directory(&from).join("relocate.json")));
    let reached = |marker: &Option<Value>, step: &str| marker.as_ref().and_then(|held| held["step"].as_str()).and_then(|done| REACHED.iter().position(|known| *known == done)).is_some_and(|done| REACHED.iter().position(|known| *known == step).is_some_and(|wanted| wanted <= done));
    let record = |marker: &mut Option<Value>, step: &str| -> Result<(), String> {
        let started = marker.as_ref().and_then(|held| held["startedMs"].as_u64()).unwrap_or_else(wall_ms);
        let value = json!({"version": 1, "step": step, "from": from.to_string_lossy(), "to": to.to_string_lossy(), "originId": machine["originId"], "groupId": machine["groupId"], "storeRoot": machine["storeRoot"], "startedMs": started});
        write_json(&directory(&from).join("relocate.json"), &value)?;
        write_json(&directory(&to).join("relocate.json"), &value)?;
        *marker = Some(value);
        Ok(())
    };
    let phases: Vec<&str> = if phase == "all" { vec!["prepare", "move", "finish"] } else { vec![phase.as_str()] };
    let origin = machine["originId"].as_str().unwrap_or_default().to_owned();
    let mut checked = None;
    for step in phases {
        if (context.cancelled)() { return Ok(130); }
        if step == "prepare" && !reached(&marker, "prepared") {
            write_json(&directory(&from).join("sync.json"), &json!({"version": 1, "enabled": false}))?;
            record(&mut marker, "prepared")?;
        }
        if step == "move" {
            if !reached(&marker, "prepared") { return refuse(context, "order"); }
            if !reached(&marker, "adopted") {
                let deadline = std::time::Instant::now() + std::time::Duration::from_secs(wait);
                while alive(&from, &origin) {
                    if std::time::Instant::now() >= deadline { return refuse(context, "running"); }
                    std::thread::sleep(std::time::Duration::from_millis(500));
                }
                if !reached(&marker, "moved") { write_machine(&identity)?; record(&mut marker, "moved")?; }
                match adopt_in(context, &voice, &identity, force, sample) {
                    Err(text) if text.starts_with("cancelled:") => return Ok(130),
                    Err(text) => return Err(text),
                    Ok(Err(refused)) => return refusal(context, &voice, &refused),
                    Ok(Ok(_)) => {}
                }
                carry_images(&from, &to);
                record(&mut marker, "adopted")?;
            }
        }
        if step == "finish" {
            if !reached(&marker, "adopted") { return refuse(context, "order"); }
            let (rows, count, refused) = check(&identity, context)?;
            checked = Some(count);
            let _ = refused;
            if !rows.is_empty() { return refuse(context, "unverified"); }
            if !reached(&marker, "finished") {
                write_json(&directory(&from).join("sync.json"), &json!({"version": 1, "enabled": false}))?;
                write_json(&directory(&from).join("relocated.json"), &json!({"version": 1, "originId": origin, "to": to.to_string_lossy(), "wallMs": wall_ms()}))?;
                record(&mut marker, "finished")?;
            }
        }
    }
    if let Some(count) = checked { voice.say(context, "relocate.verified", &[("checked", count.to_string())])?; }
    voice.say(context, "relocate.done", &[("step", marker.as_ref().and_then(|held| held["step"].as_str()).unwrap_or("prepared").to_owned()), ("origin", origin), ("from", from.to_string_lossy().into_owned()), ("to", to.to_string_lossy().into_owned())])?;
    Ok(0)
}
