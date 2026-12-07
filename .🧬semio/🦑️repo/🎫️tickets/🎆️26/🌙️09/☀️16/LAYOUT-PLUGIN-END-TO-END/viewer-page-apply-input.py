from pathlib import Path
import difflib
import subprocess
import sys

here = Path(__file__).resolve().parent
root = here.parents[6]
viewer = root / '✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer'
app = viewer / '🦀️.rs'
manifest = viewer / '📦️packages/🦀️rust/Cargo.toml'
owner = viewer / '🎭️modes/👁️view/🪟️windows/👁️preview/🎚️config/🦀️.rs'
owner_schema = owner.parent / '🧬️schema/🔣️.json'
fixture = viewer / '🧪️tests/🔬️unit/page-cases.json'
original = {path:path.read_text() for path in (app, manifest)}
changed = dict(original)

def replace(path, before, after):
    value = changed[path]
    if value.count(before) != 1:
        raise SystemExit(f'expected exactly one current source anchor in {path}: {before!r}')
    changed[path] = value.replace(before, after, 1)

source = changed[app]
start = source.index('//#region 🔖️Command')
end = source.index('//#endregion 🔖️Command', start) + len('//#endregion 🔖️Command')
action = (here / 'viewer-page-action-input.rs').read_text()
factory = (here / 'viewer-page-factory-input.rs').read_text()
changed[app] = source[:start] + action + '\n' + factory + source[end:]
replace(app, "    const DIALECT: Dialect = LAYOUT_DIALECT;\n    const DOCUMENT_SCHEMA: &'static str = LAYOUT_DOCUMENT_SCHEMA;", "    const DIALECT: Dialect = LAYOUT_DIALECT;\n    const DOCUMENT_SCHEMA: &'static str = LAYOUT_DOCUMENT_SCHEMA;\n\n" + (here / 'viewer-page-registration-input.rs').read_text())
source = changed[app]
start = source.index('    /// 👁️ Structurally read-only:')
end = source.index('    fn render(', start)
changed[app] = source[:start] + '''    fn handle(
        _command: &Self::Command,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _engines: &EngineHandles,
    ) -> Result<ViewEmit<Self::ConfigMutation>, Fault> {
        Err(Fault::from("layout-viewer-retained-route-required"))
    }

''' + source[end:]
source = changed[app]
start = source.index('pub fn create_layout_viewer() -> semio_plugin::AppDefinition {')
end = source.index('\n//#endregion 🔖️Manifest', start)
changed[app] = source[:start] + (here / 'viewer-page-manifest-input.rs').read_text() + source[end:]
replace(manifest, 'semio-framework-dsl-record = { workspace = true }', 'semio-framework-diagnostic = { workspace = true }\nsemio-framework-dsl-record = { workspace = true }')
owner_text = subprocess.check_output([sys.executable, str(here / 'viewer-page-owner-input.py')], text=True)
if any(path.exists() for path in (owner, owner_schema, fixture)):
    raise SystemExit('viewer page product path already exists; inspect current source')
for path in (app, manifest):
    print(''.join(difflib.unified_diff(original[path].splitlines(True),changed[path].splitlines(True),fromfile=str(path),tofile=str(path))))
print(f'new owner: {owner} ({len(owner_text)} bytes)')
if '--emit' in sys.argv:
    generated = here / '🗑️generated'
    generated.mkdir(exist_ok=True)
    (generated / 'viewer-page-app-draft.rs').write_text(changed[app])
    (generated / 'viewer-page-owner-draft.rs').write_text(owner_text)
if '--apply' in sys.argv:
    for path in (app, manifest):
        if path.read_text() != original[path]: raise SystemExit(f'concurrent source changed: {path}')
    owner.parent.mkdir(parents=True, exist_ok=True)
    if owner.exists(): raise SystemExit(f'viewer owner appeared concurrently: {owner}')
    owner.write_text(owner_text)
    owner_schema.parent.mkdir(parents=True, exist_ok=True)
    owner_schema.write_text((here / 'viewer-page-config-schema.json').read_text())
    fixture.write_text((here / 'viewer-page-fixture.json').read_text())
    for path in (app, manifest): path.write_text(changed[path])
