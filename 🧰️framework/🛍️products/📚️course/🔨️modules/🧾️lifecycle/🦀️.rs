//! 🧾️ The learner lifecycle as pure `decide`/`evolve` pairs, shared by both cores; the proctor wraps
//! them in framework deciders. One handle actor per handle key registers a pseudonym or name exactly
//! once; one learner actor per learner owns its registration (directly when anonymous), runs, opened
//! tasks, answers, submissions and badges.
//!
//! A run is started at a challenge that stays fixed for it; starting the quiz at another challenge
//! voids its open run. The device keeps the time: `start-run`, `open-task` and `record-answer` carry
//! the instant the learner acted. A decision lowers every claim to [`CLOCK_LEAD`](crate::challenge::CLOCK_LEAD) past the decision
//! time and raises it to its floor ([`acted`]: 0 for the start, the run's start for an opening and
//! an untimed answer, the task's opening for a timed answer) before it applies the limit of a timed
//! task to those instants alone. A device decides at its own clock, so its claims never meet the
//! lead: the deputy on the device and the proctor at delivery decide alike whatever the delay, as
//! long as the device's clock runs less than the lead ahead of the proctor's; a claim dated further
//! ahead buys no time. Every other `at` is the decision time.
//!
//! Every decision first holds the command to its id and slug shapes (`id-invalid`), so no malformed id
//! reaches an event, and to the caps of [`Limits`], so no stream grows without bound. A claimed handle
//! is recalled by a read, never by a command: recalling writes nothing.
//!
//! @see ../../🧬️schema/🔣️.json — `Command`, `Event`, `Rejection`, `Limits`
//! @see ../⛰️challenge/🦀️.rs — the rules of a challenge and the instant a learner acted
//! @see ../🧾️lifecycle/🟦️.ts — the TypeScript twin

use crate::badges::earned_badges;
use crate::challenge::{acted, challenge_rules};
use crate::randomness::run_seed;
use crate::schema::{Answer, BadgeAward, Course, Challenge, Command, Event, Id, Identity, Limits, Quiz, Rejection, RunResult, RunStatus, Slug, Timestamp};
use crate::scoring::score_run;
use crate::sheet::sheet_of;
use crate::validation::{answer_rejection, command_rejection, normalize_handle};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// 🎬️ The outcome of one decision: the events to commit, or why the command is refused.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Decision {
    Events(Vec<Event>),
    Rejection(Rejection),
}

/// 📇️ One handle key and the learner holding it, once claimed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandleState {
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holder: Option<Id>,
}

/// 🌾️ A handle key nobody claimed yet.
pub fn empty_handle_state(key: &str) -> HandleState {
    HandleState { key: key.to_string(), holder: None }
}

/// 🚧️ `roster-full` once a proctor holds its cap of learners: the check a registration passes before
/// it is decided.
pub fn registration_rejection(learners: u64, limits: &Limits) -> Option<Rejection> {
    (learners >= limits.learners).then_some(Rejection::RosterFull)
}

/// 🛂️ Register the command's learner under a free handle; refuse a handle outside the policy or of
/// another key (`handle-invalid`), an anonymous identity (it has no handle), a claimed handle
/// (`handle-claimed`) and any other command (`id-invalid` when malformed, else `handle-invalid`).
pub fn decide_handle(state: &HandleState, command: &Command, now: Timestamp) -> Decision {
    if let Some(malformed) = command_rejection(command) {
        return Decision::Rejection(malformed);
    }
    let Command::IdentifyLearner { learner, identity: Identity::Pseudonym { handle } | Identity::Name { handle }, .. } = command else {
        return Decision::Rejection(Rejection::HandleInvalid);
    };
    let Some(normalized) = normalize_handle(handle).filter(|normalized| normalized.key == state.key) else {
        return Decision::Rejection(Rejection::HandleInvalid);
    };
    if state.holder.is_some() {
        return Decision::Rejection(Rejection::HandleClaimed);
    }
    let identity = match command {
        Command::IdentifyLearner { identity: Identity::Name { .. }, .. } => Identity::Name { handle: normalized.display },
        _ => Identity::Pseudonym { handle: normalized.display },
    };
    Decision::Events(vec![Event::LearnerRegistered { learner: learner.clone(), identity, at: now }])
}

