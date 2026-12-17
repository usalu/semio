from difflib import unified_diff
from hashlib import sha256
from pathlib import Path
import json
import sys

root = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔎️command-bar")
direct = len(sys.argv) > 1 and sys.argv[1] == "direct-core"
stage = Path(".cache/dp2" if direct else ".cache/dp1")
ticket = Path(__file__).parent
manifest = {"version": 1, "id": "draw-single-native-paste", "lane": "agent", "title": "Draw Single Native Paste", "bases": {}, "deletes": []}
diff = []

def replace(source, old, new, count=1):
    assert source.count(old) == count, old
    return source.replace(old, new)

def prepare(path, transform):
    before = path.read_bytes()
    source = before.decode()
    updated = transform(source)
    assert source != updated and path.read_bytes() == before
    manifest["bases"][str(path)] = sha256(before).hexdigest()
    diff.extend(unified_diff(source.splitlines(True), updated.splitlines(True), f"a/{path}", f"b/{path}"))
    if not stage.exists():
        stage.mkdir()
    target = stage / "tree" / path
    assert len(str(target.resolve()).encode("utf-16-le")) // 2 <= 256
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(updated.encode())

def scope(source):
    source = replace(source, "session, localPrograms, uiLocale, uiTerminology,", "session, localPrograms, uiLocale, uiTerminology, uiKeybindingOverrides,")
    return replace(source, "showTransientNotice, uiLocale, injectActiveUtility", "showTransientNotice, uiLocale, uiKeybindingOverrides, injectActiveUtility")

def entry(source):
    return replace(source, "focusedApp, focusedModeId, toolMeasuresByToolIdRef, onActionStable });", "focusedApp, focusedModeId, toolMeasuresByToolIdRef, onActionStable, uiKeybindingOverrides: core.uiKeybindingOverrides });")

def command(source):
    source = replace(source, "import { SemioFaultError,", "import { SET_ACTIVE_TOOL_ACTION_ID, resolveProgramCommandAddressV1, SemioFaultError,")
    source = replace(source, "import { toggleDocumentFullscreen, useShellKeydown }", "import { SHELL_KEYBINDINGS, toggleDocumentFullscreen, useShellKeydown }")
    source = replace(source, 'import type { useScopeState }', 'import { effectiveChordsV1, reservedShellChordsV1 } from "../../⌨️window-scope/🟦️.ts";\nimport type { useScopeState }')
    source = replace(source, "showTransientNotice, uiLocale, injectActiveUtility", "showTransientNotice, uiLocale, uiKeybindingOverrides, injectActiveUtility")
    if direct:
        source = replace(source, '"onActionStable">) {', '"onActionStable"> & { readonly uiKeybindingOverrides: Readonly<Record<string, string>> }) {')
    else:
        source = replace(source, '"showTransientNotice" | "uiLocale" | "injectActiveUtility"', '"showTransientNotice" | "uiLocale" | "uiKeybindingOverrides" | "injectActiveUtility"')
    anchor = '        event.preventDefault();\n        const staged = commandStagedArgsByCommandIdRef.current[entryKey]'
    branch = '''        if (entry.address.commandId === "paste" && session) {
          const app = focusedApp ?? session.app;
          const nativeAddress = resolveProgramCommandAddressV1({ pluginId: session.pluginId, app, activeModeId: session.viewState.activeModeId ?? app.defaultModeId }, "paste");
          if (nativeAddress && nativeAddress.owner !== "os" && "app" in nativeAddress.owner && nativeAddress.owner.app.pluginId === session.pluginId && nativeAddress.owner.app.appId === app.id && commandAddressKey(nativeAddress) === entryKey) {
            const reserved = reservedShellChordsV1(SHELL_KEYBINDINGS, uiKeybindingOverrides);
            const binding = app.keybindings.find(({ action, keys }) => action.action !== SET_ACTIVE_TOOL_ACTION_ID && effectiveChordsV1(keys, action.action, uiKeybindingOverrides).some((chord) => !reserved.has(chord) && keyboardEventMatchesChord(event, chord)));
            if (binding?.action.action === "paste") return;
          }
        }
'''
    source = replace(source, anchor, branch + anchor)
    return replace(source, "[mobile, onCommand, resolvedCommands],", "[focusedApp, mobile, onCommand, resolvedCommands, session, uiKeybindingOverrides],")

assert not stage.exists()
if direct:
    manifest["id"] = "draw-single-native-paste-direct-core"
    prepare(root / "🟦️.tsx", entry)
else:
    prepare(root / "🔶️scope/🟦️.tsx", scope)
prepare(root / "🔸️command/🟦️.tsx", command)
(stage / "stage.json").write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n")
(ticket / ("draw-native-paste-single-dispatch-direct-core.DRAFT.patch" if direct else "draw-native-paste-single-dispatch.DRAFT.patch")).write_text("".join(diff))
print(json.dumps(manifest, ensure_ascii=False))
