"""🧅️ Lays nest over the build copy ~/.rb/nest (a clone of Remodel's ~/.rb/pg): the nest folders, the registrations and the live-edit change of the tool-run builders. Idempotent. The nest folders are taken only when missing or with --take-nest, so a half-finished live edit never slips into a build. With --nest-only the nest folders are taken and the framework parts stay as the last build left them. Usage (repo root): python3 -I <this file> [--take-nest|--nest-only]"""
import os, pathlib, re, shutil, subprocess, sys

live = pathlib.Path.cwd()
nest_only = '--nest-only' in sys.argv
copy = pathlib.Path(os.path.expanduser('~/.rb/nest'))
ticket = pathlib.Path(__file__).resolve().parent
for folder in ('✏️s/🔌️plugins/🪺️nest', '🌎️hub/🧩️compositions/🪺️nest', '✏️s/🧑‍💻dev/🎭️variants/🪺️nest'):
    if (copy / folder).is_dir() and '--take-nest' not in sys.argv and not nest_only:
        continue
    (copy / folder).mkdir(parents=True, exist_ok=True)
    subprocess.run(['rsync', '-a', '--delete', '--exclude', 'node_modules', '--exclude', 'target', '--exclude', '🗑️generated', f'{live / folder}/', f'{copy / folder}/'], check=True)
subprocess.run([sys.executable, '-I', str(ticket / 'nest-register.py'), str(copy)], check=True)
plugin = '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin'
whole = [] if nest_only else ['📜️declaration/⏯️tool-run', '⏯️tool-run']
for folder in whole:
    for source in (live / plugin / folder).rglob('*.rs'):
        target = copy / plugin / source.relative_to(live / plugin)
        if '🧪️tests' in source.parts or (target.is_file() and target.read_bytes() == source.read_bytes()):
            continue
        target.parent.mkdir(parents=True, exist_ok=True)
        if target.exists():
            target.unlink()
        shutil.copyfile(source, target)
        print('took', target.relative_to(copy).as_posix())
for folder in ('🧩️app/🎛️artifact-app-trait', '🪟️surface/🖊️editor-app', '🪟️surface/👁️artifact-viewer-trait', '🪟️surface/📖️viewer-app', '🪟️surface/✏️artifact-editor-trait'):
    path = copy / plugin / '📜️declaration' / folder / '🦀️.rs'
    text = path.read_text(encoding='utf-8')
    updated = text.replace('ToolRunRetargetableJob<Self::Config>>', 'ToolRunRetargetableJob<Self::Config, Self::Snapshot, Self::Mutation>>')
    if updated != text:
        path.unlink()
        path.write_text(updated, encoding='utf-8')
        print('widened', path.relative_to(copy).as_posix())
# 🔁️ The rest of the same change: who hands the provisional revisions to the tool runs.
for part in () if nest_only else ('🧵️instance/📥️staging/🏗️ctx-builders', '🧵️instance/👷️jobs/📥️staging/⏯️tool-run', '🧵️instance/👷️jobs/📥️staging/🧱️components', '🧵️instance/🧩️extensions', '🧵️instance/🏁️close-maintenance/🧺️bundle', '🪜️maintenance-ladder/📥️staging/🧺️bundle'):
    source, target = live / plugin / part / '🦀️.rs', copy / plugin / part / '🦀️.rs'
    if target.read_bytes() != source.read_bytes():
        target.unlink()
        shutil.copyfile(source, target)
        print('took', target.relative_to(copy).as_posix())
# ✊️ The plugin tool machine keeps the copy's version (live carries newer work) and gains the one accessor our change calls.
machine = copy / plugin / '🛠️tool-machine/🦀️.rs'
base = pathlib.Path(os.path.expanduser('~/.rb/pg')) / plugin / '🛠️tool-machine/🦀️.rs'
accessor = '''
impl<P,M:RetireOwned+Send+Sync+'static,C,CM:Send+Sync+'static> ToolMachineRuntime<P,M,C,CM>{
    /// 🧮️ Stand-in of the copy: its ledgers carry no source revisions yet, so the holds move with each refold of the overlay.
    pub fn provisional_revisions(&self) -> [u64; 3] {
        [self.provisional_generation, 0, 0]
    }

    /// ✊️ The document leaves of every open press, gesture and run: what the user holds and has not committed.
    pub fn provisional_mutations(&self) -> impl Iterator<Item = &M> {
        let gestures = self.gestures.windows().filter_map(|window| self.gestures.open(window)).flat_map(|gesture| gesture.entries.iter().map(|(_, mutation)| mutation));
        let typing = self.typing.windows().filter_map(|window| self.typing.open(window)).flat_map(|state| state.net.iter());
        self.presses.provisional().filter_map(PressLeaf::member).chain(gestures).chain(typing)
    }
}
'''
wanted = base.read_text(encoding='utf-8') + accessor
if machine.read_text(encoding='utf-8') != wanted:
    machine.unlink()
    machine.write_text(wanted, encoding='utf-8')
    print('tool machine: copy version plus provisional_revisions')
