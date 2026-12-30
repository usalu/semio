"""🧾️ Writes shell-release-next/58-effect-drop-log.patch (trial diagnostics, no change in behaviour) against the series overlay without it:
`site-int.sh series` first, then `python3 -I effect-drop-log-patch.py`."""
import difflib, pathlib
home = pathlib.Path.home()
ticket = home / "Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END"
overlay, capture = home / ".l/3f08/int-overlay", home / ".l/3f08/c/7bc6452f715a"
E = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements"
H = E + "/🏛️ShellHost/⚡️host-effects"
LOG = E + "/🏛️ShellHost/🧾️effect-drop-log/🟦️.ts"

def read(path):
    return (overlay / path if (overlay / path).exists() else capture / path).read_text()

def unified(path, before, after):
    return "".join(difflib.unified_diff(before.splitlines(True), after.splitlines(True), "a/" + path if before else "/dev/null", "b/" + path))

patch = ""
def edit(path, pairs):
    global patch
    before = after = read(path)
    for old, new, count in pairs:
        assert after.count(old) == count, (path[-60:], old[:80], after.count(old))
        after = after.replace(old, new)
    patch += unified(path, before, after)

log = '''/** 🧾️ Trial build only: one console line per place where the shell lets an effect, an answer or a re-dispatch go without
 * sending it. Lines start with `[effect-drop]` and carry one JSON object; nothing else changes. */
export function logEffectDropV1(site: string, reason: string, facts: Readonly<Record<string, unknown>> = {}): void {
  console.warn(`[effect-drop] ${JSON.stringify({ atMs: Math.round(globalThis.performance?.now() ?? 0), site, reason, ...facts }, (_key, value) => (typeof value === "bigint" ? `${value}` : value))}`);
}

/** 🏷️ What one effect asks for, short enough for one line. */
export function effectNameV1(effect: unknown): string {
  if (typeof effect !== "object" || effect === null) return String(effect);
  const [kind, body] = Object.entries(effect as Record<string, { action?: string; extensionId?: string; capability?: string; req?: unknown; args?: { windowId?: unknown } }>)[0] ?? ["?", {}];
  return [kind, body?.action, body?.extensionId, body?.capability, body?.args?.windowId, body?.req === undefined ? undefined : `req=${String(body.req)}`].filter((part) => part !== undefined).join(" ");
}
'''

edit(H + "/🔁️dispatch-media-and-extension-effects/🟦️.ts", [
    ("/** 🔂️ Schedules the program's self re-dispatch through the host continuation scheduler. */", 'import { logEffectDropV1 } from "../../🧾️effect-drop-log/🟦️.ts";\n\n/** 🔂️ Schedules the program\'s self re-dispatch through the host continuation scheduler. */', 1),
    ("""    if (!current()) return;
    const args = action === TOOL_RUN_START_ACTION_ID""", """    const facts = () => ({ action, window: requestedArgs?.windowId ?? baseSession.viewState.windowId, delayMs, inputSeq: effectOwner.inputSeq });
    if (!current()) return logEffectDropV1("scheduled-dispatch", "owner not current when the timer fired", facts());
    const args = action === TOOL_RUN_START_ACTION_ID""", 1),
    ("await dispatchAfterDocumentLoadV1(gate, baseSession.pluginId, baseSession.instanceId, current, () => dispatch(action, args),",
     'await dispatchAfterDocumentLoadV1(gate, baseSession.pluginId, baseSession.instanceId, () => current() || (logEffectDropV1("document-load-wait", "owner not current", facts()), false), () => dispatch(action, args),', 1),
    ('    if (!isCurrentEffectOwner(effectOwner)) throw new Error("extension.requester-retired");\n', '    if (!isCurrentEffectOwner(effectOwner)) {\n      logEffectDropV1("extension-answer", "owner not current: the answer\'s effects are lost", { extension: effect.invokeExtension.extensionId, capability: effect.invokeExtension.capability, req: effect.invokeExtension.req, effects: response.requestedEffects?.length ?? 0 });\n      throw new Error("extension.requester-retired");\n    }\n', 1),
    ('    if (!current || handle !== requestingPlugin.handle) throw new Error("extension.requester-retired");\n', '    if (!current || handle !== requestingPlugin.handle) {\n      logEffectDropV1("extension-answer", current ? "program module replaced" : "no session", { extension: effect.invokeExtension.extensionId, req: effect.invokeExtension.req });\n      throw new Error("extension.requester-retired");\n    }\n', 1),
    ('    if (!primary && !spawned) throw new Error("extension.requester-retired");\n', '    if (!primary && !spawned) {\n      logEffectDropV1("extension-answer", "requester is neither the shown program nor a spawned one", { extension: effect.invokeExtension.extensionId, req: effect.invokeExtension.req });\n      throw new Error("extension.requester-retired");\n    }\n', 1),
    ("    const { extensionId, capability, req } = effect.invokeExtension;\n", '    const { extensionId, capability, req } = effect.invokeExtension;\n    logEffectDropV1("extension-request", error instanceof Error ? error.message : String(error), { extension: extensionId, capability, req });\n', 1),
])

