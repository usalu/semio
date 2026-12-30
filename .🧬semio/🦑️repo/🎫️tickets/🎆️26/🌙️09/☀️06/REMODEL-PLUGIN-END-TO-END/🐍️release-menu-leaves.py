"""🍔 Mirrors the reviewed shared menu dependencies into the pinned release shell."""

from pathlib import Path
import sys


source, checkout = map(Path, sys.argv[1:])
elements = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements")
menu = elements / "🍔️MenuBar/🟦️.tsx"
preferences = elements / "🎚️UiPreferences/🟦️.ts"
labels = elements / "🛠️ShellHelpers/🏷️labels/🟦️.tsx"
leaf = labels.parent / "🗺️manifest-label/🟦️.ts"
outputs = {}


def patch(path, before, after):
    target = checkout / path
    content = outputs.get(target, target.read_text())
    if after in content:
        return
    if content.count(before) != 1:
        raise ValueError(f"Pinned menu dependency changed at {path}: {before[:90]}")
    outputs[target] = content.replace(before, after)


live_menu = (source / menu).read_text()
manifest_imports = [line for line in live_menu.splitlines() if line.startswith(("import type { AppDefinition }", "import { menuBarV1,"))]
assert len(manifest_imports) == 2
patch(menu, 'import { menuBarV1, type AppDefinition, type MenuBarMenuV1 } from "@semio-tech/framework";', "\n".join(manifest_imports))
ui_imports = [line for line in live_menu.splitlines() if "@semio-tech/ui/elements/" in line or "@semio-tech/ui/modules/keybinding-text-interpretation" in line]
assert len(ui_imports) == 5
patch(menu, 'import { ContextMenuController, type ContextMenuItem, uiDataLabel, useShellScope } from "@semio-tech/ui-react";', "\n".join(ui_imports))
patch(menu, 'from "../🛠️ShellHelpers/🏷️labels/🟦️.tsx";', 'from "../🛠️ShellHelpers/🏷️labels/🗺️manifest-label/🟦️.ts";')
patch(menu, '      return { id, label: uiDataLabel(entry.label), shortcut: entry.menu?.shortcut ?? shortcuts.get(entry.menu?.controlId ?? ""), onSelect: () => entry.onSelect() };',
      '      const keys = entry.menu?.shortcut ?? shortcuts.get(entry.menu?.controlId ?? "");\n      return { id, label: uiDataLabel(entry.label), shortcut: keys ? formatKeybindingShortcut(keys) : undefined, onSelect: () => entry.onSelect() };')

preference_marker = 'import { applyUiPreferencesConfigMutation'
def imports(path):
    content = path.read_text()
    return content[content.index("import "):content.index(preference_marker)]
patch(preferences, imports(checkout / preferences), imports(source / preferences))

leaf_content = (source / leaf).read_text()
definition = leaf_content[leaf_content.index("export function resolveManifestLabel"):].strip()
assert definition.endswith("}")
live_labels = (source / labels).read_text()
forward = "\n".join(line for line in live_labels.splitlines() if "./🗺️manifest-label/🟦️.ts" in line)
assert "export { resolveManifestLabel }" in forward and "import { resolveManifestLabel }" in forward
patch(labels, definition, forward)
outputs[checkout / leaf] = leaf_content

for target, content in outputs.items():
    target.parent.mkdir(parents=True, exist_ok=True)
    if not target.exists() or target.read_text() != content:
        target.write_text(content)
        print(target.relative_to(checkout), flush=True)
