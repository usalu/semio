from pathlib import Path
import re

root = Path('🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group')
paths = [root / '🦀️.rs'] + [root / name / '🦀️.rs' for name in (
    '📒️group-decision-journal-record-and-snapshot-capture',
    '🛣️map-commit-recovery-hosts-and-assembly-owners',
    '🧱️map-assembly-open-and-recovery-steps',
    '🚢️map-assembly-commit-and-publication-steps',
    '🛠️map-assembly-recovery-completion',
    '🪪️three-member-decision-operations-codecs-and-testing',
)]
snapshot = 'ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_os_spr::StoreState'
traits = '''/// 🧬️ Capabilities required of a durable Store snapshot.
pub trait DurableStoreSnapshot: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_os_spr::StoreState {}
impl<T: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_os_spr::StoreState> DurableStoreSnapshot for T {}

/// 🛠️ Capabilities required of a durable Store mutation.
pub trait DurableStoreMutation<P>: StoreMutation<P> + ArtifactCanonicalJsonTree + ValueToValue + ValueFromValue + Clone + semio_os_spr::ColdMutation<P> + semio_os_spr::OpBinary + semio_os_spr::OpText + Send + 'static + semio_os_spr::StoreMutationFor<P> {}
impl<P, T> DurableStoreMutation<P> for T where T: StoreMutation<P> + ArtifactCanonicalJsonTree + ValueToValue + ValueFromValue + Clone + semio_os_spr::ColdMutation<P> + semio_os_spr::OpBinary + semio_os_spr::OpText + Send + 'static + semio_os_spr::StoreMutationFor<P> {}

'''
pattern = re.compile(r'(?m)^(\s*)(Parent|Drawing|Value)Mutation: ([^\n,]+),$')
counts = [0, 0]
before = after = 0
if 'pub trait DurableStoreSnapshot:' in paths[0].read_text():
    raise SystemExit('durable Store capability traits already exist')
for path in paths:
    original = path.read_text()
    before += len(original.encode())
    def replace(match):
        indent, role, bounds = match.groups()
        p = role + 'P'
        expected = {f'StoreMutation<{p}>', 'ArtifactCanonicalJsonTree', 'ValueToValue', 'ValueFromValue', 'Clone', f'semio_os_spr::ColdMutation<{p}>', 'semio_os_spr::OpBinary', 'semio_os_spr::OpText', 'Send', "'static", f'semio_os_spr::StoreMutationFor<{p}>'}
        actual = set(bounds.split(' + '))
        if actual != expected:
            return match.group(0)
        counts[1] += 1
        return f'{indent}{role}Mutation: DurableStoreMutation<{p}>,'
    updated = pattern.sub(replace, original)
    count = updated.count(snapshot)
    counts[0] += count
    updated = updated.replace(snapshot, 'DurableStoreSnapshot')
    if path == paths[0]:
        marker = '#[path = "📒️group-decision-journal-record-and-snapshot-capture/🦀️.rs"]'
        assert updated.count(marker) == 1
        updated = updated.replace(marker, traits + marker)
    if updated != original:
        assert path.read_text() == original, f'concurrent edit: {path}'
        path.write_text(updated)
    after += len(updated.encode())
    print(f'{path}: {len(original.encode())} -> {len(updated.encode())}')
print(f'total {before} -> {after}; snapshots {counts[0]}, mutations {counts[1]}')
