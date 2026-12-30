"""🧩 Prepare an unapplied native module patch against the exact shared source."""

from pathlib import Path
import difflib
import hashlib
import json

ticket = Path(__file__).parent
root = Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🔄️engine-refresh')
source = root / '🦀️.rs'
target = root / '🛬️held-inbound/🦀️.rs'
before = source.read_bytes()
if target.exists():
    raise ValueError('target exists')
text = before.decode()
after = text.rstrip('\n') + '\n\n#[path = "🛬️held-inbound/🦀️.rs"]\npub mod held_inbound;\n'
core = (ticket / 'held-inbound-core.rs').read_text()
core += '''
/// 🔎 Observes only local engine state; independent authority and durability remain unproven.
pub fn observe_local(replica: &semio_framework_replica_engine::Replica) -> Evidence {
    Evidence {
        compare_present: replica.compare.is_some(),
        compare_done: replica.compare.as_ref().is_some_and(|state| state.done),
        queue_empty: replica.queue.is_empty(),
        ..Evidence::default()
    }
}
'''
if source.read_bytes() != before:
    raise ValueError('source changed')
patch = ''.join(difflib.unified_diff(text.splitlines(keepends=True), after.splitlines(keepends=True), fromfile='a/' + str(source), tofile='b/' + str(source)))
patch += ''.join(difflib.unified_diff([], core.splitlines(keepends=True), fromfile='/dev/null', tofile='b/' + str(target)))
out = ticket / '🗑️generated'
(out / 'held-inbound-core.patch').write_text(patch)
(out / 'held-inbound-input-sha256.json').write_text(json.dumps({str(source): hashlib.sha256(before).hexdigest(), str(ticket / 'held-inbound-core.rs'): hashlib.sha256(core.encode()).hexdigest()}, ensure_ascii=False, indent=2) + '\n')
print('held inbound core patch generated')
