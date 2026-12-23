/// 🧭️ Law of the lines of one history, against a reference model written from the rule and not from the product's fold: an
/// acknowledged edit is applied on the active line; a checkout makes a checkpoint's state the active line, which the next
/// edit continues when the line holds nothing later and otherwise leaves for a new line; undo and redo move the cursor;
/// reverted edits and the redo list are shared by every line. The corpus `🔣️.json` is shared with `🟦️.test.ts`. The store is
/// compared after every step, live and after opening its saved pair again by replay and by its head.
#[derive(Clone, Copy, Debug)]
enum LineOperation {
    Add(i32),
    Set(i32),
}

impl LineOperation {
    fn mutation(self) -> DemoMutation {
        match self {
            Self::Add(delta) => add(delta),
            Self::Set(n) => set(n),
        }
    }

    fn fold(self, n: i32) -> i32 {
        match self {
            Self::Add(delta) => n + delta,
            Self::Set(value) => value,
        }
    }
}

/// 🎬️ One step of a history; edits, lines and checkpoints are named by their number in creation order.
#[derive(Clone, Copy, Debug)]
enum LineAction {
    Edit(LineOperation),
    Undo,
    Redo,
    Checkpoint,
    Checkout(usize),
    Revert(usize),
    Restore(usize),
    Alternative,
    Switch(usize),
    Reopen,
}

struct LineEdit {
    operation: LineOperation,
    line: usize,
    withdrawn: bool,
}

/// 🧮️ The reference model: every edit ever authored, the redo list, the edits each checkpoint holds, the checkpoint chain of
/// each line and the head.
struct LineModel {
    edits: Vec<LineEdit>,
    redo: Vec<usize>,
    checkpoints: Vec<std::collections::BTreeSet<usize>>,
    lines: Vec<Vec<usize>>,
    line: usize,
    viewed: Option<usize>,
}

impl LineModel {
    fn new() -> Self {
        Self { edits: Vec::new(), redo: Vec::new(), checkpoints: Vec::new(), lines: vec![Vec::new()], line: 0, viewed: None }
    }

    fn committed(&self, edit: usize) -> bool {
        self.checkpoints.iter().any(|held| held.contains(&edit))
    }

    fn view(&self, viewed: Option<usize>) -> Vec<usize> {
        let at = viewed.or_else(|| self.lines[self.line].last().copied());
        (0..self.edits.len())
            .filter(|&index| {
                let edit = &self.edits[index];
                let held = at.is_some_and(|at| self.checkpoints[at].contains(&index));
                let pending = viewed.is_none() && edit.line == self.line && !self.committed(index);
                !edit.withdrawn && (held || pending)
            })
            .collect()
    }

    fn applied(&self) -> Vec<usize> {
        self.view(self.viewed)
    }

    fn content(&self) -> i32 {
        self.applied().into_iter().fold(0, |n, edit| self.edits[edit].operation.fold(n))
    }

    fn withdrawn(&self) -> Vec<usize> {
        (0..self.edits.len()).filter(|&edit| self.edits[edit].withdrawn).collect()
    }

    fn commit(&mut self) {
        let mut held = self.viewed.or_else(|| self.lines[self.line].last().copied()).map(|at| self.checkpoints[at].clone()).unwrap_or_default();
        held.extend(self.applied());
        self.checkpoints.push(held);
        self.lines[self.line].push(self.checkpoints.len() - 1);
    }

    fn branch(&mut self, at: usize) {
        self.lines.push(vec![at]);
        self.line = self.lines.len() - 1;
    }

    fn author(&mut self, operation: LineOperation) {
        if let Some(at) = self.viewed.take() {
            if self.view(Some(at)) != self.view(None) {
                self.branch(at);
            }
        }
        self.edits.push(LineEdit { operation, line: self.line, withdrawn: false });
        self.redo.clear();
    }

    fn undo(&mut self) -> bool {
        let Some(last) = self.applied().pop() else { return false };
        self.edits[last].withdrawn = true;
        self.redo.push(last);
        true
    }

