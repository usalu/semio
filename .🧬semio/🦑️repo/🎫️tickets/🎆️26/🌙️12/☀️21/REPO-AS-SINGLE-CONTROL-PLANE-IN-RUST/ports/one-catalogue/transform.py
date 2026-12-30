# 🔀️ Moves the MCP exposure decisions of build-surface.json into the operation catalogue and adds effects.
# Run once from the repository root after "install captured": python3 -I <this file> (--apply | --out <mirror of 🔨️modules>); without either it only checks
# Then regenerate the two compact forms of the catalogue with their 🗜️runtime/🟦️.ts scripts.
import json, pathlib, re, sys

REPO = pathlib.Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
OUT = pathlib.Path(sys.argv[sys.argv.index("--out") + 1]) if "--out" in sys.argv else REPO
CATALOGUE = "📚️library/🏗️build/⚙️operations/🔣️catalog.json"
SCHEMA = "📚️library/🏗️build/⚙️operations/🧬️schema/🔣️.json"
SURFACE = "🔌️mcp/🖼️assets/🏗️build-surface.json"
SURFACE_SCHEMA = "🔌️mcp/🧬️schema/🏗️build-surface.json"
catalogue, schema, surface = (json.loads((REPO / path).read_text()) for path in (CATALOGUE, SCHEMA, SURFACE))


class Node:
    """A parsed JSON value that remembers where it stands in the text."""
    def __init__(self, start, end, value, members=None):
        self.start, self.end, self.value, self.members = start, end, value, members

def parse(source, at=0):
    decoder = json.JSONDecoder()
    def skip(i):
        while source[i] in " \t\r\n": i += 1
        return i
    def value(i):
        i = skip(i)
        if source[i] == "{":
            members, j = [], skip(i + 1)
            while source[j] != "}":
                key, k = decoder.raw_decode(source, j)
                child = value(skip(k) + 1)
                members.append((key, j, child))
                j = skip(child.end)
                if source[j] == ",": j = skip(j + 1)
            return Node(i, j + 1, {key: child.value for key, _, child in members}, members)
        if source[i] == "[":
            items, j = [], skip(i + 1)
            while source[j] != "]":
                child = value(j)
                items.append(("", j, child))
                j = skip(child.end)
                if source[j] == ",": j = skip(j + 1)
            return Node(i, j + 1, [child.value for _, _, child in items], items)
        result, end = decoder.raw_decode(source, i)
        return Node(i, end, result)
    return value(at)

def compact(value): return json.dumps(value, ensure_ascii=False)

def rewrite(source, node, wanted):
    """The text of a value that becomes `wanted`, keeping the layout of everything that stays."""
    if node.value == wanted and compact(node.value) == compact(wanted): return source[node.start:node.end]
    if node.members is None or type(wanted) is not type(node.value): return compact(wanted)
    if isinstance(wanted, list):
        if len(wanted) != len(node.members): return compact(wanted)
        parts, last = [], node.start
        for (_, start, child), item in zip(node.members, wanted):
            parts += [source[last:start], rewrite(source, child, item)]
            last = child.end
        return "".join(parts) + source[last:node.end]
    if not node.members: return compact(wanted)
    keep = [(key, start, child) for key, start, child in node.members if key in wanted]
    fresh = [key for key in wanted if key not in node.value]
    opening = source[node.start:node.members[0][1]]
    closing = source[node.members[-1][2].end:node.end]
    between = source[node.members[0][2].end:node.members[1][1]] if len(node.members) > 1 else "," + (opening[1:] or " ")
    parts = [source[start:child.start] + rewrite(source, child, wanted[key]) for key, start, child in keep]
    parts += [compact(key) + ": " + compact(wanted[key]) for key in fresh]
    return opening + between.join(parts) + closing

def save(path, wanted):
    source = path.read_text()
    node = parse(source)
    text = source[:node.start] + rewrite(source, node, wanted) + source[node.end:]
    assert json.loads(text) == wanted
    path.write_text(text)

