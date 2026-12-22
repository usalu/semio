from pathlib import Path
import json

root = Path(__file__).resolve().parents[7]
plugin = root / "✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural"
source = (plugin / "🦀️.rs").read_text()
work = (plugin / "📤️glb-preview/🦀️.rs").read_text()
render = (plugin / "🧵️embedded-evaluation/🦀️.rs").read_text()
component = json.loads((plugin / "🧩️component/🔣️.json").read_text())

def visit(value):
    if isinstance(value, dict):
        yield value
        for child in value.values():
            yield from visit(child)
    elif isinstance(value, list):
        for child in value:
            yield from visit(child)

actions = [value for value in visit(component) if value.get("id") == "exportPreviewGlb"]
assert len(actions) == 1 and actions[0]["kind"] == "view"
assert actions[0]["semantics"]["execution"]["cancellable"] is True
assert actions[0]["semantics"]["execution"]["interactiveJob"] == "migrated"
assert 'ArtifactToolPublicationLane::HostOnly' in source[source.index('impl ArtifactOwnedToolJobFactory for ModuleGlbCommandJobFactory'):]
assert 'contract: module_glb_contract()' in source
assert 'ToolExecutionContract::resumable(MODULE_RETAINED_RAW_BYTES, 64, 8192' in source
assert 'glb_preview::PreviewGlbWork::new' in source
assert 'ACTION_EXPORT_PREVIEW_GLB' in render and 'cache.handles.len() == 1' in render
assert 'push_original' in work and 'seal_original' in work and 'CompleteDownload' in work
assert work.index('seal_original') < work.index('CompleteDownload')
assert 'ControlledRetirement<Owners>' in work and 'fn begin_close' in work and 'fn close_step' in work
print('GLB route static checks passed')