# 🧯️ The copy has no fault injection in semio-framework-job: the driver steps without it.
driver = copy / plugin / '⏯️tool-run/🧵️instance/👀️generation-watch-and-turn-driver/🦀️.rs'
text = driver.read_text(encoding='utf-8')
if 'injected_fault' in text:
    text = re.sub(r'^[ \t]*let injected=self[^\n]*injected_fault[^\n]*\n', '', text, flags=re.M)
    text = text.replace('let outcome=if let Some(fault)=injected{Err(fault.into())}else if ', 'let outcome=if ')
    driver.unlink()
    driver.write_text(text, encoding='utf-8')
    print('driver: fault injection left out')
# 🧩️ What the widened tool-run builders lean on: the tool-run module (its shared-work half) and nest's schema document index.
module = live / '🧰️framework/🔨️modules/⏯️tool-run'
index = '🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/✏️s/🔌️plugins/🪺️nest.json'
for source in [*(path for path in ([] if nest_only else module.rglob('*')) if path.suffix in ('.rs', '.json', '.toml') and '🧪️tests' not in path.parts and 'node_modules' not in path.parts), live / index]:
    target = copy / source.relative_to(live)
    if target.is_file() and target.read_bytes() == source.read_bytes():
        continue
    target.parent.mkdir(parents=True, exist_ok=True)
    target.unlink(missing_ok=True)
    shutil.copyfile(source, target)
    print('took', target.relative_to(copy).as_posix())
# 📏️ The nest crates keep the repository's default unit limits: rows raised by earlier runs are removed.
import json
policy = copy / '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json'
data = json.loads(policy.read_text(encoding='utf-8'))
boundary = data['storage']['sourceBoundary']
rows = [row for row in boundary['unitLimits'] if not row['packageName'].startswith(('semio-s-artifact-nest-', 'semio-s-plugin-nest-'))]
if not any(row['packageName'] == 'semio-plugin-decl-views' for row in rows):
    manifest = '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/📦️packages/🦀️rust/Cargo.toml'
    rows.append({'manifest': manifest, 'packageName': 'semio-plugin-decl-views', 'target': 'semio_plugin_decl_views', 'kind': 'library', 'maxSourceBytes': 327680, 'maxSourceFiles': 32, 'maxActiveLines': 5000})