r, w, d, x, p = "reads", "writes", "deletes", "remote", "person"
R, W, D = [r], [r, w], [r, w, d]
EFFECTS = {
    "run": W, "run-record": R, "run-record show": R, "run-many": W, "affected": W, "test-file": W, "test-rust": W, "typecheck": W,
    "land": D + [x], "stage": W, "stage test": W, "stage typecheck": W, "stage lock": W, "stage cargo": W, "limits": R, "exec": D, "watch": W,
    "graph": R, "show": R, "show projects": R, "show project": R, "show targets": R, "inputs": R, "reset": D + [p],
    "tools": D, "tools setup": W + [x], "tools verify": R, "tools list": R, "tools exec": D, "preflight": R, "prelaunch": W,
    "incremental": D, "incremental list": R, "incremental plan": R, "incremental prepare": W, "incremental run": W, "incremental discard": D,
    "concurrency": W, "concurrency list": R, "concurrency plan": R, "concurrency run": W,
    "conformance": W, "conformance list": R, "conformance plan": R, "conformance run": W,
    "units": W, "units plan": R, "units run": W, "units emit": W, "units exec": W,
    "bench": W, "bench list": R, "bench run": W, "bench compare": R, "bench acceptance": W, "bench latency": W,
    "dependencies": W + [x], "dependencies sync": W + [x], "dependencies lock": W + [x], "dependencies ensure": W + [x],
    "cargo": W, "cargo check": W, "cargo build": W,
    "cache": D + [p], "cache status": R, "cache gc": D + [p], "cache verify": R, "cache dedupe": W + [p], "cache cas": D + [p], "cache clear": D + [p],
    "remote-cache": D + [x], "remote-cache serve": W + [x], "remote-cache status": R + [x], "remote-cache gc": D + [x, p], "remote-cache rotate": W + [x, p], "remote-cache evidence": R,
    "capacity": D, "capacity status": R, "capacity run": D, "leases": R, "leases status": R,
    "fleet": D + [x], "fleet status": R + [x], "fleet hostname": W + [p], "fleet broken": W, "fleet schedule": W + [x], "fleet run": D + [x], "fleet collect": D + [x], "fleet mesh": W + [x], "fleet why-not-ready": R,
    "scheduler": D, "scheduler status": R, "scheduler cancel": W, "scheduler prioritize": W, "scheduler run": D,
    "service": D, "service host": D,
    "remote-execution": W + [x], "remote-execution serve": W + [x], "remote-execution status": R + [x], "remote-execution workers": W + [x], "remote-execution cancel": D + [x],
    "doctor": R, "session": W, "session open": W, "session status": R, "session close": W, "session list": R,
    "claim": W, "claim add": W, "claim release": W, "claim list": R, "claim who": R,
    "serve": W, "serve start": W, "serve wait": R, "serve status": R, "serve list": R, "serve logs": R, "serve stop": W,
}
def text(en, de): return {"en": en, "de": de}
# Verbs inside one subcommand. A verb gets its row only while the synopsis of its subcommand names it, and every verb a synopsis names must be here.
def verb(effects, en=None, de=None): return {"effects": effects, **({"excluded": {"en": en, "de": de}} if en else {})}
VERBS = {
    "service host": {
        "start": verb(W, "Starts a resident service; consent to resident services is a person's.", "Startet einen residenten Dienst; die Zustimmung dazu gibt eine Person."),
        "status": verb(R),
        "stop": verb(D, "Stops the one graph service all agents of this machine share; a person decides that.", "Beendet den einen Graph-Dienst aller Agenten dieses Rechners; das entscheidet eine Person."),
        "run": verb(W, "Runs the resident service in the terminal of a person.", "Führt den residenten Dienst im Terminal einer Person aus."),
    },
    "fleet hostname": {"apply": verb(W + [p], "Renames this machine through sudo after a confirmation from the terminal; a human decision.", "Benennt diesen Rechner per sudo nach Bestätigung im Terminal um; eine menschliche Entscheidung.")},
    "fleet mesh": {"reach": verb(R + [x]), "call": verb(W + [x]), "probe": verb(R + [x])},
    "fleet broken": {
        "sweep": verb(W, "Sweeps the workspace and may keep sweeping until cancelled; the board is read with fleet status.", "Durchkämmt den Arbeitsbaum, ggf. bis zum Abbruch; die Tafel liest man mit fleet status."),
        "dependents": verb(R),
    },
}
# The read verb that gets its own tool once its flags are in the catalogue.
DEPENDENTS = {"operation": "fleet", "subcommand": "broken", "name": "fleet_broken_dependents", "kind": "query", "effects": R, "flags": ["--direct", "--limit", "--json"], "bind": {"--json": True},
    "summary": text("Show what depends on a crate or a file.", "Zeigt, was von einer Crate oder Datei abhängt."),
    "positional": [{"name": "action", "enum": ["dependents"], "description": text("Read the dependents.", "Die Abhängigen lesen.")}, {"name": "target", "pattern": "^[^\\s-][^\\s]*$", "description": text("Crate name or file path.", "Crate-Name oder Dateipfad.")}]}
FLAG_EFFECTS = {"--dry-run": {"removes": [w, d, p]}, "--fix": {"adds": [w]}}

