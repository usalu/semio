#!/usr/bin/env python3
"""🎡️ The replay initializer takes many replay turns inside one job step, so one admission, receipt and outcome wraps them
all: apply.py --root <tree> [--check] [--remove]."""
import pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index('--root') + 1])
check = '--check' in sys.argv
REPLAY = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🏗️initialization/🔁️replay'
MAIN, LAW = REPLAY / '🦀️.rs', REPLAY / '🧪️tests/🔬️unit/🦀️.rs'
planned, problems = {}, []


def replace(path, old, new, marker):
    text = planned.get(path, path.read_text())
    if marker in text:
        return
    if text.count(old) != 1:
        problems.append(f'{path.relative_to(root)}: expected one match, found {text.count(old)}: {old[:90]!r}')
        return
    planned[path] = text.replace(old, new)


if '--remove' in sys.argv:
    sys.path.insert(0, str(pathlib.Path(__file__).parent))
    from remove import remove
    for path, text in zip((MAIN, LAW), remove(MAIN.read_text(), LAW.read_text())):
        print(('would remove from ' if check else 'removed from ') + str(path.relative_to(root)) if text != path.read_text() else 'nothing to remove in ' + str(path.relative_to(root)))
        if not check:
            path.write_text(text)
    sys.exit()


replace(MAIN, '            phase: Phase::AwaitEnvelope,\n', '            turns_per_step: ARTIFACT_STORE_REPLAY_TURNS_PER_STEP,\n            phase: Phase::AwaitEnvelope,\n', 'turns_per_step: ARTIFACT_STORE_REPLAY_TURNS_PER_STEP,')
text = planned.get(MAIN, MAIN.read_text())
if 'pub turns_per_step: usize,' not in text:
    at = text.find('    pub phase: Phase,\n')
    if at < 0 or text.count('    pub phase: Phase,\n') != 1:
        problems.append('replay initializer: phase field not found once')
    else:
        planned[MAIN] = text[:at] + '    pub turns_per_step: usize,\n' + text[at:]
replace(MAIN, '#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum Phase {', '''/// 🎡️ The most replay turns one job step takes before it lends its outcome, so a stale step clock cannot hold a turn open.
pub const ARTIFACT_STORE_REPLAY_TURNS_PER_STEP: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {''', 'pub const ARTIFACT_STORE_REPLAY_TURNS_PER_STEP')
replace(MAIN, '    pub fn turn(&mut self, cx: &mut StepContext<\'_>) -> Turn {\n', '''    /// 🎡️ Takes replay turns while each moves something and the step's own cancellation, deadline, fuel and grant still admit
    /// one more; every turn charges the same context, so the step's receipt is the sum of its turns. Law:
    /// `a_job_step_takes_many_turns_and_replays_the_same_store`.
    fn turns(&mut self, cx: &mut StepContext<'_>) -> Turn {
        for _ in 1..self.turns_per_step {
            let before = (cx.retained_progress(), cx.original_work_units_spent());
            let turn = self.turn(cx);
            let grant = cx.retained_grant();
            if !matches!(turn, Turn::Yield) || self.original_failure.is_some() || cx.is_cancelled() || cx.should_yield() || grant.maximum_items < 2 || grant.maximum_depth == 0 || (cx.retained_progress(), cx.original_work_units_spent()) == before {
                return turn;
            }
        }
        self.turn(cx)
    }

    pub fn turn(&mut self, cx: &mut StepContext<'_>) -> Turn {
''', 'fn turns(&mut self')
replace(MAIN, '        let turn=self.turn(cx);if let Some(failure)=self.original_failure.take(){return Err(failure)}\n', '        let turn=self.turns(cx);if let Some(failure)=self.original_failure.take(){return Err(failure)}\n', 'let turn=self.turns(cx);')
replace(LAW, '    Initializer::new(envelope, SCHEMA, OperationId(7), Generation(3), ActorId(ACTOR.into()))\n}\n', '''    let mut initializer = Initializer::new(envelope, SCHEMA, OperationId(7), Generation(3), ActorId(ACTOR.into()));
    initializer.turns_per_step = 1;
    initializer
}
''', 'initializer.turns_per_step = 1;')
replace(LAW, '''#[semio_framework_async_macros::async_test]
async fn supersession_replacement_and_withdrawal_are_folded_into_the_replay() {''', '''#[semio_framework_async_macros::async_test]
async fn a_job_step_takes_many_turns_and_replays_the_same_store() {
    let source = source("replay-batch-law", 24, &[(0, Some(10)), (5, Some(4))]).await;
    let mut steps = Vec::new();
    for turns_per_step in [1, semio_os_store_initialization_replay::ARTIFACT_STORE_REPLAY_TURNS_PER_STEP] {
        let mut init = initializer(envelope(&source).await);
        init.turns_per_step = turns_per_step;
        let mut original = ReplayOriginal::new();
        let (mut count, mut spent) = (0usize, RetainedCloneProgress::default());
        loop {
            assert!(count < 100_000, "the replay finishes, stuck at {:?}", init.phase);
            let (outcome, ownership, _) = turn(&mut init, &mut original, WIDE);
            count += 1;
            spent = spent.checked_add(ownership).expect("cumulative receipts do not overflow");
            if outcome == Outcome::Complete {
                break;
            }
            assert!(matches!(outcome, Outcome::Yield | Outcome::Unaffordable), "unexpected {outcome:?}");
        }
        assert_eq!(ArtifactStoreInitializationAuthority::progress(&init), (source.operations as u64, source.operations as u64));
        let mut candidate = ArtifactStoreInitializationAuthority::take_candidate(&mut init).expect("store");
        let replayed = (candidate.snapshot_ref().n, candidate.applied_edit_ids().to_vec(), candidate.content_revision_now());
        retire_store(&mut candidate);
        drop(candidate);
        close_initializer(&mut init, &mut original);
        steps.push((count, spent, replayed));
    }
    let (single, batched) = (&steps[0], &steps[1]);
    assert_eq!(batched.2, single.2, "the batched replay yields the same store");
    assert_eq!((batched.1.retained_capacity_bytes, batched.1.released_bytes), (single.1.retained_capacity_bytes, single.1.released_bytes), "the same allocations are charged");
    assert!(batched.1.copied_bytes <= single.1.copied_bytes && batched.1.copied_items <= single.1.copied_items, "batching charges no more: {:?} against {:?}", batched.1, single.1);
    assert!(batched.0 * 10 <= single.0, "{} job steps against {} single turns", batched.0, single.0);
}

#[semio_framework_async_macros::async_test]
async fn supersession_replacement_and_withdrawal_are_folded_into_the_replay() {''', 'a_job_step_takes_many_turns')
sys.path.insert(0, str(pathlib.Path(__file__).parent))
from upgrade import upgrade
if not problems:
    main, law = upgrade(planned.get(MAIN, MAIN.read_text()), planned.get(LAW, LAW.read_text()))
    if main != MAIN.read_text():
        planned[MAIN] = main
    if law != LAW.read_text():
        planned[LAW] = law
if problems:
    sys.exit('\n'.join(problems))
for path, text in planned.items():
    print(('would change ' if check else 'changed ') + str(path.relative_to(root)))
    if not check:
        path.write_text(text)
if not planned:
    print('already applied')
