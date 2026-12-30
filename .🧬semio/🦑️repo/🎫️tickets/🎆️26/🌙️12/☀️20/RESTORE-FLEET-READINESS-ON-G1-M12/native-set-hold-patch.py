"""🧳 Generate an exact-base native set-hold patch without changing the source."""

import difflib
import hashlib
import json
from pathlib import Path

ticket = Path(__file__).parent
source = Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️engine-follow/🧳️sets/🦀️.rs')
before = source.read_bytes()
text = before.decode()

def replace(old, new):
    global text
    if text.count(old) != 1:
        raise ValueError(f'expected one matching source site: {old!r}')
    text = text.replace(old, new, 1)

needle = 'fn delete_state(replica: &impl Follower, member: &Member) -> State {'
replace(needle, '''/// 🅿️ Keeps all known members out of ordinary apply without consuming the set.
fn park_set(replica: &mut impl Follower, id: &str, queue: &std::collections::VecDeque<String>, turn: &mut SetTurn) {
    if let Some((_, members)) = replica.sets().find(id) { for member in members { turn.held.insert(member.path); } }
    for path in queue {
        if replica.manifest().get(path).and_then(|entry| replica.sets().set_of(&entry.hlc)) == Some(id) { turn.held.insert(path.clone()); }
    }
    replica.sets_mut().mark(id, Some(Condition::Held));
}

''' + needle)
needle = '        let id = id.clone();\n        let hlc_ms = '
replace(needle, '''        let id = id.clone();
        if semio_framework_replica_engine_base::publication_held(&replica.settings().worktree) { park_set(replica, &id, queue, &mut turn); continue; }
        let hlc_ms = ''')
needle = '        if !commit_set(&worktree, &id, &files, budget.stop, &|_, _| {}).unwrap_or(false)'
replace(needle, '''        if semio_framework_replica_engine_base::publication_held(&worktree) { park_set(replica, &id, queue, &mut turn); continue; }
        if !commit_set(&worktree, &id, &files, budget.stop, &|_, _| {}).unwrap_or(false)''')
if source.read_bytes() != before:
    raise ValueError('source changed during generation')
patch = ''.join(difflib.unified_diff(before.decode().splitlines(keepends=True), text.splitlines(keepends=True), fromfile='a/' + str(source), tofile='b/' + str(source)))
out = ticket / '🗑️generated'
(out / 'native-set-hold.patch').write_text(patch)
(out / 'native-set-hold-base.json').write_text(json.dumps({'path': str(source), 'baseSha256': hashlib.sha256(before).hexdigest(), 'patchSha256': hashlib.sha256(patch.encode()).hexdigest()}, ensure_ascii=False, indent=2) + '\n')
print('native set hold patch generated')
