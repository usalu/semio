//! 🌿️ The git side of the daemon loop: publishes the stage of the shared index (the archivist first with its loose objects, a member by following), applies the stage registers other machines published, watches whether git can read the repository, repairs what it can and sweeps the shared `.git` paths for what the disk lost; the same cadence as the TypeScript daemon.
//! @see ../../../🌿️git/📮️stage/🦀️.rs
//! @see ../../🟦️.ts `watchGit`, `publishPriorityStage`, `applyStage`

use semio_framework_replica_engine::{stage::HealSweep, Replica};
use semio_framework_replica_engine_refresh::stage::Hosted;
use semio_framework_replica_git::{
    daemons::{self, ReapPass, SystemReapPorts},
    heal::{git_broken, repair_git_config, repair_git_shallow},
    runner::Process,
    stage::{index_signature, stage_health, GitState, Host, Observer, Say, Stage},
    stage_retry_delay,
};
use serde_json::{json, Value};
use std::{cell::Cell, collections::BTreeSet, sync::{mpsc::{channel, Receiver, TryRecvError}, LazyLock}};

const TEXTS: &str = include_str!("📖️texts/🔣️.json");

static MESSAGES: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(TEXTS).expect("git glue texts")["messages"].clone());

const CHECK_MILLISECONDS: u64 = 30_000;
const HEAL_MILLISECONDS: u64 = 600_000;
const STAGE_HEAL_MILLISECONDS: u64 = 60_000;
const HEAL_SLICE_ROWS: usize = 2048;
const FOREVER: u64 = u64::MAX;

fn note(event: &str, key: &str, variables: &[(&str, String)]) -> Value {
    let say = |language: &str| {
        let shown: Vec<(&str, &str)> = variables.iter().map(|(name, value)| (*name, value.as_str())).collect();
        semio_framework_runtime_language::render(MESSAGES[key][language].as_str(), key, &shown)
    };
    json!({"version": 1, "event": event, "en": say("en"), "de": say("de")})
}

fn said(say: &Say) -> Value {
    let detail = [say.reason.clone(), say.count.map(|count| count.to_string())].into_iter().flatten().collect::<Vec<_>>().join(", ");
    let event = match say.event { "blocked" => "blocked", "repaired" => "repaired", "error" => "error", _ => "applied" };
    note(event, "git.say", &[("event", say.event.to_owned()), ("detail", if detail.is_empty() { String::new() } else { format!(" ({detail})") })])
}

/// 🌿️ The git state of one daemon: the stage register, the retry cadence of its publication and the health checks.
pub struct Glue {
    stage: Stage,
    runner: Process,
    signature: Option<String>,
    poll_at: u64,
    retry_at: u64,
    attempts: u64,
    check_at: u64,
    heal_at: u64,
    stage_heal: u64,
    shallow_at: u64,
    shallow: bool,
    broken: Option<&'static str>,
    heal: Option<HealSweep>,
    noted: BTreeSet<String>,
    full: bool,
    reap_at: u64,
    reaping: Option<Receiver<ReapPass>>,
}

impl Glue {
    /// 🌿️ A glue that starts its checks one interval after `now`.
    pub fn new(now: u64) -> Self {
        Self { stage: Stage::default(), runner: Process, signature: None, poll_at: 0, retry_at: 0, attempts: 0, check_at: 0, heal_at: now + HEAL_MILLISECONDS, stage_heal: now + STAGE_HEAL_MILLISECONDS, shallow_at: 0, shallow: false, broken: None, heal: None, noted: BTreeSet::new(), full: false, reap_at: 0, reaping: None }
    }

    /// 🔁️ Whether a repair asks for a full walk; asking again clears the request.
    pub fn take_full(&mut self) -> bool { std::mem::take(&mut self.full) }

    /// 🩺️ The git state of the worktree as an attestation reports it.
    pub fn state(&self, replica: &Replica, cancelled: &dyn Fn() -> bool) -> GitState { self.stage.git_state(&self.runner, &replica.settings.worktree, Observer::Observe, cancelled) }