    /// 🎬️ Takes one step; `false` is a refusal, which changes nothing.
    fn act(&mut self, action: LineAction) -> bool {
        match action {
            LineAction::Edit(operation) => self.author(operation),
            LineAction::Undo => return self.undo(),
            LineAction::Redo => {
                let Some(edit) = self.redo.pop() else { return false };
                self.edits[edit].withdrawn = false;
            }
            LineAction::Checkpoint => {
                if self.applied().into_iter().all(|edit| self.committed(edit)) {
                    return false;
                }
                self.commit();
            }
            LineAction::Checkout(checkpoint) => {
                if !self.lines[self.line].contains(&checkpoint) {
                    self.line = self.lines.iter().position(|chain| chain.contains(&checkpoint)).expect("a listed checkpoint");
                }
                self.viewed = Some(checkpoint);
            }
            LineAction::Revert(edit) => {
                if !self.applied().contains(&edit) {
                    return false;
                }
                while self.applied().last() != Some(&edit) {
                    self.undo();
                }
            }
            LineAction::Restore(edit) => {
                if !self.edits[edit].withdrawn {
                    return false;
                }
                self.author(self.edits[edit].operation);
            }
            LineAction::Alternative => {
                if self.checkpoints.is_empty() {
                    self.commit();
                }
                let at = self.viewed.take().or_else(|| self.lines[self.line].last().copied()).expect("an alternative has a checkpoint to start at");
                self.branch(at);
            }
            LineAction::Switch(line) => {
                self.line = line;
                self.viewed = None;
            }
            LineAction::Reopen => {}
        }
        true
    }
}

/// 🪞️ The store beside the model, with the store's own name of every edit, line and checkpoint the model numbers.
struct LineTwin {
    store: HeadStore,
    edits: Vec<String>,
    lines: Vec<String>,
    checkpoints: Vec<String>,
}

impl LineTwin {
    async fn new() -> Self {
        let store = demo_store("history-lines", Some(0)).await;
        let lines = vec![store.trunk_alternative_id()];
        Self { store, edits: Vec::new(), lines, checkpoints: Vec::new() }
    }

    async fn reopened(&self, by_head: bool) -> HeadStore {
        let files = self.store.snapshot_pack().await.expect("the pair saves");
        let spr = if by_head { files.spr.clone() } else { without_head(&files.spr).await };
        opened(&files.pack, &spr, self.store.local_actor_id().clone()).await
    }

    async fn command(&mut self, command: ArtifactCommand<DemoMutation>) -> Result<CommandReceipt, String> {
        fixture_author(&mut self.store, command).await.map_err(|error| error.to_string())
    }

    async fn author(&mut self, operation: LineOperation) -> Result<(), String> {
        let receipt = self.command(ArtifactCommand::Apply { mutations: vec![operation.mutation()], transaction: None }).await?;
        let edit = receipt.edit_ids.first().cloned().ok_or("the edit is acknowledged and not applied")?;
        if !self.store.applied_edit_ids().iter().any(|applied| *applied == edit) {
            return Err(format!("the acknowledged edit {edit} is not applied"));
        }
        self.edits.push(edit);
        Ok(())
    }

