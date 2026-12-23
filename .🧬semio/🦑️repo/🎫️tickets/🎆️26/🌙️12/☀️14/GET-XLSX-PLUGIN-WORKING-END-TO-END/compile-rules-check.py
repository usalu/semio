#!/usr/bin/env python3
"""🧱️ Checks the XLSX artifact against the rules only a build's macro expansion or admission finds.

Usage, from the repository root: .venv/bin/python -I <T>/compile-rules-check.py [stage] [--no-limits]
The effective source is <stage>/tree over the live tree, without the stage's deletes; no stage means the live tree.
Exit code 1 when a finding would fail a build or a generated-mirror law."""

import json
import os
import re
import subprocess
import sys

ROOT = os.getcwd()
ARGS = [a for a in sys.argv[1:] if not a.startswith("--")]
STAGE = ARGS[0] if ARGS else None
HERE = os.path.dirname(os.path.abspath(__file__))
PLUGIN = "✏️s/🔌️plugins/🗄️stdio"
X = PLUGIN + "/🗿️artifacts/📕️xlsx"
SUBSETS = X + "/🏅️standards/🔖️ecma-376/🪆️subsets"
BASE = SUBSETS + "/🧱️base"
DELETES = set(json.load(open(os.path.join(STAGE, "stage.json"))).get("deletes", [])) if STAGE else set()
errors, warnings = [], []


def files_under(top):
    found = {}
    for base in [ROOT] + ([os.path.join(STAGE, "tree")] if STAGE else []):
        for directory, directories, names in os.walk(os.path.join(base, top)):
            directories[:] = [d for d in directories if d not in ("target", "node_modules")]
            for name in names:
                path = os.path.relpath(os.path.join(directory, name), base)
                if not (base == ROOT and path in DELETES):
                    found[path] = os.path.join(directory, name)
    return found


FILES = files_under(PLUGIN)


def read(path):
    with open(FILES.get(path, os.path.join(ROOT, path)), encoding="utf-8") as handle:
        return handle.read()


def code(text):
    return re.sub(r"(?m)^\s*//.*$", "", text)


def fail(where, message):
    errors.append(f"{where.replace(SUBSETS + '/', '')}: {message}")


def kebab(name):
    return re.sub(r"(?<=[a-z0-9])(?=[A-Z])|(?<=[A-Z])(?=[A-Z][a-z])", "-", name).lower()


def is_kebab(value):
    return bool(re.fullmatch(r"[a-z][a-z0-9]*(-[a-z0-9]+)+", value or ""))


def stem(directory):
    return re.sub(r"^[^a-z0-9]+", "", directory)


VERBS = dict(re.findall(r'\("([a-z]+)", "([A-Za-z]+)"\)', read("🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🎮️command/🦀️.rs").split("APPROVED_VERBS: &[(&str, &str)] = &[")[1].split("];")[0]))
HOT = json.loads(read("🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🧬️schema/🔣️retire-cold.json"))["hotValues"]
KEYS = {"schemaVersion", "owner", "semanticKind", "displayName", "emoji", "aggregateVariant", "payloadSchema", "textOpcode", "binaryTag", "invertibility", "diffParticipation", "outcomeClasses", "composition", "requiredLanguageSurfaces"}
ENUMS = {"invertibility": {"self", "explicit-mutation", "plan", "non-invertible"}, "diffParticipation": {"detect", "apply-only", "plan", "none"}, "composition": {"atomic", "composite"}}
LISTS = {"outcomeClasses": {"applied", "no-op", "empty", "disjoint", "rejected"}, "requiredLanguageSurfaces": {"rust", "typescript", "graphql", "protobuf", "json-schema", "text", "binary"}}

SCHEMA_IDS = {}
for path in sorted(FILES):
    if path.endswith(".json") and "/🧬️schema" in path and not any(f"/{c}/" in path for c in ("🧫️fixtures", "🧪️fixtures", "🧪️tests")):
        try:
            document = json.loads(read(path))
        except ValueError as error:
            if path.startswith(X):
                fail(path, f"invalid JSON: {error}")
            continue
        if isinstance(document, dict) and isinstance(document.get("$id"), str):
            if document["$id"] in SCHEMA_IDS and path.startswith(X):
                warnings.append(f"{path.replace(SUBSETS + '/', '')}: $id also declared by {SCHEMA_IDS[document['$id']].replace(SUBSETS + '/', '')} (the schema index picks one deterministically)")
            SCHEMA_IDS[document["$id"]] = path


