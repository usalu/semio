from pathlib import Path
import difflib, hashlib, json

base = Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica')
output = Path(__file__).parent / '🗑️generated'
output.mkdir(exist_ok=True)
changes = {}

def change(file, old, new):
    path = base / file
    if path not in changes:
        data = path.read_bytes()
        changes[path] = [data, data.decode()]
    before = changes[path][1]
    if before.count(old) != 1:
        raise RuntimeError(f'{path}: expected one occurrence: {old!r}')
    changes[path][1] = before.replace(old, new, 1)

guard = 'semio_framework_replica_engine_base::publication_held(&self.settings.worktree)'
change('🧱️engine-base/📦️packages/🦀️rust/Cargo.toml', 'serde_json = { workspace = true }', 'serde_json = { workspace = true }\nserde = { workspace = true, features = ["derive"] }')
change('🧱️engine-base/🦀️.rs', '/// 🚫️ Why an engine step did not complete.', '''/// 🛑️ Whether the durable operator marker prevents this replica from publishing.
pub fn publication_held(worktree: &std::path::Path) -> bool {
    use std::io::Read;
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Hold { version: u64, held: bool }
    let path = worktree.join(".cache").join("f").join("publication-hold.json");
    match std::fs::symlink_metadata(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return false,
        Err(_) => return true,
        Ok(meta) if !meta.file_type().is_file() || meta.len() > 4096 => return true,
        Ok(_) => {}
    }
    let mut bytes = Vec::new();
    if std::fs::File::open(path).and_then(|file| file.take(4097).read_to_end(&mut bytes)).is_err() || bytes.len() > 4096 { return true; }
    match serde_json::from_slice::<Hold>(&bytes) { Ok(marker) if marker.version == 1 => marker.held, _ => true }
}

/// 🚫️ Why an engine step did not complete.''')
p = '🔄️engine-refresh/📮️publish/🦀️.rs'
change(p, '    fn publish_all(&mut self) -> Result<Report, Error> {\n        if self.publish_blocked()', f'    fn publish_all(&mut self) -> Result<Report, Error> {{\n        if {guard} || self.publish_blocked()')
for name in ('publish_paths', 'publish_new_paths'):
    old = f'    fn {name}(&mut self, paths: &[String]) -> Result<Report, Error> {{\n'
    change(p, old, old + f'        if {guard} {{ return Ok(Report {{ retry: paths.to_vec(), ..Report::default() }}); }}\n')
old = '            self.settings.mutate("append", || Ok(append_events_marked'
change(p, old, f'            if {guard} {{ report.retry.extend(paths.iter().cloned()); return Ok(report); }}\n' + old)
old = '    fn publish_reasserted(&mut self) -> Result<(), Error> {\n'
change(p, old, old + f'        if {guard} {{ return Ok(()); }}\n')
p = '🔄️engine-refresh/🛬️follow/🦀️.rs'
change(p, 'if !self.receive_only { let outcome = self.publish_reasserted();', f'if !self.receive_only && !{guard} {{ let outcome = self.publish_reasserted();')
p = '🔄️engine-refresh/🏛️reassert/🦀️.rs'
change(p, 'if self.publish_blocked() || self.publish_ground()', f'if {guard} || self.publish_blocked() || self.publish_ground()')
old = '        self.settings.mutate("append", || Ok(append_events_marked'
change(p, old, f'        if {guard} {{ outcome.retry = requests.to_vec(); return Ok(outcome); }}\n' + old)
p = '🔄️engine-refresh/🌿️stage/🦀️.rs'
for name, signature in [('prepare', '    fn prepare_stage_inputs(&self, oids: &[String], paths: &[String]) -> Option<bool> {\n'), ('emit', '    fn emit(&self, events: &[Emit]) -> Option<Vec<String>> {\n')]:
    change(p, signature, signature + '        if semio_framework_replica_engine_base::publication_held(&self.worktree) { return None; }\n')
old = '        settings.mutate("append", || Ok(append_events'
change(p, old, '        if semio_framework_replica_engine_base::publication_held(&self.worktree) { return None; }\n' + old)
p = '🏃️daemon/🌿️git-glue/🦀️.rs'
for signature, ret in [('    fn publish_stage(&mut self, replica: &mut Replica, emit: &mut dyn FnMut(Value), cancelled: &dyn Fn() -> bool) -> bool {\n', 'false'), ('    pub fn publish(&mut self, replica: &mut Replica, now: u64, emit: &mut dyn FnMut(Value), cancelled: &dyn Fn() -> bool) {\n', '')]:
    change(p, signature, signature + f'        if semio_framework_replica_engine_base::publication_held(&replica.settings.worktree) {{ return {ret}; }}\n')
p = '🏃️daemon/🦀️.rs'
old = '    let (mut end, mut published) = (cursor, 0u64);\n'
change(p, old, '    if semio_framework_replica_engine_base::publication_held(&replica.settings.worktree) { return (cursor, 0, None); }\n' + old)
change(p, '                if !holding {\n                    let asked = authority::take', '                if !holding && !semio_framework_replica_engine_base::publication_held(&replica.settings.worktree) {\n                    let asked = authority::take')

diff, digests = [], {}
for path, (before, after) in changes.items():
    if path.read_bytes() != before:
        raise RuntimeError(f'source changed: {path}')
    digests[str(path)] = hashlib.sha256(before).hexdigest()
    diff.extend(difflib.unified_diff(before.decode().splitlines(keepends=True), after.splitlines(keepends=True), fromfile='a/' + str(path), tofile='b/' + str(path)))
(output / 'native-hold.patch').write_text(''.join(diff))
(output / 'native-hold-input-sha256.json').write_text(json.dumps(digests, ensure_ascii=False, indent=2) + '\n')
print(f'patch generated from {len(digests)} files')
