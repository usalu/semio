#!/usr/bin/env python3
"""🚿️ The replay's retiring owner is closed a grant's worth per settlement instead of one node:
apply.py --root <tree> [--check]."""
import pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index('--root') + 1])
check = '--check' in sys.argv
RUNTIME = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🏗️initialization/🏃️runtime'
STORE, REPLAY = RUNTIME / '📥️lifted/🏪️store/🦀️.rs', RUNTIME / '📥️lifted/🔁️replay/🦀️.rs'
planned, problems = {}, []


def replace(path, old, new, marker):
    text = planned.get(path, path.read_text())
    if marker in text:
        return
    if text.count(old) != 1:
        problems.append(f'{path.relative_to(root)}: expected one match, found {text.count(old)}: {old[:90]!r}')
        return
    planned[path] = text.replace(old, new)


replace(STORE, '''    pub fn settle_current_retirement_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        semio_os_store_read::settle_close_poll(artifact_retirement_box_close_step(&mut self.close_active,effect.grant().maximum_copy_bytes,effect))
    }
''', '''    pub fn settle_current_retirement_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let first = semio_os_store_read::settle_close_poll(artifact_retirement_box_close_step(&mut self.close_active,effect.grant().maximum_copy_bytes,effect))?;
        keep_closing(&mut self.close_active, first, effect)
    }
''', 'keep_closing(&mut self.close_active, first, effect)')
text = planned.get(STORE, STORE.read_text())
if 'pub fn keep_closing' not in text:
    planned[STORE] = text.rstrip('\n') + '''

/// 🚿️ The most close steps one settlement of a replay's retiring owner spends, so one call stays a short unit of its turn.
pub const ARTIFACT_STORE_REPLAY_RETIREMENT_STEPS: usize = 64;

/// 🚿️ Goes on closing `active` after its `first` step for as long as each next step births nothing and what is left of the
/// call's grant and work funds it; every step runs on the same effect, so the receipt is their sum. A replaced snapshot is
/// one node per step, which made a replay's units grow with the square of its history.
pub fn keep_closing(active: &mut Option<Box<dyn ErasedSnapshotRetirement>>, first: RetainedCloneStep, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
    let grant = effect.grant();
    let mut spent = first.progress();
    if spent == RetainedCloneProgress::default() {
        return Ok(first);
    }
    let mut batched = false;
    for _ in 1..ARTIFACT_STORE_REPLAY_RETIREMENT_STEPS {
        let left = RetainedCloneGrant {
            maximum_items: grant.maximum_items.saturating_sub(spent.copied_items),
            maximum_copy_bytes: grant.maximum_copy_bytes.saturating_sub(spent.copied_bytes),
            maximum_capacity_bytes: grant.maximum_capacity_bytes.saturating_sub(spent.retained_capacity_bytes),
            maximum_release_bytes: grant.maximum_release_bytes.saturating_sub(spent.released_bytes),
            maximum_depth: grant.maximum_depth,
        };
        let Some(owner) = active.as_ref() else { break };
        if left.maximum_items == 0 || effect.remaining_work_units()? < 64 {
            break;
        }
        let demand = semio_os_store_read::artifact_retirement_box_demands(owner, left.maximum_copy_bytes)?;
        if demand.capacity_bytes != 0 || demand.copy_bytes > left.maximum_copy_bytes || demand.release_bytes > left.maximum_release_bytes || demand.depth > left.maximum_depth {
            break;
        }
        let step = semio_os_store_read::settle_close_poll(artifact_retirement_box_close_step(active, left.maximum_copy_bytes, &mut effect.nested(left)))?;
        if step.progress() == RetainedCloneProgress::default() {
            break;
        }
        spent = spent.checked_add(step.progress())?;
        batched = true;
    }
    Ok(if batched { RetainedCloneStep::Progress(spent) } else { first })
}

#[cfg(test)]
#[path = "../../🧪️tests/🚿️close-batch/🦀️.rs"]
mod close_batch_laws;
'''
replace(REPLAY, '''    {semio_framework_value_snapshot_read::settle_close_poll(semio_framework_value_snapshot_read::advance_returned_snapshot_read(&self.read_registry,&mut self.close_active,factory,effect))}
''', '''    {let first=semio_framework_value_snapshot_read::settle_close_poll(semio_framework_value_snapshot_read::advance_returned_snapshot_read(&self.read_registry,&mut self.close_active,factory,effect))?;crate::lifted_store::keep_closing(&mut self.close_active,first,effect)}
''', 'crate::lifted_store::keep_closing')
target = RUNTIME / '🧪️tests/🚿️close-batch/🦀️.rs'
content = (pathlib.Path(__file__).parent / '🦀️.rs').read_text()
if not target.exists() or target.read_text() != content:
    planned[target] = content
if problems:
    sys.exit('\n'.join(problems))
for path, text in planned.items():
    print(('would change ' if check else 'changed ') + str(path.relative_to(root)))
    if not check:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
if not planned:
    print('already applied')