def references(value):
    if isinstance(value, dict):
        for key, item in value.items():
            if key == "$ref" and isinstance(item, str) and not item.startswith("#"):
                yield item.split("#")[0]
            else:
                yield from references(item)
    elif isinstance(value, list):
        for item in value:
            yield from references(item)


SOURCES = {path: code(read(path)) for path in FILES if path.startswith(X) and path.endswith(".rs") and "/🧪️tests/" not in path}


def aggregate(directory):
    source_path = directory + "/🦀️.rs"
    source = code(read(source_path))
    match = re.search(r"#\[mutations\([^\]]*\)\][^{]*?pub enum (\w+) \{(.*?)\n\}", source, re.S)
    if not match:
        return fail(source_path, "no mutation enum found")
    name, body = match.groups()
    modules = {module: path for path, module in re.findall(r'#\[path = "([^"]+)"\]\s*(?:pub(?:\([a-z]+\))? )?mod (\w+);', source)}
    rows, uses = [], re.findall(r"(?m)^(?:pub )?use ([\w:{}, ]+);", source)
    for variant, payload in re.findall(r"(?m)^\s*(\w+)\(([\w:]+)\),", body):
        parts = payload.split("::")
        if len(parts) == 1:
            owner = next((u for u in uses if re.search(rf"\b{payload}\b", u)), "")
            parts = [p for p in owner.split("::") if p in modules][:1] + [payload]
        module = next((p for p in parts[:-1] if p in modules), None)
        leaf = os.path.normpath(os.path.join(directory, modules[module])) if module else None
        if not leaf or leaf not in SOURCES:
            leaf = next((path for path, text in SOURCES.items() if path.startswith(directory + "/") and re.search(rf"pub struct {parts[-1]}\b", text)), None)
        if not leaf:
            fail(source_path, f"{variant}: leaf source of {payload} not resolved")
            continue
        rows.append((variant, parts[-1], leaf))
    unresolved = len(re.findall(r"(?m)^\s*\w+\(", body)) - len(rows)
    if unresolved:
        fail(source_path, f"{unresolved} variants unresolved")

    descriptors = {}
    for variant, payload, leaf in rows:
        owner = os.path.dirname(leaf)
        if os.path.basename(owner) == "🧬️schema":
            owner = os.path.dirname(owner)
        text = code(read(leaf))
        where = owner + " " + variant
        if os.path.basename(leaf) != "🦀️.rs" or os.path.dirname(owner) != directory:
            fail(where, "leaf is not 🦀️.rs of a direct child of the mutation collection")
        if not re.search(rf"derive\([^)]*MutationLeaf[^)]*\)\]\s*(?:#\[[^\n]*\]\s*)*pub (?:struct|enum) {payload}\b", text):
            fail(where, f"{payload} does not derive MutationLeaf in {leaf.rsplit('/', 2)[-2]}")
        pattern = rf"impl [\w:]*MutationKind<[^{{]*\b{name}>\s+for {payload}\b.*?SEMANTICS[^=]*=[^{{]*\{{([^}}]*)\}}"
        semantics = next((found for found in (re.search(pattern, other, re.S) for other in SOURCES.values() if "SEMANTICS" in other) if found), None)
        if not semantics:
            fail(where, "SEMANTICS not found")
            continue
        semantic = dict(re.findall(r'(\w+): "([^"]*)"', semantics.group(1)))
        if semantic.get("verb") not in VERBS:
            fail(where, f"verb {semantic.get('verb')!r} is not approved")
        if semantic.get("kind") != kebab(variant):
            fail(where, f"kind {semantic.get('kind')!r} differs from kebab({variant})")
        if stem(os.path.basename(owner)) != semantic.get("kind"):
            warnings.append(f"{where.replace(SUBSETS + '/', '')}: folder differs from kind (rule of the leaf contract, not asserted)")
        if not semantic.get("entity", "").strip() or not semantic.get("record", "").strip():
            fail(where, "blank entity or record")
        elif semantic["record"] != variant:
            warnings.append(f"{where.replace(SUBSETS + '/', '')}: record {semantic['record']!r} differs from the variant")
        descriptor_path = owner + "/🔣️.json"
        if descriptor_path not in FILES:
            fail(where, "descriptor missing")
            continue
        pairs = json.loads(read(descriptor_path), object_pairs_hook=list)
        if len(pairs) != len(dict(pairs)):
            fail(where, "duplicate descriptor key")
        descriptor = json.loads(read(descriptor_path))
        descriptors[variant] = descriptor
        if set(descriptor) - {"editable"} != KEYS:
            fail(where, f"descriptor keys: missing {KEYS - set(descriptor)}, extra {set(descriptor) - KEYS - {'editable'}}")
            continue
        for key, expected in (("schemaVersion", 1), ("owner", owner), ("aggregateVariant", variant), ("semanticKind", semantic.get("kind"))):
            if descriptor[key] != expected:
                fail(where, f"descriptor {key} is {descriptor[key]!r}, expected {expected!r}")
        if not is_kebab(descriptor["semanticKind"]) or descriptor["textOpcode"] is not None and not is_kebab(descriptor["textOpcode"]):
            fail(where, "semanticKind and textOpcode need two or more kebab segments")
        if not descriptor["displayName"] or not descriptor["emoji"]:
            fail(where, "blank displayName or emoji")
        for key, allowed in ENUMS.items():
            if descriptor[key] not in allowed:
                fail(where, f"{key} {descriptor[key]!r}")
        for key, allowed in LISTS.items():
            values = descriptor[key]
            if not values or len(set(values)) != len(values) or set(values) - allowed:
                fail(where, f"{key} {values}")
        if "rust" not in descriptor["requiredLanguageSurfaces"]:
            fail(where, "rust surface missing")
        schema_path = owner + "/" + descriptor["payloadSchema"]
        if schema_path not in FILES:
            fail(where, "payload schema missing")
            continue
        schema = json.loads(read(schema_path))
        pending, seen = list(references(schema)), {schema.get("$id")}
        while pending:
            identifier = pending.pop()
            if identifier in seen or not identifier:
                continue
            seen.add(identifier)
            if identifier not in SCHEMA_IDS:
                (fail if "://" in identifier else warnings.__class__.append.__get__(warnings))(*((where, f"unresolved $ref {identifier}") if "://" in identifier else (f"{where}: relative $ref {identifier}",)))
                continue
            pending += references(json.loads(read(SCHEMA_IDS[identifier])))
        inverse = schema.get("x-semio-inverse-rows")
        if inverse is not None:
            if not inverse or set(inverse) - {"fixed", "perTarget", "bounded"} or "bounded" in inverse and len(inverse) != 1:
                fail(where, f"x-semio-inverse-rows {inverse}")
            for field in (inverse or {}).get("perTarget", {}):
                if not re.search(rf"pub {kebab(field).replace('-', '_')}: ", text):
                    fail(where, f"perTarget field {field} is not a field of {payload}")

    for key in ("semanticKind", "owner", "textOpcode", "binaryTag"):
        seen = {}
        for variant, descriptor in descriptors.items():
            value = descriptor.get(key)
            if value is None:
                continue
            if value in seen:
                fail(source_path, f"{key} {value!r} used by {seen[value]} and {variant}")
            seen[value] = variant

    if "retire_cold" not in re.search(r"#\[mutations\(([^\]]*)\)\]", source).group(1):
        for path in FILES:
            if path.startswith(directory + "/") and path.endswith(".rs") and path != source_path and not re.search("/(🧪️tests|🧫️fixtures|📦️packages|🎯️targets)/", path):
                for item in re.findall(r"\b(?:struct|enum|union)\s+\w+[^{;(]*[({][^;]*?\n\}|\btype\s+\w+[^;]*;", code(read(path)), re.S):
                    for hot in HOT:
                        if re.search(rf"\b{hot}\b", item):
                            fail(path, f"hot value {hot} needs #[mutations(retire_cold)]")
    mirrors(directory, name, [(v, descriptors[v]) for v, _, _ in rows if v in descriptors])
    return len(rows)