edit(E + "/🛠️ShellHelpers/🔩️plumbing/🚀️effect-dispatch/🟦️.ts", [
    ("//#region ShellHelpers\n", 'import { effectNameV1, logEffectDropV1 } from "../../../🏛️ShellHost/🧾️effect-drop-log/🟦️.ts";\n\n//#region ShellHelpers\n', 1),
    ("    if (!isCurrent()) return;\n", '    const facts = () => ({ action, window: args?.windowId ?? baseSession.viewState.windowId, instance: baseSession.instanceId, causedBy: provenance?.causedBy });\n    if (!isCurrent()) return logEffectDropV1("effect-dispatch", "owner not current: not sent", facts());\n', 1),
    ("    if (isCurrent()) await applyResponse(response, targetSession);\n", '    if (isCurrent()) await applyResponse(response, targetSession);\n    else logEffectDropV1("effect-dispatch", "owner not current: the answer is discarded", { ...facts(), effects: (response.requestedEffects ?? []).map(effectNameV1) });\n', 1),
])

edit(H + "/🟦️.ts", [
    ('import { droppedPassIsPersonsV1, reportDroppedHostEffectsV1 } from "../📣️dropped-host-effects/🟦️.ts";\n', 'import { droppedPassIsPersonsV1, reportDroppedHostEffectsV1 } from "../📣️dropped-host-effects/🟦️.ts";\nimport { effectNameV1, logEffectDropV1 } from "../🧾️effect-drop-log/🟦️.ts";\n', 1),
    ("      const reportDropped = (lost: readonly Effect[]) => reportDroppedHostEffectsV1(", '      const reportDropped = (lost: readonly Effect[]) => (lost.length > 0 && logEffectDropV1("effect-pass", "owner not current", { effects: lost.map(effectNameV1), instance: baseSession.instanceId, inputSeq: effectOwner.inputSeq }), reportDroppedHostEffectsV1(', 1),
    ("(text, kind, code) => showTransientNoticeRef.current(text, kind, code));\n      for (const [index, effect]", "(text, kind, code) => showTransientNoticeRef.current(text, kind, code)));\n      for (const [index, effect]", 1),
    ('      if (dropForSealedInstance(effectOwner.plugin, baseSession, "host effects", `${effects.length} effect(s)`)) return;\n', '      if (dropForSealedInstance(effectOwner.plugin, baseSession, "host effects", `${effects.length} effect(s)`)) return effects.length > 0 ? logEffectDropV1("effect-pass", "instance sealed", { effects: effects.map(effectNameV1), instance: baseSession.instanceId }) : undefined;\n', 1),
])

