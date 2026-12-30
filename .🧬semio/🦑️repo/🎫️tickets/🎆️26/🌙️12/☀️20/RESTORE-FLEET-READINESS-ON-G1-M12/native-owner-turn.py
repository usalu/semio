"""🛑 Generate an unapplied native owner-turn hold patch from verified local inputs."""

import difflib
import hashlib
import json
from pathlib import Path

ticket = Path(__file__).parent
root = Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica')
draft = ticket / 'native-hold-draft.py'
script = draft.read_text()
prefix, suffix = script.split('diff, digests = [], {}', 1)
scope = {'__file__': str(draft)}
exec(compile(prefix, str(draft), 'exec'), scope)
change = scope['change']
changes = scope['changes']

base = '🧱️engine-base/🦀️.rs'
start = changes[root / base][1].index('/// 🛑️ Whether the durable operator marker')
end = changes[root / base][1].index('/// 🚫️ Why an engine step did not complete.', start)
old = changes[root / base][1][start:end]
new = '''/// 🛑️ Reads the operator request as a closed, bounded record.
pub fn publication_marker(worktree: &std::path::Path) -> semio_framework_replica_lock::publication_fence::Marker {
    use semio_framework_replica_lock::publication_fence::Marker;
    use std::io::Read;
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Hold { version: u64, held: bool }
    let path = worktree.join(".cache").join("f").join("publication-hold.json");
    match std::fs::symlink_metadata(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Marker::Missing,
        Err(_) => return Marker::Invalid,
        Ok(meta) if !meta.file_type().is_file() || meta.len() > 4096 => return Marker::Invalid,
        Ok(_) => {}
    }
    let mut bytes = Vec::new();
    if std::fs::File::open(path).and_then(|file| file.take(4097).read_to_end(&mut bytes)).is_err() || bytes.len() > 4096 { return Marker::Invalid; }
    match serde_json::from_slice::<Hold>(&bytes) {
        Ok(marker) if marker.version == 1 && marker.held => Marker::Held,
        Ok(marker) if marker.version == 1 => Marker::Off,
        _ => Marker::Invalid,
    }
}

/// 🔐️ Publication is held by either the durable latch or the current request.
pub fn publication_held(worktree: &std::path::Path) -> bool {
    use semio_framework_replica_lock::publication_fence::{FenceStorage, FileFence, Marker};
    if !matches!(FileFence::new(worktree).latched(), Ok(false)) { return true; }
    matches!(publication_marker(worktree), Marker::Held | Marker::Invalid)
}

'''
change(base, old, new)
change('🧱️engine-base/📦️packages/🦀️rust/Cargo.toml', '[dependencies]\n', '[dependencies]\nsemio-framework-replica-lock = { path = "../../../🔒️lock/📦️packages/🦀️rust" }\n')
change('🔒️lock/🦀️.rs', '#[path = "🩺️health/🦀️.rs"]\n', '#[path = "🚧️publication-fence/🦀️.rs"]\npub mod publication_fence;\n#[path = "🩺️health/🦀️.rs"]\n')

kernel = (ticket / 'native-hold-fence.rs').read_text()
storage = (ticket / 'native-hold-file-fence.rs').read_text()
kernel = kernel.replace('at_drained_boundary', 'at_owner_turn_boundary').replace('Acknowledged', 'Latched')
kernel = kernel.replace('Evaluates a marker at an already exclusively owned, drained publisher boundary.', 'Evaluates a request between this owner’s serialized publication turns; it proves no other owner drained.')
kernel = kernel.replace('        Marker::Invalid => Ok(Decision::Held),\n        Marker::Held => {', '        Marker::Invalid | Marker::Held => {')
kernel = kernel.replace('        assert_eq!(at_owner_turn_boundary(&mut disk, Marker::Invalid).unwrap(), Decision::Held);\n        disk.fail_write = true;', '        assert_eq!(at_owner_turn_boundary(&mut disk, Marker::Invalid).unwrap(), Decision::Latched);\n        let mut disk = Store::default();\n        disk.fail_write = true;')
storage = storage.replace('at_drained_boundary', 'at_owner_turn_boundary').replace('Acknowledged', 'Latched')
module = root / '🔒️lock/🚧️publication-fence/🦀️.rs'
if module.exists():
    raise RuntimeError('new module target exists')

daemon = '🏃️daemon/🦀️.rs'
change(daemon, '    while !cancelled() && !supervision.restarting() {\n        let now = wall_ms();', '''    let mut publication_fence = semio_framework_replica_lock::publication_fence::FileFence::new(&worktree);
    while !cancelled() && !supervision.restarting() {
        let marker = semio_framework_replica_engine_base::publication_marker(&worktree);
        semio_framework_replica_lock::publication_fence::at_owner_turn_boundary(&mut publication_fence, marker)
            .map_err(|error| format!("publication hold latch failed: {error}"))?;
        let now = wall_ms();''')
change(daemon, '        if !replica.probation_breaches.is_empty() {', '        if !semio_framework_replica_engine_base::publication_held(&worktree) && !replica.probation_breaches.is_empty() {')

parts, digests = [], {}
for path, (before, after) in changes.items():
    if path.read_bytes() != before:
        raise RuntimeError(f'source changed: {path}')
    digests[str(path)] = hashlib.sha256(before).hexdigest()
    parts.extend(difflib.unified_diff(before.decode().splitlines(keepends=True), after.splitlines(keepends=True), fromfile='a/' + str(path), tofile='b/' + str(path)))
contents = kernel + '\n' + storage
parts.extend(difflib.unified_diff([], contents.splitlines(keepends=True), fromfile='/dev/null', tofile='b/' + str(module)))
for path in (draft, ticket / 'native-hold-fence.rs', ticket / 'native-hold-file-fence.rs'):
    digests[str(path)] = hashlib.sha256(path.read_bytes()).hexdigest()
out = ticket / '🗑️generated'
(out / 'native-owner-turn.patch').write_text(''.join(parts))
(out / 'native-owner-turn-input-sha256.json').write_text(json.dumps(digests, ensure_ascii=False, indent=2) + '\n')
print('native owner-turn patch generated; inputs:', len(digests))
