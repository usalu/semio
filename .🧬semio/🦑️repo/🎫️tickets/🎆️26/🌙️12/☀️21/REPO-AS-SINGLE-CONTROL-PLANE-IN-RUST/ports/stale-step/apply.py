import json, os, pathlib, re, sys

"""⏳️ Says how long the noted step of a provisioning run has not changed; writes nothing without --apply, and with --into FILE writes the patched MCP file there for a test."""
root = pathlib.Path(__file__).resolve().parents[9]
library = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
mcp = library / "🎛️commands/🛠️dev/mcp-dependencies.ts"
registry = library / "🎛️commands/🗂️registry/🔣️.json"
schema = library / "🎛️commands/🗂️registry/🧬️schema/🔣️.json"
edits = {
    mcp: [("  const beat=setInterval(()=>{const line=running.replaceAll(\"{seconds}\",String(Math.round((base.now()-started)/1000)))+\" \"+(readDependencyProgressV1(progress)??unreported);say(line);note(line);},beatMilliseconds);",
           "  let step=\"\",since=started;\n  const beat=setInterval(()=>{const at=base.now(),noted=readDependencyProgressV1(progress)??unreported,unchanged=noted===step;if(!unchanged){step=noted;since=at;}const line=running.replaceAll(\"{seconds}\",String(Math.round((at-started)/1000)))+\" \"+noted+(unchanged?\" \"+registry.labels.provisioningStepUnchanged![language]!.replaceAll(\"{seconds}\",String(Math.round((at-since)/1000))):\"\");say(line);note(line);},beatMilliseconds);")],
    registry: [("    \"provisioningUnreported\": {", "    \"provisioningStepUnchanged\": {\n      \"en\": \"No new step for {seconds} s.\",\n      \"de\": \"Seit {seconds} s kein neuer Schritt.\"\n    },\n    \"provisioningUnreported\": {")],
    schema: [("\"provisioningUnreported\", ", "\"provisioningUnreported\", \"provisioningStepUnchanged\", "),
             ("        \"provisioningUnreported\": { \"$ref\": \"#/definitions/LocalizedText\" },\n", "        \"provisioningUnreported\": { \"$ref\": \"#/definitions/LocalizedText\" },\n        \"provisioningStepUnchanged\": { \"$ref\": \"#/definitions/LocalizedText\" },\n")],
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
    into = pathlib.Path(sys.argv[sys.argv.index("--into") + 1])
    absolute = lambda match: f'"{os.path.normpath(mcp.parent / match.group(1))}"'
    text = re.sub(r'"(\.{1,2}/[^"]+)"', absolute, planned[mcp])
    added = json.loads(planned[registry])["labels"]["provisioningStepUnchanged"]
    anchor = "const registry=rootCommandRegistryV1(),"
    if text.count(anchor) != 1:
        sys.exit("registry anchor not found")
    into.write_text(text.replace(anchor, f"const base_=rootCommandRegistryV1(),registry={{...base_,labels:{{...base_.labels,provisioningStepUnchanged:{json.dumps(added, ensure_ascii=False)}}}}},"))
if "--apply" in sys.argv:
    for path, text in planned.items():
        path.write_text(text)
    print("applied")