edit(H + "/📡️operation-subscriptions/🟦️.ts", [
    ("        if (!isCurrentEffectOwner(owner)) return false;\n        void applyHostEffects(effects, target,", '        if (!isCurrentEffectOwner(owner)) {\n          logEffectDropV1("unsolicited-effects", "owner not current: kept for the next subscriber", { effects: effects.map(effectNameV1), instance: target.instanceId });\n          return false;\n        }\n        void applyHostEffects(effects, target,', 1),
    ("          if (!isCurrentEffectOwner(owner)) return false;\n          void applyHostEffects(effects, target,", '          if (!isCurrentEffectOwner(owner)) {\n            logEffectDropV1("unsolicited-effects", "owner not current: kept for the next subscriber", { effects: effects.map(effectNameV1), instance: target.instanceId });\n            return false;\n          }\n          void applyHostEffects(effects, target,', 1),
    ('function attributedEffectOwnerV1<', 'import { effectNameV1, logEffectDropV1 } from "../../🧾️effect-drop-log/🟦️.ts";\n\nfunction attributedEffectOwnerV1<', 1),
])

PORT = E + "/🏛️ShellHost/🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts"
text = read(PORT)
start = text.index("  const isCurrentEffectOwner = useCallback(")
end = text.index("  }, [captureDialogOrigin]);\n", start)
block = text[start:end]
assert block.count("    return owner.browserActor?.current() !== false\n") == 1 and block.count("      ] });\n") == 1
new_block = block.replace("    return owner.browserActor?.current() !== false\n", "    const stillCurrent = owner.browserActor?.current() !== false\n").replace("      ] });\n", '''      ] });
    if (!stillCurrent && !loggedStaleOwners.has(owner)) {
      loggedStaleOwners.add(owner);
      const originNow = (session: ActiveSession | null) => shellDialogOriginV1(session, [...openDocumentSessionsRef.current].map(([runtimeKey, entry]) => ({ runtimeKey, ...entry })));
      const reason = owner.browserActor?.current() === false ? "browser actor gone"
        : owner.plugin === null ? "owner captured without a program"
          : core.loadedPluginsRef.current.find((entry) => entry.handle.pluginId === owner.session.pluginId)?.handle !== owner.plugin ? "program module replaced"
            : !shellDialogOriginIsCurrentV1(owner.presentation, originNow(primary)) ? "what the shell shows changed since capture"
              : !shellDialogOriginIsCurrentV1(owner.source, originNow(owner.session)) ? "the program's document mount changed since capture"
                : "the program is no longer shown";
      logEffectDropV1("owner-check", reason, { inputSeq: owner.inputSeq, instance: owner.session.instanceId, captured: { presentation: owner.presentation?.document ?? null, source: owner.source?.document ?? null }, now: { presentation: originNow(primary)?.document ?? null, source: originNow(owner.session)?.document ?? null } });
    }
    return stillCurrent;
''')
after = text[:start] + new_block + text[end:]
anchor = "  const captureEffectOwner = useCallback("
assert after.count(anchor) == 1
after = after.replace("/** 💬 Builds the effect owner capture", "const loggedStaleOwners = new WeakSet<object>();\n\n/** 💬 Builds the effect owner capture", 1)
assert "loggedStaleOwners = new WeakSet" in after
lines = after.split("\n")
last_import = max(i for i, line in enumerate(lines) if line.startswith("import "))
lines.insert(last_import + 1, 'import { logEffectDropV1 } from "../../🧾️effect-drop-log/🟦️.ts";')
after = "\n".join(lines)
for name in ("shellDialogOriginV1", "shellDialogOriginIsCurrentV1"):
    assert any(name in line for line in after.split("\n") if line.startswith("import ")), name
patch += unified(PORT, text, after)
patch += unified(LOG, "", log)
(ticket / "shell-release-next/58-effect-drop-log.patch").write_text(patch)
print("ok", len(patch))