    /// 🎬️ Takes at the store the step the model has just taken, `done` telling whether the model refused it.
    async fn act(&mut self, model: &LineModel, action: LineAction, done: bool) -> Result<(), String> {
        let answer = match action {
            LineAction::Edit(operation) => self.author(operation).await,
            LineAction::Restore(edit) if done => self.author(model.edits[edit].operation).await,
            LineAction::Restore(_) => return Ok(()),
            LineAction::Undo => self.command(ArtifactCommand::Undo).await.map(drop),
            LineAction::Redo => self.command(ArtifactCommand::Redo).await.map(drop),
            LineAction::Checkpoint => self.command(ArtifactCommand::CommitCheckpoint { message: None, authors: Vec::new() }).await.map(drop),
            LineAction::Alternative => self.command(ArtifactCommand::CreateAlternative { name: format!("line {}", self.lines.len()) }).await.map(drop),
            LineAction::Checkout(checkpoint) => self.command(ArtifactCommand::CheckoutCheckpoint { checkpoint_id: self.checkpoints[checkpoint].clone() }).await.map(drop),
            LineAction::Switch(line) => self.command(ArtifactCommand::SwitchAlternative { alternative_id: self.lines[line].clone() }).await.map(drop),
            LineAction::Revert(edit) if done => {
                let mut answer = Ok(());
                while answer.is_ok() && self.store.applied_edit_ids().iter().last() != Some(&self.edits[edit]) {
                    answer = self.command(ArtifactCommand::Undo).await.map(drop);
                }
                answer
            }
            LineAction::Revert(_) => return Ok(()),
            LineAction::Reopen => {
                self.store = self.reopened(true).await;
                Ok(())
            }
        };
        match answer {
            Ok(()) if !done => return Err("the store takes a step the rule refuses".into()),
            Err(error) if done => return Err(format!("the store refuses: {error}")),
            _ => {}
        }
        while self.checkpoints.len() < model.checkpoints.len() {
            let checkpoint = self.store.0.current_checkpoint_id().ok_or("the store names no checkpoint")?.to_string();
            self.checkpoints.push(checkpoint);
        }
        if model.line >= self.lines.len() {
            let line = self.store.active_line_id();
            if self.lines.contains(&line) {
                return Err(format!("the step starts a new line and the store stays on line {:?}", self.lines.iter().position(|known| *known == line)));
            }
            self.lines.push(line);
        }
        Ok(())
    }

    fn differs(&self, store: &HeadStore, model: &LineModel) -> Option<String> {
        let number = |edit: &String| self.edits.iter().position(|known| known == edit);
        let applied = store.applied_edit_ids().iter().map(number).collect::<Vec<_>>();
        let expected = model.applied().into_iter().map(Some).collect::<Vec<_>>();
        let line = self.lines.iter().position(|known| *known == store.active_line_id());
        let shown = (store.snapshot_ref().n, applied, line);
        let wanted = (Some(model.content()), expected, Some(model.line));
        (shown != wanted).then(|| format!("(n, applied, line) is {shown:?}, the rule says {wanted:?}"))
    }

    async fn check(&self, model: &LineModel) -> Result<(), String> {
        if let Some(difference) = self.differs(&self.store, model) {
            return Err(format!("live: {difference}"));
        }
        for (by_head, form) in [(false, "replay"), (true, "head")] {
            if let Some(difference) = self.differs(&self.reopened(by_head).await, model) {
                return Err(format!("opened by {form}: {difference}"));
            }
        }
        Ok(())
    }
}

fn line_corpus() -> serde_json::Value {
    serde_json::from_str(include_str!("🔣️.json")).expect("the history-lines corpus parses")
}

fn line_number(value: &serde_json::Value) -> usize {
    usize::try_from(value.as_u64().expect("a number")).expect("a usize")
}

fn line_delta(value: &serde_json::Value) -> i32 {
    i32::try_from(value.as_i64().expect("an integer")).expect("an i32")
}

fn line_action(step: &serde_json::Value) -> LineAction {
    match step["do"].as_str().expect("a step kind") {
        "edit" => LineAction::Edit(if step["set"].is_null() { LineOperation::Add(line_delta(&step["add"])) } else { LineOperation::Set(line_delta(&step["set"])) }),
        "undo" => LineAction::Undo,
        "redo" => LineAction::Redo,
        "checkpoint" => LineAction::Checkpoint,
        "checkout" => LineAction::Checkout(line_number(&step["checkpoint"])),
        "revert" => LineAction::Revert(line_number(&step["edit"])),
        "restore" => LineAction::Restore(line_number(&step["edit"])),
        "alternative" => LineAction::Alternative,
        "switch" => LineAction::Switch(line_number(&step["to"])),
        "reopen" => LineAction::Reopen,
        kind => panic!("unknown step {kind}"),
    }
}