def mirrors(directory, name, rows):
    subset = os.path.dirname(os.path.dirname(directory)) if os.path.basename(os.path.dirname(directory)) == "🧬️schema" else os.path.dirname(directory)
    text_directory = subset + "/🚪️io/📝️text/🧬️mutations"
    optional = lambda path: read(path) if path in FILES else None
    union, proto, graphql, typescript = (optional(directory + "/" + f) for f in ("🔣️.json", "🛰️.proto", "🔗️.graphql", "🟦️.ts"))
    grammar, printer = optional(text_directory + "/📖️.grammar.semio"), optional(text_directory + "/🦀️.rs")
    union_kinds = None
    if union is not None:
        identifiers = [r for r in references(json.loads(union))]
        union_kinds = set()
        for identifier in identifiers:
            path = SCHEMA_IDS.get(identifier)
            if path is None:
                fail(directory + "/🔣️.json", f"unresolved $ref {identifier}")
            elif path.startswith(directory + "/"):
                owner = directory + "/" + path[len(directory) + 1:].split("/")[0]
                union_kinds.add(json.loads(read(owner + "/🔣️.json"))["semanticKind"] if owner + "/🔣️.json" in FILES else stem(owner.rsplit("/", 1)[1]))
        if len(identifiers) != len(set(identifiers)):
            fail(directory + "/🔣️.json", "duplicate $ref")
    alternatives = re.search(r"(?m)^document\s*=\s*(.+)$", grammar) if grammar else None
    alternatives = [a.strip() for a in alternatives.group(1).split("|")] if alternatives else None
    for variant, descriptor in rows:
        kind, surfaces, missing = descriptor["semanticKind"], set(descriptor["requiredLanguageSurfaces"]), []
        camel = variant[0].lower() + variant[1:]
        if union_kinds is not None and kind not in union_kinds:
            missing.append("union 🔣️.json")
        if "protobuf" in surfaces and not (proto and re.search(rf"\b{variant}\b", proto)):
            missing.append("🛰️.proto")
        if "graphql" in surfaces and not (graphql and re.search(rf"\b({kind.upper().replace('-', '_')}|{variant}\w*)\b", graphql)):
            missing.append("🔗️.graphql")
        if "typescript" in surfaces and not (typescript and re.search(rf"'({camel}|{kind}|{variant})'", typescript)):
            missing.append("🟦️.ts")
        if printer is not None and f"{name}::" in printer:
            if not re.search(rf"{name}::{variant}\b", printer):
                missing.append("text printer")
            if not re.search(rf'"{kind}"', printer):
                missing.append("text parser")
        if grammar is not None:
            if alternatives is not None and kind not in alternatives:
                missing.append("grammar document")
            if not re.search(rf"(?m)^{kind}\s*=", grammar):
                missing.append("grammar production")
        if missing:
            fail(directory + " " + variant, "absent from " + ", ".join(missing))
    kinds = {d["semanticKind"] for _, d in rows}
    for extra in sorted((union_kinds or set()) - kinds):
        fail(directory + "/🔣️.json", f"names {extra}, which the enum lacks")
    for extra in sorted(set(alternatives or []) - kinds):
        fail(text_directory, f"grammar names {extra}, which the enum lacks")