/// 🗳️ Fold a handle event: the learner registered under a pseudonym or name holds the handle from
/// then on.
pub fn evolve_handle(state: &mut HandleState, event: &Event) {
    if let Event::LearnerRegistered { learner, identity: Identity::Pseudonym { .. } | Identity::Name { .. }, .. } = event {
        state.holder = Some(learner.clone());
    }
}

/// 🏃️ One run of a learner as the learner actor remembers it: its challenge, `recorded` counting every
/// answer recorded, also the replaced ones, `answered` the instant of the answer each task holds (a
/// command older than it is superseded, see [`record_answer`]), and `opened` holding when each opened task of a timed run
/// was opened (empty on an untimed run).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RunState {
    pub run: Id,
    pub quiz: Slug,
    pub challenge: Challenge,
    pub revision: String,
    pub seed: u32,
    pub status: RunStatus,
    pub answers: BTreeMap<Slug, Answer>,
    pub recorded: u64,
    pub answered: BTreeMap<Slug, Timestamp>,
    pub opened: BTreeMap<Slug, Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<RunResult>,
    pub started_at: Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub submitted_at: Option<Timestamp>,
}

/// 🎒️ The learner actor's state: identity once registered, runs in start order and badges in award
/// order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LearnerState {
    pub learner: Id,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<Identity>,
    pub runs: Vec<RunState>,
    pub badges: Vec<BadgeAward>,
}

impl LearnerState {
    /// 🔦️ The run with id `run`.
    pub fn run(&self, run: &str) -> Option<&RunState> {
        self.runs.iter().find(|candidate| candidate.run == run)
    }

    fn run_mut(&mut self, run: &str) -> Option<&mut RunState> {
        self.runs.iter_mut().find(|candidate| candidate.run == run)
    }
}

/// 🫥️ The state of a learner nothing has happened to yet.
pub fn empty_learner_state(learner: &str) -> LearnerState {
    LearnerState { learner: learner.to_string(), identity: None, runs: Vec::new(), badges: Vec::new() }
}

/// 🚚️ A quiz as the proctor loaded it, with its revision (SHA-256 of the file bytes).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LoadedQuiz {
    pub quiz: Quiz,
    pub revision: String,
}

/// 🌐️ What a learner decision may read besides the state: the decision time, the course, its quizzes
/// by id and the caps.
#[derive(Clone, Copy, Debug)]
pub struct LearnerContext<'a> {
    pub now: Timestamp,
    pub course: &'a Course,
    pub quizzes: &'a BTreeMap<Slug, LoadedQuiz>,
    pub limits: &'a Limits,
}

/// 🧑‍⚖️ Decide a command of this learner: the registration of an anonymous learner, `start-run`,
/// `open-task`, `record-answer` or `submit-run`. A command of malformed ids is `id-invalid`, a command
/// of another learner `unknown-learner`. Starting a run under an id the learner already used is
/// refused with `run-open` or `run-closed`; starting a quiz whose open run has the same challenge with
/// `run-open`, while another challenge voids that run; a start beyond the caps of runs started (open,
/// submitted or voided) with `runs-exhausted`. Opening a task twice is `already-opened`. A timed
/// run takes an answer only for an opened task (`task-unopened`) within its seconds (`time-up`) and is
/// submitted whatever is answered, as is every other run: what is missing scores as a miss and the
/// points are those of the tasks already answered. Events are addressed to `state.learner`.
pub fn decide_learner(state: &LearnerState, command: &Command, context: &LearnerContext<'_>) -> Decision {
    if let Some(malformed) = command_rejection(command) {
        return Decision::Rejection(malformed);
    }
    if *command.learner() != state.learner {
        return Decision::Rejection(Rejection::UnknownLearner);
    }
    let outcome = match command {
        Command::IdentifyLearner { identity, .. } => register(state, identity, context),
        Command::StartRun { run, quiz, challenge, at, origin, .. } => start_run(state, run, quiz, *challenge, *at, origin, context),
        Command::OpenTask { run, task, at, .. } => open_task(state, run, task, *at, context),
        Command::RecordAnswer { run, task, answer, at, .. } => record_answer(state, run, task, answer, *at, context),
        Command::SubmitRun { run, .. } => submit_run(state, run, context),
    };
    outcome.map_or_else(Decision::Rejection, Decision::Events)
}

