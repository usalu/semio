import pathlib, shutil, sys

"""🧷️ Keeps a command on the installed generation when the disk is below the floor and the new lock only removes packages; writes nothing without --apply, and with --into DIR writes the patched gate and labels there for a test."""
root = pathlib.Path(__file__).resolve().parents[9]
library = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
here = pathlib.Path(__file__).resolve().parent
target = library / "⚡️caching/🚀️bootstrap/📦️dependencies/🧷️standing"
registry = library / "🎛️commands/🗂️registry"
edits = {
    registry / "🥾️provision/🟦️.ts": [
        ("  now(): number;\n  stamp?:",
         "  now(): number;\n  room?(root: string): Promise<Readonly<{ freeBytes: number; floorBytes: number }>>;\n  standing?(root: string): Promise<readonly string[] | undefined>;\n  stamp?:"),
        ("export const dependencyProvisionPortsV1: DependencyProvisionPortsV1 = {\n",
         "export const dependencyProvisionPortsV1: DependencyProvisionPortsV1 = {\n  room: async (root) => {\n    const { concurrentFreeBytesV1, concurrentFloorBytesV1 } = await import(\"../../../⚡️caching/🚀️bootstrap/📦️dependencies/🚦️concurrent/💾️storage/🟦️.ts\");\n    return { freeBytes: await concurrentFreeBytesV1(root), floorBytes: await concurrentFloorBytesV1(root, root) };\n  },\n  standing: async (root) => (await import(\"../../../⚡️caching/🚀️bootstrap/📦️dependencies/🧷️standing/🟦️.ts\")).presentInstallRemovalsV1(root),\n"),
        ("  signal.throwIfAborted();\n  ports.write(say(\"provisioning\", { command: commandId }));\n",
         "  signal.throwIfAborted();\n  const room = await ports.room?.(root);\n  if (room !== undefined && room.freeBytes < room.floorBytes) {\n    const values = { command: commandId, free: String(Math.floor(room.freeBytes / 1048576)), floor: String(Math.ceil(room.floorBytes / 1048576)) };\n    const removed = await ports.standing?.(root);\n    if (removed === undefined) throw new Error(say(\"dependenciesHeld\", values));\n    ports.write(say(\"dependenciesPresent\", { ...values, count: String(removed.length), removed: removed.slice(0, 8).join(\", \") }));\n    return;\n  }\n  ports.write(say(\"provisioning\", { command: commandId }));\n"),
    ],
    registry / "🔣️.json": [
        ("    \"dependenciesHeld\": {",
         "    \"dependenciesPresent\": {\n      \"en\": \"The installed dependencies are out of date: they still hold {count} packages the new lock removed ({removed}). {command} runs on them, because {free} MiB are free and {floor} MiB must stay free. Free space, then run `repo dependencies ensure`.\",\n      \"de\": \"Die installierten Abhängigkeiten sind veraltet: Sie enthalten noch {count} Pakete, die die neue Sperrdatei entfernt hat ({removed}). {command} läuft mit ihnen, weil {free} MiB frei sind und {floor} MiB frei bleiben müssen. Platz schaffen und dann `repo dependencies ensure` ausführen.\"\n    },\n    \"dependenciesHeld\": {"),
    ],
    registry / "🧬️schema/🔣️.json": [
        ("\"dependenciesHeld\", ", "\"dependenciesHeld\", \"dependenciesPresent\", "),
        ("        \"dependenciesHeld\": { \"$ref\": \"#/definitions/LocalizedText\" },\n",
         "        \"dependenciesHeld\": { \"$ref\": \"#/definitions/LocalizedText\" },\n        \"dependenciesPresent\": { \"$ref\": \"#/definitions/LocalizedText\" },\n"),
    ],
}
planned = {}
for path, pairs in edits.items():
    text = path.read_text()
    for old, new in pairs:
        if text.count(old) != 1:
            sys.exit(f"anchor {old[:60]!r} found {text.count(old)} times in {path}")
        text = text.replace(old, new)
    planned[path] = text
print("anchors ok")
if "--into" in sys.argv:
    import os, re
    into = pathlib.Path(sys.argv[sys.argv.index("--into") + 1])
    gate = registry / "🥾️provision/🟦️.ts"
    absolute = lambda match: f'"{os.path.normpath(gate.parent / match.group(1))}"'
    (into / "gate.ts").write_text(re.sub(r'"(\.{1,2}/[^"]+)"', absolute, planned[gate]))
    (into / "labels.json").write_text(planned[registry / "🔣️.json"])
if "--apply" in sys.argv:
    shutil.copytree(here / "files/🧷️standing", target)
    for path, text in planned.items():
        path.write_text(text)
    print("applied")