def commands():
    editor = BASE + "/✏️editor"
    lists, sources = [], [p for p in FILES if p.startswith(editor + "/") and p.endswith(".rs") and "🧪️tests" not in p]
    source = code(read(editor + "/🦀️.rs"))
    for label, items in re.findall(r"\b(tools|host_tools|transient_tools): \[([^\]]*)\]", source):
        lists.append(re.findall(r'"([^"]+)"', items))
    declared = [tool for tools in lists for tool in tools]
    for tool in sorted({t for t in declared if declared.count(t) > 1}):
        fail(editor, f"tool {tool} is owned by two factory lists")
    ids = set()
    constant = r'const (\w+): &(?:\'static )?str = "([^"]+)";'
    everywhere = dict(pair for path in sources for pair in re.findall(constant, read(path)))
    for path in sources:
        if "/🎮️commands/" in path:
            text = code(read(path))
            names = {**everywhere, **dict(re.findall(constant, text))}
            for items in re.findall(r"const ACTIONS: \[[^\]]*\] = \[(.*?)\];", text, re.S):
                rows = re.findall(r'\(\s*"([a-z0-9-]+)"', items)
                for item in rows or [i.strip() for i in items.split(",") if i.strip()]:
                    value = item if rows else item.strip('"') if item.startswith('"') else names.get(item.rsplit("::", 1)[-1])
                    if value is None:
                        fail(path, f"action constant {item} not resolved")
                    else:
                        ids.add(value)
            for body in re.findall(r"fn action_id\(&self\)[^{]*\{(.*?)\n    \}", text, re.S):
                ids |= set(re.findall(r'=>\s*"([a-z][a-z0-9-]*)"', body))
    for tool in sorted(ids - set(declared)):
        fail(editor, f"command id {tool} is in no factory tool list")
    return len(ids), len(declared)