fn register(state: &LearnerState, identity: &Identity, context: &LearnerContext<'_>) -> Result<Vec<Event>, Rejection> {
    if *identity != Identity::Anonymous {
        return Err(Rejection::HandleInvalid);
    }
    if state.identity.is_some() {
        return Err(Rejection::LearnerExists);
    }
    Ok(vec![Event::LearnerRegistered { learner: state.learner.clone(), identity: Identity::Anonymous, at: context.now }])
}

fn start_run(state: &LearnerState, run: &Id, quiz: &Slug, challenge: Challenge, at: Timestamp, origin: &Option<Id>, context: &LearnerContext<'_>) -> Result<Vec<Event>, Rejection> {
    if state.identity.is_none() {
        return Err(Rejection::UnknownLearner);
    }
    let current = context.quizzes.get(quiz).ok_or(Rejection::UnknownQuiz)?;
    if let Some(existing) = state.run(run) {
        return Err(if existing.status == RunStatus::Open { Rejection::RunOpen } else { Rejection::RunClosed });
    }
    let open = state.runs.iter().find(|candidate| candidate.quiz == *quiz && candidate.status == RunStatus::Open);
    if open.is_some_and(|open| open.revision == current.revision && open.challenge == challenge) {
        return Err(Rejection::RunOpen);
    }
    if state.runs.len() as u64 >= context.limits.runs || state.runs.iter().filter(|candidate| candidate.quiz == *quiz).count() as u64 >= context.limits.runs_per_quiz {
        return Err(Rejection::RunsExhausted);
    }
    let attempt = state.runs.iter().filter(|previous| previous.quiz == *quiz && previous.revision == current.revision).count() as u32;
    let seed_learner = origin.as_ref().unwrap_or(&state.learner);
    let seed = if current.quiz.tasks.iter().any(|task| task.pool().is_some()) { (run_seed(&format!("{seed_learner}:{quiz}")) & 0xffff0000) | (attempt & 65535) } else { run_seed(run) };
    let started = Event::RunStarted { learner: state.learner.clone(), run: run.clone(), quiz: quiz.clone(), challenge, revision: current.revision.clone(), seed, at: acted(at, 0, context.now) };
    Ok(match open {
        Some(open) => vec![Event::RunVoided { learner: state.learner.clone(), run: open.run.clone(), at: context.now }, started],
        None => vec![started],
    })
}

fn open_run<'a>(state: &'a LearnerState, run: &Id) -> Result<&'a RunState, Rejection> {
    let found = state.run(run).ok_or(Rejection::UnknownRun)?;
    if found.status == RunStatus::Open {
        Ok(found)
    } else {
        Err(Rejection::RunClosed)
    }
}

fn current_quiz<'a>(found: &RunState, context: &LearnerContext<'a>) -> Option<&'a Quiz> {
    context.quizzes.get(&found.quiz).filter(|current| current.revision == found.revision).map(|current| &current.quiz)
}

fn open_task(state: &LearnerState, run: &Id, task: &Slug, at: Timestamp, context: &LearnerContext<'_>) -> Result<Vec<Event>, Rejection> {
    let found = open_run(state, run)?;
    let quiz = current_quiz(found, context).ok_or(Rejection::QuizRevised)?;
    if !challenge_rules(found.challenge).timed {
        return Err(Rejection::RunUntimed);
    }
    if !sheet_of(quiz, found.seed, found.challenge).tasks.iter().any(|candidate| candidate.id() == task) {
        return Err(Rejection::UnknownTask);
    }
    if found.opened.contains_key(task) {
        return Err(Rejection::AlreadyOpened);
    }
    Ok(vec![Event::TaskOpened { learner: state.learner.clone(), run: run.clone(), task: task.clone(), at: acted(at, found.started_at, context.now) }])
}