NEW_TOOLS = [
    {"operation": "cache", "subcommand": "gc", "name": "cache_gc_plan", "kind": "query", "flags": ["--dry-run", "--json"], "bind": {"--dry-run": True, "--json": True},
     "summary": text("Show what the collection of the shared caches would delete; nothing is deleted.", "Zeigt, was die Bereinigung der gemeinsamen Caches löschen würde; es wird nichts gelöscht.")},
    {"operation": "limits", "kind": "query", "flags": ["--all", "--strict", "--json"], "bind": {"--json": True},
     "positional": [{"name": "paths", "optional": True, "pattern": "^[^\\s-][^\\s]*$", "description": text("Source file or folder to check (default: the changed ones).", "Zu prüfende Quelldatei oder Ordner (Standard: die geänderten).")}]},
    {"operation": "serve", "subcommand": "status", "kind": "query", "flags": ["--json"], "bind": {"--json": True},
     "positional": [{"name": "id", "optional": True, "pattern": "^[A-Za-z0-9][A-Za-z0-9._:@/-]{0,127}$", "description": text("Supervised server (default: every server).", "Überwachter Server (Standard: alle).")}]},
    {"operation": "serve", "subcommand": "list", "kind": "query", "flags": ["--json"], "bind": {"--json": True}},
    {"operation": "serve", "subcommand": "logs", "kind": "query", "flags": ["--tail"],
     "positional": [{"name": "id", "pattern": "^[A-Za-z0-9][A-Za-z0-9._:@/-]{0,127}$", "description": text("Supervised server.", "Überwachter Server.")}]},
]
# A dropped exclusion is replaced by a read tool above.
DROPPED = {"cache gc", "limits", "serve status", "serve list", "serve logs"}

def key(operation, subcommand=""): return f"{operation} {subcommand}".strip()

rows = {}
for operation in catalogue["operations"]:
    rows[operation["name"]] = operation
    for sub in operation.get("subcommands", []):
        rows[key(operation["name"], sub["name"])] = sub
for name, row in rows.items():
    if name not in EFFECTS: raise SystemExit(f"no effects for {name}")
    row["effects"] = EFFECTS[name]
    row.pop("effect", None)
for flag in catalogue["flags"]:
    if flag["name"] in FLAG_EFFECTS: flag["effects"] = FLAG_EFFECTS[flag["name"]]

for name, verbs in VERBS.items():
    row = rows[name]
    named = [word for match in re.finditer(rf"{name} ([a-z|-]+)", row["synopsis"]) for word in match[1].split("|")]
    if unknown := [word for word in named if word not in verbs]: raise SystemExit(f"verbs of {name} without a declaration: {unknown}")
    row["verbs"] = [{"name": word, **verbs[word]} for word in dict.fromkeys(named)]
dependents = "dependents" in [row["name"] for row in rows["fleet broken"]["verbs"]] and "--direct" in rows["fleet broken"].get("flags", [])

for tool in surface.pop("tools") + NEW_TOOLS + ([DEPENDENTS] if dependents else []):
    tool = dict(tool)
    name = key(tool.pop("operation"), tool.pop("subcommand", ""))
    row = rows[name]
    public = tool.get("name") or name.replace(" ", "_").replace("-", "_")
    bound = [flag for flag, value in tool.get("bind", {}).items() if value]
    effects = set(row["effects"])
    for flag in bound:
        effects -= set(FLAG_EFFECTS.get(flag, {}).get("removes", []))
        effects |= set(FLAG_EFFECTS.get(flag, {}).get("adds", []))
    declared = tool.pop("effects", None)
    # The only action this tool can pass is `status`, which reads.
    if public == "service_host": tool["effects"], effects = R, set(R)
    if declared: tool["effects"], effects = declared, set(declared)
    if tool["kind"] == "query" and effects - {r, x}: raise SystemExit(f"query tool {public} has effects {sorted(effects)}")
    if d in effects:
        tool.setdefault("annotations", {})["destructiveHint"] = True
    row.setdefault("mcp", {}).setdefault("tools", []).append(tool)
DOWNLOADS = text(" Downloads the locked, hash-verified packages that are missing; nothing with SEMIO_REPO_DOWNLOADS=off.", " Lädt fehlende, gesperrte und per Prüfsumme geprüfte Pakete herunter; mit SEMIO_REPO_DOWNLOADS=off nichts.")
for name in ("tools setup", "dependencies sync", "dependencies lock", "dependencies ensure"):
    for tool in rows[name].get("mcp", {}).get("tools", []):
        if "summary" not in tool: tool["summary"] = dict(rows[name]["summary"])
        for language, note in DOWNLOADS.items(): tool["summary"][language] += note
rows["fleet collect"]["mcp"] = {"excluded": text("Deletes on other machines; a person decides that.", "Löscht auf anderen Rechnern; das entscheidet eine Person.")}
for tool in rows["land"].get("mcp", {}).get("tools", []):
    for positional in tool.get("positional", []):
        if positional["name"] == "words": positional["refuse"] = ["--rebase"]