    fn forward(host: &Hosted<'_>, emit: &mut dyn FnMut(Value)) { for say in host.said.borrow_mut().drain(..) { emit(said(&say)); } }

    fn publish_stage(&mut self, replica: &mut Replica, emit: &mut dyn FnMut(Value), cancelled: &dyn Fn() -> bool) -> bool {
        let modeless = replica.settings.modeless;
        let host = Hosted::new(replica);
        let settled = (|| {
            if !modeless && host.server() {
                let attempted = Cell::new(false);
                let prepare = |oids: &[String], paths: &[String]| { attempted.set(true); host.prepare_stage_inputs(oids, paths).unwrap_or(false) };
                let first = self.stage.publish(&self.runner, &host, Some(&prepare), cancelled);
                if !first.waiting { return true; }
                if attempted.get() { return false; }
            }
            !self.stage.publish(&self.runner, &host, None, cancelled).waiting
        })();
        Self::forward(&host, emit);
        settled
    }

    /// 📮️ Publishes the stage when the index changed, then again with a growing delay until it settled.
    pub fn publish(&mut self, replica: &mut Replica, now: u64, emit: &mut dyn FnMut(Value), cancelled: &dyn Fn() -> bool) {
        if now < self.poll_at { return; }
        self.poll_at = now + crate::pace("hotMilliseconds");
        let signature = index_signature(&replica.settings.worktree);
        if self.signature.as_deref() != Some(signature.as_str()) { self.signature = Some(signature); self.retry_at = now; self.attempts = 0; }
        if now < self.retry_at { return; }
        let settled = self.publish_stage(replica, emit, cancelled);
        self.attempts += 1;
        self.retry_at = if settled { FOREVER } else { now + stage_retry_delay(self.attempts) };
    }

    /// 🧩️ Applies the stage registers of the archivist once its journal is read to the end.
    pub fn apply(&mut self, replica: &mut Replica, emit: &mut dyn FnMut(Value), cancelled: &dyn Fn() -> bool) {
        let archivist = format!("{}-server", replica.settings.group);
        if replica.capped.contains(&archivist) { return; }
        let host = Hosted::new(replica);
        let result = self.stage.apply(&self.runner, &host, None, cancelled);
        Self::forward(&host, emit);
        if result.applied > 0 { self.full = true; }
    }

    fn once(&mut self, key: &str, event: &str, message: &str, variables: &[(&str, String)], emit: &mut dyn FnMut(Value)) {
        if self.noted.insert(key.to_owned()) { emit(note(event, message, variables)); }
    }

    /// 🧹️ Every minute, on a thread of its own so the loop never waits for `ps`, `lsof` or git: ends the git file system monitor daemons of the machine that do not serve and the older ones git started twice for one repo (`daemons::reap`, the `Reaping` rule of the daemons schema), and says each ended daemon as a repair.
    fn reap_daemons(&mut self, now: u64, emit: &mut dyn FnMut(Value)) {
        if let Some(receiver) = &self.reaping {
            match receiver.try_recv() {
                Ok(pass) => {
                    for (repo, pid, reason) in pass.reaped { emit(note("repaired", "git.fsmonitor-reaped", &[("reason", reason.name().to_owned()), ("pid", pid.to_string()), ("repo", repo)])); }
                    self.reaping = None;
                }
                Err(TryRecvError::Disconnected) => self.reaping = None,
                Err(TryRecvError::Empty) => {}
            }
        }
        if self.reaping.is_some() || now < self.reap_at || cfg!(windows) { return; }
        self.reap_at = now + daemons::reaping_milliseconds("checkMilliseconds");
        let (sender, receiver) = channel();
        let (settle, confirm, grace) = (daemons::reaping_milliseconds("settleMilliseconds"), daemons::reaping_milliseconds("confirmMilliseconds"), daemons::reaping_milliseconds("graceMilliseconds"));
        if std::thread::Builder::new().name("fsmonitor-reap".to_owned()).spawn(move || { let _ = sender.send(daemons::reap(&SystemReapPorts, settle, confirm, grace, &|| false)); }).is_ok() { self.reaping = Some(receiver); }
    }

    /// 🩺️ On every turn the paced drain of loose objects a kept pack holds (`drain_loose_step`); every thirty seconds: whether git can read the repository (repairing a config it cannot parse and a shallow marker), the stage health, and the sweep of the shared git paths every ten minutes or at once when something is wrong.
    pub fn watch(&mut self, replica: &mut Replica, now: u64, emit: &mut dyn FnMut(Value), cancelled: &dyn Fn() -> bool) {
        let worktree = replica.settings.worktree.clone();
        self.reap_daemons(now, emit);
        if !matches!(replica.manifest.get(".git/HEAD").map(|entry| &entry.operation), Some(semio_framework_replica_journal::event::Operation::Put { .. })) { self.heal = None; return; }
        if let Some(step) = replica.drain_loose_step(now).filter(|step| step.drained > 0) { emit(note("progress", "git.loose-drained", &[("count", step.drained.to_string()), ("done", replica.loose.drained.to_string()), ("total", replica.loose.witness.objects().to_string())])); }
        if let Some(sweep) = self.heal.as_mut() {
            if replica.heal_slice(sweep, HEAL_SLICE_ROWS, cancelled) {
                let queued = sweep.queued;
                self.heal = None;
                if queued > 0 { self.full = true; emit(note("repaired", "git.repaired", &[("reason", "sweep".to_owned()), ("count", queued.to_string())])); }
            }
        }
        if now < self.check_at { return; }
        self.check_at = now + CHECK_MILLISECONDS;
        let mut reason = git_broken(&self.runner, &worktree, cancelled).map(|broken| broken.name());
        if reason == Some("config-unreadable") && repair_git_config(&self.runner, &worktree, now, cancelled) {
            emit(note("repaired", "git.repaired", &[("reason", "git-config".to_owned()), ("count", "0".to_owned())]));
            reason = git_broken(&self.runner, &worktree, cancelled).map(|broken| broken.name());
        }
        if self.broken.is_some() && self.broken != reason { self.noted.remove(&format!("broken:{}", self.broken.unwrap_or_default())); emit(note("repaired", "git.repaired", &[("reason", "git-sound".to_owned()), ("count", "0".to_owned())])); }
        self.broken = reason;
        if now >= self.shallow_at {
            let shallow = worktree.join(".git").join("shallow").exists() && !repair_git_shallow(&self.runner, &worktree, now, cancelled);
            if shallow { self.shallow_at = now + HEAL_MILLISECONDS; self.once("shallow", "blocked", "git.shallow", &[], emit); }
            else if self.shallow { self.noted.remove("shallow"); emit(note("repaired", "git.repaired", &[("reason", "git-shallow".to_owned()), ("count", "0".to_owned())])); }
            self.shallow = shallow;
        }
        let unstaged = !worktree.join(".git").join("index").exists();
        let stage = stage_health(&worktree);
        let waiting_for_objects = stage.reason.as_deref() == Some("objects-missing") && now >= self.stage_heal;
        if reason.is_none() && !unstaged && !waiting_for_objects {
            if self.heal.is_none() && now >= self.heal_at { self.heal = Some(replica.heal_begin()); self.heal_at = now + HEAL_MILLISECONDS; }
            return;
        }
        self.heal = None;
        if stage.reason.as_deref() == Some("objects-missing") { self.stage_heal = now + HEAL_MILLISECONDS; }
        if let Some(name) = reason { self.once(&format!("broken:{name}"), "blocked", "git.broken", &[("reason", name.to_owned())], emit); }
        self.heal_at = now + HEAL_MILLISECONDS;
        let queued = replica.heal_git(cancelled);
        if unstaged { self.publish_stage(replica, emit, cancelled); }
        if queued > 0 { self.full = true; emit(note("repaired", "git.repaired", &[("reason", reason.unwrap_or("stage").to_owned()), ("count", queued.to_string())])); }
    }
}