/// ✍️ Records an answer at the instant the learner made it. The instant orders the answers of one task: a
/// command older than the answer the task holds, or the same answer again at the same instant, is
/// superseded: it is accepted, changes nothing and records no event, so a retry, a request that hung and
/// lands late, or another device of the learner never overwrites a newer answer. A different answer at the
/// very same instant (only reachable when both claims were raised to the same floor or lowered to the same
/// lead) is the later arrival.
fn record_answer(state: &LearnerState, run: &Id, task: &Slug, answer: &Answer, at: Timestamp, context: &LearnerContext<'_>) -> Result<Vec<Event>, Rejection> {
    let found = open_run(state, run)?;
    let quiz = current_quiz(found, context).ok_or(Rejection::QuizRevised)?;
    if found.recorded >= context.limits.answers_per_run {
        return Err(Rejection::AnswersExhausted);
    }
    let sheet = sheet_of(quiz, found.seed, found.challenge);
    let sheet_task = sheet.tasks.iter().find(|candidate| candidate.id() == task).ok_or(Rejection::UnknownTask)?;
    let opened = if challenge_rules(found.challenge).timed { *found.opened.get(task).ok_or(Rejection::TaskUnopened)? } else { found.started_at };
    let at = acted(at, opened, context.now);
    if found.answered.get(task).is_some_and(|held| *held > at || (*held == at && found.answers.get(task) == Some(answer))) {
        return Ok(Vec::new());
    }
    if sheet_task.seconds().is_some_and(|seconds| at.saturating_sub(opened) > seconds.saturating_mul(1000)) {
        return Err(Rejection::TimeUp);
    }
    if let Some(rejection) = answer_rejection(sheet_task, answer) {
        return Err(rejection);
    }
    Ok(vec![Event::AnswerRecorded { learner: state.learner.clone(), run: run.clone(), task: task.clone(), answer: answer.clone(), at }])
}

fn submit_run(state: &LearnerState, run: &Id, context: &LearnerContext<'_>) -> Result<Vec<Event>, Rejection> {
    let found = open_run(state, run)?;
    let learner = &state.learner;
    let Some(quiz) = current_quiz(found, context) else {
        return Ok(vec![Event::RunVoided { learner: learner.clone(), run: run.clone(), at: context.now }]);
    };
    let sheet = sheet_of(quiz, found.seed, found.challenge);
    let result = score_run(quiz, &sheet, &found.answers).ok_or(Rejection::RunIncomplete)?;
    let results: Vec<&RunResult> = state.runs.iter().filter_map(|candidate| candidate.result.as_ref()).chain([&result]).collect();
    let held: BTreeSet<Slug> = state.badges.iter().map(|award| award.badge.clone()).collect();
    let quizzes: Vec<&Quiz> = context.quizzes.values().map(|current| &current.quiz).collect();
    let earned = earned_badges(&context.course.badges, &quizzes, &results, &held);
    let mut events = vec![Event::RunSubmitted { learner: learner.clone(), run: run.clone(), result, at: context.now }];
    events.extend(earned.into_iter().map(|badge| Event::BadgeAwarded { learner: learner.clone(), badge, run: run.clone(), at: context.now }));
    Ok(events)
}

/// 🔁️ Fold one fact of this learner into the state; facts of other learners are ignored.
pub fn evolve_learner(state: &mut LearnerState, event: &Event) {
    if *event.learner() != state.learner {
        return;
    }
    match event {
        Event::LearnerRegistered { identity, .. } => state.identity = Some(identity.clone()),
        Event::RunStarted { run, quiz, challenge, revision, seed, at, .. } => {
            state.runs.push(RunState { run: run.clone(), quiz: quiz.clone(), challenge: *challenge, revision: revision.clone(), seed: *seed, status: RunStatus::Open, answers: BTreeMap::new(), recorded: 0, answered: BTreeMap::new(), opened: BTreeMap::new(), result: None, started_at: *at, submitted_at: None });
        }
        Event::RunVoided { run, .. } => {
            if let Some(found) = state.run_mut(run) {
                found.status = RunStatus::Voided;
            }
        }
        Event::TaskOpened { run, task, at, .. } => {
            if let Some(found) = state.run_mut(run) {
                found.opened.insert(task.clone(), *at);
            }
        }
        Event::AnswerRecorded { run, task, answer, at, .. } => {
            if let Some(found) = state.run_mut(run) {
                found.answers.insert(task.clone(), answer.clone());
                found.answered.insert(task.clone(), *at);
                found.recorded += 1;
            }
        }
        Event::RunSubmitted { run, result, at, .. } => {
            if let Some(found) = state.run_mut(run) {
                found.status = RunStatus::Submitted;
                found.result = Some(result.clone());
                found.submitted_at = Some(*at);
            }
        }
        Event::BadgeAwarded { badge, run, at, .. } => state.badges.push(BadgeAward { badge: badge.clone(), run: run.clone(), at: *at }),
    }
}