for excluded in surface.pop("excluded") :
    name = key(excluded["operation"], excluded.get("subcommand", ""))
    if name in DROPPED: continue
    if "tools" not in rows[name].get("mcp", {}): rows[name]["mcp"] = {"excluded": excluded["reason"]}

fleet = surface["fleet"]
remote_routes, remote_excluded = fleet.pop("routes"), fleet.pop("excluded")
placed = set()
for operation in catalogue["operations"]:
    entries = [(operation["name"], operation)] + [(key(operation["name"], sub["name"]), sub) for sub in operation.get("subcommands", [])]
    for name, row in entries:
        remote = row.get("remote")
        if not remote: continue
        verb = remote.get("verb")
        ident = key(operation["name"], verb) if row is operation and verb else name
        if ident in remote_routes: remote["mcp"] = {"route": remote_routes[ident]}; placed.add(ident)
        elif ident in remote_excluded: remote["mcp"] = {"excluded": remote_excluded[ident]}; placed.add(ident)
left = (set(remote_routes) | set(remote_excluded)) - placed
if left: raise SystemExit(f"remote decisions without a catalogue row: {sorted(left)}")

if "mcp" not in rows["fleet run"]: rows["fleet run"]["mcp"] = {"fleet": True}
covered = {name for name, row in rows.items() if "mcp" in row}
for operation in catalogue["operations"]:
    if operation["name"] in covered: continue
    subs = [key(operation["name"], sub["name"]) for sub in operation.get("subcommands", [])]
    if operation["name"] == "fleet": subs = [name for name in subs if name != "fleet run"]
    missing = [name for name in subs or [operation["name"]] if name not in covered]
    if missing: raise SystemExit(f"no MCP decision for {missing}")


definitions = schema["definitions"]
definitions.pop("Effect")
definitions["Effects"] = {"description": "What running the command can do; the same values as the command declaration.", "type": "array", "minItems": 1, "uniqueItems": True, "items": {"enum": [r, w, d, x, p]}}
definitions["Mcp"] = {"description": "How agents reach the command: the tools that run it, the fleet routes, or why it is not offered.", "type": "object", "minProperties": 1, "maxProperties": 1, "additionalProperties": False,
    "properties": {"tools": {"type": "array", "minItems": 1, "items": {"type": "object"}}, "fleet": {"const": True}, "excluded": {"$ref": "#/definitions/LocalizedText"}}}
for name in ("Operation", "Subcommand"):
    properties = definitions[name]["properties"]
    properties.pop("effect", None)
    properties["effects"] = {"$ref": "#/definitions/Effects"}
    properties["mcp"] = {"$ref": "#/definitions/Mcp"}
    definitions[name]["required"] = [key for key in definitions[name]["required"] if key != "effect"] + ["effects"]
definitions["Remote"]["properties"]["mcp"] = {"description": "The fleet tool route that runs this remotely, or why there is none.", "type": "object", "minProperties": 1, "maxProperties": 1, "additionalProperties": False,
    "properties": {"route": {"type": "object"}, "excluded": {"$ref": "#/definitions/LocalizedText"}}}
changes = {"type": "array", "uniqueItems": True, "items": {"enum": [r, w, d, x, p]}}
definitions["Flag"]["properties"]["effects"] = {"description": "What passing the flag adds to or takes from the effects of the command.", "type": "object", "additionalProperties": False, "properties": {"adds": changes, "removes": changes}}

# The policy holds no exposure decision any more; its schema refuses one.
surface_schema = json.loads((REPO / SURFACE_SCHEMA).read_text())
for name, keys in (("Policy", ("tools", "excluded")), ("Fleet", ("routes", "excluded"))):
    definition = surface_schema["$defs"][name]
    definition["required"] = [key for key in definition["required"] if key not in keys]
    for key in keys:
        definition["properties"].pop(key)

definitions["Subcommand"]["properties"]["verbs"] = {"description": "The verbs the subcommand takes, each with its own effects and, where agents must not use it, the reason.", "type": "array", "minItems": 1,
    "items": {"type": "object", "additionalProperties": False, "required": ["name", "effects"], "properties": {"name": {"type": "string", "pattern": "^[a-z][a-z-]*$"}, "effects": {"$ref": "#/definitions/Effects"}, "excluded": {"$ref": "#/definitions/LocalizedText"}}}}

if "--apply" in sys.argv or "--out" in sys.argv:
    for path, wanted in ((CATALOGUE, catalogue), (SCHEMA, schema), (SURFACE, surface), (SURFACE_SCHEMA, surface_schema)):
        if OUT != REPO:
            (OUT / path).parent.mkdir(parents=True, exist_ok=True)
            (OUT / path).write_text((REPO / path).read_text())
        save(OUT / path, wanted)
print(len(rows), "catalogue commands,", sum(len(row.get("mcp", {}).get("tools", [])) for row in rows.values()), "tools")
