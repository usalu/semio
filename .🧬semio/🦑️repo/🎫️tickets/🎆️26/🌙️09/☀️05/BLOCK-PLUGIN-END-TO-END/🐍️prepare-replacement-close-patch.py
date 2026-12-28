"""🧾️ Prepare an observed close candidate without editing shared sources."""
from pathlib import Path
from difflib import unified_diff

root = Path.cwd()
base = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost")
identity = base / "🔒️identity-document-ports/🪪️identity-and-directory-state/🟦️.ts"
close = base / "🗄️shell-uri-documents/🟠️close-document/🟦️.ts"
scope = base / "📤️document-transfer-tabs/🔶️scope/🟦️.tsx"
changes = {}

def replace(path, before, after):
    """✂️ Require each live source anchor to be unique."""
    text = changes.get(path, (root / path).read_text())
    if text.count(before) != 1:
        raise ValueError(f"Source changed: {path}")
    changes[path] = text.replace(before, after, 1)

replace(identity, "useRef<(runtimeKey: string, clientInstanceId?: string) => void>(() => {})", "useRef<(runtimeKey: string, clientInstanceId?: string, observe?: (outcome: Promise<void>) => void) => void>(() => {})")
replace(identity, '        await port?.retire().catch(logUnlessRetiredV1("[os-shell] a document port could not be retired"));', '        await port?.retire().catch(error => { logUnlessRetiredV1("[os-shell] a document port could not be retired")(error); throw error; });')
replace(close, "const closeDocument = useCallback((runtimeKey: string, clientInstanceId?: string) => {", "const closeDocument = useCallback((runtimeKey: string, clientInstanceId?: string, observe?: (outcome: Promise<void>) => void) => {")
replace(close, "    const retirement = entry.port?.retire();\n    void retirement?.catch(error => undefined);", "    const outcomes: Promise<void>[] = [];\n    const track = (outcome: Promise<void>): void => { outcomes.push(outcome); void outcome.catch(() => {}); };\n    const retirement = entry.port?.retire();\n    if (retirement) track(retirement);")
replace(close, "    void retireDocumentAttachment(entry.plugin, entry.session.instanceId, entry.clientInstanceId).catch(error => undefined);", "    track(retireDocumentAttachment(entry.plugin, entry.session.instanceId, entry.clientInstanceId));")
replace(close, "    for (const binding of entry.persistenceBindings) void releaseBrowserDocumentBindingV1(binding).catch(error => console.warn(\"[os-shell] browser writer release failed\", error));", "    for (const binding of entry.persistenceBindings) { const released = releaseBrowserDocumentBindingV1(binding); void released.catch(error => console.warn(\"[os-shell] browser writer release failed\", error)); track(released); }\n    if (observe) observe(Promise.allSettled(outcomes).then(results => { const failures = results.flatMap(result => result.status === \"rejected\" ? [result.reason] : []); if (failures.length) throw new AggregateError(failures, \"document-close.retirement-failed\"); }));")
replace(scope, "      core.closeDocumentRef.current(runtimeKey, entry.clientInstanceId);\n      await core.documentAttachmentLane(entry.plugin, session.instanceId).drain();\n      return async () => {", "      let retirement: Promise<void> | undefined;\n      core.closeDocumentRef.current(runtimeKey, entry.clientInstanceId, outcome => { retirement = outcome; });\n      if (retirement === undefined) throw new Error(\"document-switch.retired\");\n      await retirement;\n      return async () => {")
output = Path(__file__).parent / "🗑️generated/📄️replacement-close.patch"
output.parent.mkdir(parents=True, exist_ok=True)
parts = []
for path, after in changes.items():
    original = (root / path).read_text()
    parts.extend(unified_diff(original.splitlines(keepends=True), after.splitlines(keepends=True), fromfile=f"a/{path}", tofile=f"b/{path}"))
output.write_text("".join(parts))
print(f"Prepared {len(changes)} guarded changes in {output}")