def wire():
    path = BASE + "/✏️editor/🎮️commands/🦀️.rs"
    text = code(read(path))
    encode, decode = text.split("fn decode_op", 1)
    pushed = [int(n) for n in re.findall(r"(?m)^\s*out\.push\((\d+)\);", encode.split("fn encode_op", 1)[1])]
    arms = {int(n) for n in re.findall(r"(?m)^            (\d+) =>", decode)}
    bound = int(re.search(r"if kind > (\d+)", decode).group(1))
    if len(pushed) != len(set(pushed)) or set(pushed) != arms or max(pushed) != bound:
        fail(path, f"command opcodes: encoded {sorted(pushed)}, decoded {sorted(arms)}, bound {bound}")
    roster = set(re.findall(r'"([^"]+)"', re.search(r"snapshot_editing_command_roster!\(\w+, \[(.*?)\]\)", text, re.S).group(1)))
    editor = code(read(BASE + "/✏️editor/🦀️.rs"))
    declared = {tool for items in re.findall(r"\b(?:tools|host_tools|transient_tools): \[([^\]]*)\]", editor) for tool in re.findall(r'"([^"]+)"', items)}
    if roster != declared:
        fail(path, f"tool roster differs from the factory lists: only roster {sorted(roster - declared)}, only factories {sorted(declared - roster)}")


def build_script():
    directory = BASE + "/🧬️schema/🧮️calculation/🎛️functions"
    for name, flags in json.loads(read(directory + "/🔣️.json")).items():
        if not re.fullmatch(r"[A-Z][A-Z0-9]*(\.[A-Z0-9]+)*", name) or len(set(flags)) != len(flags) or set(flags) - {"dependencies", "stableCache", "arrayFormula"}:
            fail(directory, f"build.rs refuses function {name} {flags}")
    units = json.loads(read(os.path.dirname(directory) + "/⚙️engineering/units.json"))
    for name, unit in units["units"].items():
        if not isinstance(unit.get("dimension"), str) or not unit.get("scale", 0) > 0 or unit.get("prefixPower") not in (0, 1, 2, 3):
            fail(directory, f"build.rs refuses unit {name}")
    for name, prefix in units["prefixes"].items():
        if not prefix.get("scale", 0) > 0 or not isinstance(prefix.get("binary"), bool):
            fail(directory, f"build.rs refuses prefix {name}")


def crates():
    for path in sorted(FILES):
        if path.startswith(X) and len(path) > 256:
            fail(path, f"path of {len(path)} characters exceeds 256")
        if path.startswith(X) and path.endswith(".rs"):
            text = code(read(path))
            for pattern in (r"compile_error!", r"const _\s*:\s*\(\)\s*=\s*(assert|\{)", r"#!?\[(deny|forbid)\("):
                if re.search(pattern, text):
                    warnings.append(f"{path.replace(SUBSETS + '/', '')}: local rule {pattern!r}, review by hand")


def limits():
    command = ["repo", "tools", "exec", "--light", "bun", "--", os.path.join(HERE, "compile-rules-limits.ts")] + ([os.path.abspath(STAGE)] if STAGE else [])
    output = subprocess.run(command, capture_output=True, text=True, cwd=ROOT)
    match = re.search(r"@@LIMITS@@(.*)", output.stdout + output.stderr)
    if not match:
        return fail("limits", f"measurement failed with exit code {output.returncode}")
    for row in json.loads(match.group(1))["rows"]:
        if "error" in row:
            warnings.append(f"limits {row.get('crate', row['manifest'])}: {row['error']}")
        elif row["value"] > row["limit"]:
            crate = row["crate"].replace("semio-s-artifact-stdio-", "")
            line = f"{crate} {row['unit']}: {row['value']} of {row['limit']} {row['axis']}"
            (errors if row["unit"] == "library" else warnings).append("limit " + line)


counts = {d.replace(SUBSETS + "/", ""): aggregate(d) for d in (BASE + "/🧬️schema/🧬️mutations", BASE + "/📌️worksheet-pin/🧬️mutations", SUBSETS + "/🔒️strict/🧬️schema/🧬️mutations", SUBSETS + "/🌉️transitional/🧬️schema/🧬️mutations")}
command_counts = commands()
wire()
build_script()
crates()
if "--no-limits" not in sys.argv:
    limits()
for line in sorted(warnings):
    print("note ", line)
for line in sorted(errors):
    print("ERROR", line)
print(f"mutations checked: {counts}; command ids {command_counts[0]}, declared tools {command_counts[1]}; {len(errors)} errors, {len(warnings)} notes")
sys.exit(1 if errors else 0)
