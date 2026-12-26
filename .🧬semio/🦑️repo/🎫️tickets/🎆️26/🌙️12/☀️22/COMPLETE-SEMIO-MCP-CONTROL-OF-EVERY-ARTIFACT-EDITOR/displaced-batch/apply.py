#!/usr/bin/env python3
"""🚿️ The displaced-owner queue retires a grant's worth per call instead of one item: apply.py --root <tree> [--check]."""
import json, pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index('--root') + 1])
check = '--check' in sys.argv
READ = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️read'
OWNER = READ / '🗑️envelope-genesis-and-displaced-snapshot-retirements'
FILE = OWNER / '🦀️.rs'
planned, problems = {}, []


def replace(path, old, new, marker):
    text = planned.get(path, path.read_text())
    if marker in text:
        return
    if text.count(old) != 1:
        problems.append(f'{path.relative_to(root)}: expected one match, found {text.count(old)}: {old[:90]!r}')
        return
    planned[path] = text.replace(old, new)


replace(FILE, '''    pub fn close_step(&mut self,_body:usize,effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll {
        use semio_framework_value::RetirementPollExit as Exit;
        let result = (|| -> Result<RetainedCloneStep, Exit> {
            let grant = effect.grant();
            let empty''', '''    pub fn close_step(&mut self,_body:usize,effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll {
        let result = self.close_granted(effect);
        semio_framework_value::RetirementPollExit::settle(effect, result)
    }

    /// 🚿️ Spends the call's grant on the queue: after the first step further ones run while each is release-only, funded by what the grant still holds, and below [`DISPLACED_RETIREMENT_UNITS_PER_STEP`].
    fn close_granted(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, semio_framework_value::RetirementPollExit> {
        use semio_framework_value::RetirementPollExit as Exit;
        let grant = effect.grant();
        let mut spent = match self.close_unit(grant, effect)? {
            RetainedCloneStep::Complete(progress) => return Ok(RetainedCloneStep::Complete(progress)),
            RetainedCloneStep::Progress(progress) if progress == RetainedCloneProgress::default() => return Ok(RetainedCloneStep::Progress(progress)),
            RetainedCloneStep::Progress(progress) => progress,
        };
        for _ in 1..DISPLACED_RETIREMENT_UNITS_PER_STEP {
            let left = RetainedCloneGrant {
                maximum_items: grant.maximum_items.saturating_sub(spent.copied_items),
                maximum_copy_bytes: grant.maximum_copy_bytes.saturating_sub(spent.copied_bytes),
                maximum_capacity_bytes: grant.maximum_capacity_bytes.saturating_sub(spent.retained_capacity_bytes),
                maximum_release_bytes: grant.maximum_release_bytes.saturating_sub(spent.released_bytes),
                maximum_depth: grant.maximum_depth,
            };
            if self.owners.is_empty() || !self.follows_within(left)? || effect.remaining_work_units()? < DISPLACED_RELIEF_STEP_WORK {
                break;
            }
            let step = match self.close_unit(left, &mut effect.nested(left)) {
                Ok(step) => step,
                Err(Exit::Pending(_)) => break,
                Err(failed) => return Err(failed),
            };
            let progress = step.progress();
            if progress == RetainedCloneProgress::default() {
                break;
            }
            spent = spent.checked_add(progress)?;
        }
        Ok(RetainedCloneStep::Progress(spent))
    }

    /// 🎫️ Whether the next step may follow another in the same call: it births nothing and what is left of the grant funds it.
    fn follows_within(&self, left: RetainedCloneGrant) -> Result<bool, ValueError> {
        if left.maximum_items == 0 {
            return Ok(false);
        }
        let demand = self.demands(left.maximum_copy_bytes)?;
        Ok(demand.capacity_bytes == 0 && demand.copy_bytes <= left.maximum_copy_bytes && demand.release_bytes <= left.maximum_release_bytes && demand.depth <= left.maximum_depth)
    }

    /// 🪜️ One step of the front owner under `grant`.
    fn close_unit(&mut self, grant: RetainedCloneGrant, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, semio_framework_value::RetirementPollExit> {
        use semio_framework_value::RetirementPollExit as Exit;
            let empty''', 'fn close_granted')
replace(FILE, '''            Ok(RetainedCloneStep::Progress(step.progress()))
        })();
        Exit::settle(effect, result)
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.owners.is_empty()''', '''            Ok(RetainedCloneStep::Progress(step.progress()))
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.owners.is_empty()''', '''            Ok(RetainedCloneStep::Progress(step.progress()))
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.owners.is_empty()''')
replace(FILE, '/// ⛽️ Computational work one displaced-pressure relief step', '''/// 🚿️ The most steps one close of the displaced queue spends, so one call stays a short unit of its turn.
pub const DISPLACED_RETIREMENT_UNITS_PER_STEP: usize = 64;
/// ⛽️ Computational work one displaced-pressure relief step''', 'DISPLACED_RETIREMENT_UNITS_PER_STEP: usize')
text = planned.get(FILE, FILE.read_text())
if 'mod displaced_batch_laws' not in text:
    planned[FILE] = text.rstrip('\n') + '\n\n#[cfg(test)]\n#[path = "🧪️tests/🚿️displaced-batch/🦀️.rs"]\nmod displaced_batch_laws;\n'
here = pathlib.Path(__file__).parent
for name in ('🦀️.rs', '🔣️.json'):
    target = OWNER / '🧪️tests/🚿️displaced-batch' / name
    content = (here / name).read_text()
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