/// 🧫️ Every corpus case: the model shows what the corpus states and the store shows what the model does. All failing cases
/// are reported together, each at its first differing step.
#[semio_framework_async_macros::async_test]
async fn the_history_lines_corpus_matches_the_store() {
    let corpus = line_corpus();
    let mut failures = Vec::new();
    for case in corpus["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("a case name");
        let mut model = LineModel::new();
        let mut twin = LineTwin::new().await;
        for (position, step) in case["steps"].as_array().expect("steps").iter().enumerate() {
            let action = line_action(step);
            let done = model.act(action);
            assert_eq!(done, !step["refused"].as_bool().unwrap_or(false), "{name} step {position}: the model's refusal");
            assert_eq!(serde_json::json!({ "n": model.content(), "applied": model.applied(), "line": model.line }), step["expect"], "{name} step {position}: the model");
            let mut outcome = twin.act(&model, action, done).await;
            if outcome.is_ok() {
                outcome = twin.check(&model).await;
            }
            if let Err(difference) = outcome {
                failures.push(format!("{name}, step {position} {action:?}: {difference}"));
                break;
            }
        }
    }
    assert!(failures.is_empty(), "{} cases differ:\n{}", failures.len(), failures.join("\n"));
}

/// 🎲️ The step a raw draw stands for in the model's present state, so that a sequence stays valid when steps are cut out.
fn line_resolve(model: &LineModel, (kind, pick): (usize, usize)) -> Option<LineAction> {
    let choose = |choices: Vec<usize>| (!choices.is_empty()).then(|| choices[pick % choices.len()]);
    Some(match kind % 14 {
        0..=3 => LineAction::Edit(LineOperation::Add(i32::try_from(pick % 97).expect("a small delta") + 1)),
        4 => LineAction::Edit(LineOperation::Set(i32::try_from(pick % 50).expect("a small value"))),
        5 => LineAction::Undo,
        6 => LineAction::Redo,
        7 => LineAction::Checkpoint,
        8 => LineAction::Checkout(choose((0..model.checkpoints.len()).collect())?),
        9 => LineAction::Revert(choose(model.applied())?),
        10 => LineAction::Restore(choose(model.withdrawn())?),
        11 => LineAction::Alternative,
        12 => LineAction::Switch(choose((0..model.lines.len()).collect())?),
        _ => LineAction::Reopen,
    })
}

/// 🏃️ Runs one drawn sequence against model and store: the position, the steps taken and the difference of the first failure.
async fn line_failure(draws: &[(usize, usize)]) -> Option<(usize, Vec<LineAction>, String)> {
    let mut model = LineModel::new();
    let mut twin = LineTwin::new().await;
    let mut taken = Vec::new();
    for (position, draw) in draws.iter().enumerate() {
        let Some(action) = line_resolve(&model, *draw) else { continue };
        taken.push(action);
        let done = model.act(action);
        let mut outcome = twin.act(&model, action, done).await;
        if outcome.is_ok() {
            outcome = twin.check(&model).await;
        }
        if let Err(difference) = outcome {
            return Some((position, taken, difference));
        }
    }
    None
}

/// 🎲️ LAW: random histories of every history verb show what the model shows. The first failing seed is shrunk by cutting
/// steps out for as long as the sequence still fails.
#[semio_framework_async_macros::async_test]
async fn random_history_lines_match_the_model() {
    let corpus = line_corpus();
    let steps = line_number(&corpus["random"]["steps"]);
    for seed in corpus["random"]["seeds"].as_array().expect("seeds").iter().map(|seed| seed.as_u64().expect("a seed")) {
        let mut state = seed;
        let mut next = || {
            state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            usize::try_from(state >> 33).expect("31 bits")
        };
        let mut draws = (0..steps).map(|_| (next(), next())).collect::<Vec<_>>();
        let Some((position, mut taken, mut difference)) = line_failure(&draws).await else { continue };
        draws.truncate(position + 1);
        let mut cut = true;
        while cut {
            cut = false;
            let mut index = 0;
            while index < draws.len() {
                let mut shorter = draws.clone();
                shorter.remove(index);
                match line_failure(&shorter).await {
                    Some((_, actions, found)) => {
                        (draws, taken, difference, cut) = (shorter, actions, found, true);
                    }
                    None => index += 1,
                }
            }
        }
        panic!("seed {seed}, shortest failing sequence {taken:?}: {difference}");
    }
}