if rows != boundary['unitLimits']:
    boundary['unitLimits'] = rows
    policy.unlink()
    policy.write_text(json.dumps(data, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
    print('nest unit ceilings:', sum(1 for row in rows if '-nest-' in row['packageName']))
# 📐️ The crate's own ceiling is tighter than the unit row, so the copy raises both.
views = copy / '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👁️view/📦️packages/🦀️rust/Cargo.toml'
text = views.read_text(encoding='utf-8')
if 'maxSourceBytes = 262144' in text:
    views.unlink()
    views.write_text(text.replace('maxSourceBytes = 262144', 'maxSourceBytes = 327680'), encoding='utf-8')
    print('raised the crate ceiling of semio-plugin-decl-views')
# 🫂️ The copy's editor trait has no peer overlay fingerprint yet: the nest editors leave the method out here.
for editor in (copy / '✏️s/🔌️plugins/🪺️nest').rglob('🪛️artifact-editor/🦀️.rs'):
    text = editor.read_text(encoding='utf-8')
    at = text.find('fn peer_overlay_fingerprint')
    if at < 0:
        continue
    start = text.rfind('\n', 0, at) + 1
    while text[:start].rstrip().split('\n')[-1].lstrip().startswith(('///', '#[')):
        start = text[:start].rstrip().rfind('\n') + 1
    depth, end = 0, text.index('{', at)
    while True:
        depth += {'{': 1, '}': -1}.get(text[end], 0)
        end += 1
        if not depth:
            break
    editor.unlink()
    editor.write_text(text[:start] + text[end:].lstrip('\n'), encoding='utf-8')
    print('left out peer_overlay_fingerprint in', editor.relative_to(copy).as_posix())
# 🏷️ Fault notice codes need three segments.
for source in (copy / '✏️s/🔌️plugins/🪺️nest').rglob('*.rs'):
    text = source.read_text(encoding='utf-8')
    updated = re.sub(r'"(nest[23]d)\.invalid"', r'"\1.document.invalid"', text)
    if updated != text:
        source.unlink()
        source.write_text(updated, encoding='utf-8')
        print('renamed a two-segment fault code in', source.relative_to(copy).as_posix())
# 📦️ The copy's Bun locks predate nest's TypeScript package, which no build step needs: leave it out of the copy's workspaces.
for manifest in ('✏️s/package.json', '🌎️hub/package.json', '🏢️semio-tech/package.json', '♻️mit-bestand/package.json'):
    path = copy / manifest
    text = path.read_text(encoding='utf-8')
    updated = re.sub(r',?\s*"[^"]*🪺️nest/🗿️artifacts/[^"]*🟦️typescript"', '', text)
    if updated != text:
        path.unlink()
        path.write_text(updated, encoding='utf-8')
        print('left nest TypeScript out of', manifest)
# 🛣️ HostOnly may not be combined with another publication lane.
for source in (copy / '✏️s/🔌️plugins/🪺️nest').rglob('🧾️command-enum/🦀️.rs'):
    text = source.read_text(encoding='utf-8')
    def lanes(match):
        rows = [row.strip() for row in match[1].split(',') if row.strip()]
        kept = [row for row in rows if not row.endswith('::HostOnly')] if len(rows) > 1 else rows
        return 'lanes: &[' + ', '.join(kept) + ']'
    updated = re.sub(r'lanes: &\[([^\]]*)\]', lanes, text)
    if updated != text:
        source.unlink()
        source.write_text(updated, encoding='utf-8')
        print('took HostOnly out of multi-lane contracts in', source.relative_to(copy).as_posix())
# 🎨️ The copy's scene annotations carry no own colour yet: nest passes none, so the field goes.
notes = copy / '🧰️framework/🔨️modules/🖱️ui/🎬️scene/📏️world3d-modelling/🏷️text-tone-and-annotation-types/🦀️.rs'
if 'pub color: Option<String>' not in notes.read_text(encoding='utf-8'):
    for source in (copy / '✏️s/🔌️plugins/🪺️nest').rglob('🎨️paint/🦀️.rs'):
        text = source.read_text(encoding='utf-8')
        updated = re.sub(r'(World3d(?:Marker|Dimension) \{[^\n]*?), color: None \}', r'\1 }', text)
        if updated != text:
            source.unlink()
            source.write_text(updated, encoding='utf-8')
            print('left out annotation colours in', source.relative_to(copy).as_posix())
# 💡️ The copy's framework has no retained-job inference service: the 3D solve service for agents and hubs, which a static site never calls, stays out of the copy.
if not (copy / plugin / '📜️declaration/🛬️lifted/💡️inference/🧵️job-service/🦀️.rs').is_file():
    solid = copy / '✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d'
    for path, cuts in (('🦀️.rs', (('vec![host::nest3d_inference_service()]', 'Vec::new()'), ('nest_3d_run::{host, problem, scene}', 'nest_3d_run::{problem, scene}'))), ('🔨️modules/📦️packages/🦀️rust/🦀️.rs', (('#[path = "../../🏠️host/🦀️.rs"]\npub mod host;\n', ''),))):
        source = solid / path
        text = source.read_text(encoding='utf-8')
        updated = text
        for old, new in cuts:
            updated = updated.replace(old, new)
        if 'host::' in updated or 'mod host' in updated:
            raise SystemExit(f'nest3d host service not cut from {path}')
        if updated != text:
            source.unlink()
            source.write_text(updated, encoding='utf-8')
            print('left out the 3D host service in', path)
