"""🍃️ Checks every norm mutation leaf and aggregate against the compile-time rules of the MutationLeaf and Mutations derives: `rustB-leaves.py <tree> [framework-tree]`."""
import json, os, re, sys

ROOT = os.path.realpath(sys.argv[1])
FRAMEWORK = os.path.join(os.path.realpath(sys.argv[-1]), "🧰️framework")
NORM = os.path.join(ROOT, "✏️s/🔌️plugins/📕️norm")
DERIVE = os.path.join(FRAMEWORK, "🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive")
KEYS = "schemaVersion owner semanticKind displayName emoji aggregateVariant payloadSchema textOpcode binaryTag invertibility diffParticipation outcomeClasses composition requiredLanguageSurfaces".split()
ENUMS = {"invertibility": "self explicit-mutation plan non-invertible", "diffParticipation": "detect apply-only plan none", "composition": "atomic composite", "outcomeClasses": "applied no-op empty disjoint rejected", "requiredLanguageSurfaces": "rust typescript graphql protobuf json-schema text binary"}
findings = []
relative = lambda path: os.path.relpath(path, ROOT)
report = lambda path, message: findings.append(f"{relative(path).split('🗿️artifacts/')[-1]} | {message}")
read = lambda path: open(path, encoding="utf-8").read()
bare = lambda code: re.sub(r'("(?:\\.|[^"\\])*")|//[^\n]*|/\*.*?\*/', lambda found: found.group(1) or "", code, flags=re.S)
kebab_ok = lambda value: isinstance(value, str) and re.fullmatch(r"[a-z][a-z0-9]*(-[a-z0-9]+)+", value) is not None


def kebab(name):
    out = ""
    for at, char in enumerate(name):
        if char in "_-":
            out += "-" if out and not out.endswith("-") else ""
            continue
        if char.isupper():
            before, after = name[at - 1] if at else "", name[at + 1] if at + 1 < len(name) else ""
            if (before.islower() or before.isdigit() or (before.isupper() and after.islower())) and out and not out.endswith("-"):
                out += "-"
        out += char.lower()
    return out


def block(code, start):
    depth, at = 0, code.index("{", start)
    for end in range(at, len(code)):
        depth += {"{": 1, "}": -1}.get(code[end], 0)
        if not depth:
            return code[at + 1:end]
    return code[at + 1:]


def unique_pairs(pairs):
    if len({key for key, _ in pairs}) != len(pairs):
        raise ValueError("duplicate key")
    return dict(pairs)


def strict_json(path):
    return json.loads(read(path), object_pairs_hook=unique_pairs)


command = read(os.path.join(FRAMEWORK, "🛍️products/💻️os/🔨️modules/📡️spr/🎮️command/🦀️.rs"))
verbs = set(re.findall(r'\(\s*"([a-z-]+)"\s*,', command[command.index("pub const APPROVED_VERBS"):command.index("];", command.index("pub const APPROVED_VERBS"))]))
authority = json.loads(read(os.path.join(DERIVE, "🔣️mutation-authority.json")))
shard_path = os.path.join(DERIVE, "🗂️schema-document-index/✏️s/🔌️plugins/📕️norm.json")
shard = json.loads(read(shard_path))["documents"] if os.path.exists(shard_path) else {}
if not shard:
    report(shard_path, "schema index shard of the norm plugin is missing")

sources, links = {}, []
for base, folders, files in os.walk(NORM):
    folders[:] = [name for name in folders if name not in ("target", "node_modules", "🗑️generated") and not name.startswith(".")]
    links += [os.path.join(base, name) for name in folders + files if os.path.islink(os.path.join(base, name))]
    for name in files:
        if name.endswith(".rs"):
            sources[os.path.join(base, name)] = bare(read(os.path.join(base, name)))
for link in links:
    report(link, "symlink in the norm tree")


def references(path):
    found, pending = [], [strict_json(path)]
    while pending:
        value = pending.pop()
        if isinstance(value, dict):
            reference = value.get("$ref")
            if isinstance(reference, str) and not reference.startswith("#"):
                found.append(reference.split("#")[0])
            pending += value.values()
        elif isinstance(value, list):
            pending += value
    return [item for item in found if item]


DERIVED = re.compile(r"#\[derive\(([^\]]*)\)\]((?:\s*#\[(?:[^\[\]]|\[(?:[^\[\]]|\[[^\]]*\])*\])*\])*)\s*(?:pub(?:\([^)]*\))?\s+)?(struct|enum)\s+(\w+)", re.S)
leaves, aggregates, seen = {}, [], set()
for path, code in sources.items():
    for found in DERIVED.finditer(code):
        derives = [item.strip().split("::")[-1] for item in found.group(1).split(",")]
        attributes, name = found.group(2), found.group(4)
        if "Mutations" in derives:
            attribute = re.search(r"#\[mutations\((.*?)\)\]\s*(?=#|$)", attributes, re.S)
            aggregates.append((path, name, attribute.group(1) if attribute else "", block(code, found.end())))
        if "MutationLeaf" not in derives:
            continue
        seen.add(path)
        facet = os.path.dirname(path)
        owner = os.path.dirname(facet) if os.path.basename(facet) == "🦠️mutation" else facet
        leaf = {"path": path, "name": name, "owner": owner, "root": os.path.dirname(owner), "descriptor": None}
        leaves.setdefault(name, []).append(leaf)
        if os.path.basename(path) != "🦀️.rs":
            report(path, "leaf source is not 🦀️.rs")
        if os.path.basename(leaf["root"]) != "🧬️mutations":
            report(path, "leaf owner is not directly inside a 🧬️mutations collection")
        if relative(leaf["root"]) in authority.get("mutationDomainOwners", {}):
            report(path, "leaf root is registered as domain-operation root")
        where = os.path.join(owner, "🔣️.json")
        try:
            descriptor = strict_json(where)
        except (OSError, ValueError) as error:
            report(where, f"descriptor unreadable: {error}")
            continue
        leaf["descriptor"] = descriptor
        missing, extra = [key for key in KEYS if key not in descriptor], [key for key in descriptor if key not in KEYS + ["editable"]]
        if missing or extra:
            report(where, f"descriptor keys: missing {missing}, unknown {extra}")
            continue
        if descriptor["schemaVersion"] != 1:
            report(where, "schemaVersion is not 1")
        if descriptor["owner"] != relative(owner):
            report(where, f"descriptor owner does not exactly match source owner: {descriptor['owner'].split('🧬️mutations/')[-1]} != {relative(owner).split('🧬️mutations/')[-1]}")
        for key in ("semanticKind", "displayName", "emoji", "aggregateVariant", "payloadSchema"):
            if not isinstance(descriptor[key], str) or not descriptor[key]:
                report(where, f"{key} is not a nonempty string")
        if not kebab_ok(descriptor["semanticKind"]):
            report(where, "semanticKind is not multi-segment kebab")
        if not re.fullmatch(r"[A-Z][A-Za-z0-9]*", str(descriptor["aggregateVariant"])):
            report(where, "aggregateVariant is not PascalCase")
        if descriptor["textOpcode"] is not None and not kebab_ok(descriptor["textOpcode"]):
            report(where, "textOpcode is neither null nor multi-segment kebab")
        tag = descriptor["binaryTag"]
        if tag is not None and not (isinstance(tag, int) and 0 <= tag < 2**32):
            report(where, "binaryTag is not a u32")
        for key, allowed in ENUMS.items():
            values = descriptor[key] if isinstance(descriptor[key], list) else [descriptor[key]]
            if not values or len(set(map(str, values))) != len(values) or any(value not in allowed.split() for value in values):
                report(where, f"{key} is not valid: {descriptor[key]}")
        if "rust" not in descriptor["requiredLanguageSurfaces"]:
            report(where, "requiredLanguageSurfaces lacks rust")
        if not re.search(r"mutation_leaf\s*\(\s*contract\s*=\s*::", attributes):
            report(path, "mutation_leaf contract attribute is missing")
        payload = str(descriptor["payloadSchema"])
        schema = os.path.join(owner, payload)
        if any(part in ("", ".", "..") for part in payload.split("/")) or not os.path.isfile(schema):
            report(where, f"payloadSchema is no file inside the leaf: {payload}")
            continue
        try:
            document = strict_json(schema)
            rows = document.get("x-semio-inverse-rows")
            if rows is not None:
                if not rows or set(rows) - {"fixed", "perTarget", "bounded"} or ("bounded" in rows and len(rows) > 1):
                    report(schema, "x-semio-inverse-rows is not valid")
                fields = block(code, found.end())
                for field in (rows.get("perTarget") or {}):
                    snake = re.sub(r"[A-Z]", lambda letter: "_" + letter.group(0).lower(), field)
                    if not re.search(rf"\b{snake}\s*:", fields):
                        report(schema, f"x-semio-inverse-rows perTarget {field} names no field of {name}")
            pending, visited = references(schema), {document.get("$id")}
            while pending:
                identity = pending.pop()
                if identity in visited or identity not in shard:
                    continue
                visited.add(identity)
                target = os.path.join(ROOT, shard[identity])
                if not os.path.isfile(target):
                    report(schema, f"indexed referenced document is missing: {shard[identity]}")
                    continue
                pending += references(target)
        except (OSError, ValueError) as error:
            report(schema, f"payload schema chain unreadable: {error}")

for path, code in sources.items():
    if "MutationLeaf" in code and path not in seen and re.search(r"#\[mutation_leaf\b", code):
        report(path, "mutation_leaf attribute without a recognised MutationLeaf derive (not judged)")


def semantics(leaf):
    for path, code in sources.items():
        if not path.startswith(leaf["owner"] + "/"):
            continue
        for found in re.finditer(rf"impl\b[^{{;]*MutationKind\b[^{{;]*\bfor\s+{leaf['name']}\b[^{{;]*", code):
            body = block(code, found.start())
            kind, verb = re.search(r'\bkind\s*:\s*"([^"]*)"', body), re.search(r'\bverb\s*:\s*"([^"]*)"', body)
            if kind and verb:
                return verb.group(1), kind.group(1)
    return None


members, unjudged = {}, 0
for path, name, attribute, body in aggregates:
    words = [word.strip() for word in attribute.split(",")]
    folder = os.path.dirname(path)
    root = os.path.dirname(folder) if "group" in words else folder
    if os.path.basename(path) != "🦀️.rs" or os.path.basename(root) != "🧬️mutations":
        report(path, f"aggregate {name} is not the 🦀️.rs of a mutation collection or group")
    variants = re.findall(r"(?:^|,)\s*(?:#\[[^\]]*\]\s*)*([A-Z]\w*)\s*\(\s*([\w:]+)\s*\)", body)
    if "grouped" in words:
        members[path] = (name, attribute, variants)
        continue
    roster = []
    for variant, kind_path in variants:
        candidates = [leaf for leaf in leaves.get(kind_path.split("::")[-1], []) if leaf["root"] == root]
        if len(candidates) > 1:
            module = kind_path.split("::")[0].replace("_", "-")
            candidates = [leaf for leaf in candidates if module in os.path.basename(leaf["owner"])] or candidates
        if len(candidates) != 1:
            elsewhere = [relative(leaf["owner"]) for leaf in leaves.get(kind_path.split("::")[-1], [])]
            report(path, f"{name}::{variant}: {len(candidates)} leaves named {kind_path.split('::')[-1]} under this mutation root (elsewhere: {elsewhere[:2]})")
            continue
        leaf = candidates[0]
        descriptor = leaf["descriptor"]
        if not descriptor or any(key not in descriptor for key in KEYS):
            continue
        roster.append((variant, leaf))
        if descriptor["aggregateVariant"] != variant:
            report(path, f"{name}::{variant}: descriptor aggregateVariant is {descriptor['aggregateVariant']}")
        if descriptor["semanticKind"] != kebab(variant):
            report(path, f"{name}::{variant}: descriptor semanticKind {descriptor['semanticKind']} != kebab of variant {kebab(variant)}")
        found = semantics(leaf)
        if not found:
            unjudged += 1
            print("unjudged", relative(leaf["path"]).split("🗿️artifacts/")[-1], file=sys.stderr)
            continue
        if found[1] != kebab(variant):
            report(leaf["path"], f"SEMANTICS.kind {found[1]} != kebab of variant {kebab(variant)}")
        if found[0] not in verbs:
            report(leaf["path"], f"SEMANTICS.verb {found[0]} is not approved")
    members[path] = (name, attribute, variants, roster)
    if "retire_cold" not in attribute:
        for source, code in sources.items():
            if source.startswith(root + "/") and source != path and not {"🧪️tests", "🧫️fixtures", "📦️packages", "🎯️targets"} & set(source.split("/")):
                for item in re.finditer(r"\b(?:struct|enum|union)\s+\w+[^{;(]*\{", code):
                    if re.search(r"\b(Dictionary|OrderedMap|ColdOwner)\b", block(code, item.start())):
                        report(path, f"{name} needs retire_cold: hot value in {relative(source).split('🧬️mutations/')[-1]}")


def unique(path, name, roster):
    for field in ("semanticKind", "owner", "textOpcode", "binaryTag"):
        held = {}
        for variant, leaf in roster:
            value = leaf["descriptor"][field]
            if value is None:
                continue
            if value in held:
                report(path, f"{name}: duplicate {field} {str(value).split('🧬️mutations/')[-1]} for {held[value]} and {variant}")
            held[value] = variant


by_name = {}
for path, entry in members.items():
    if len(entry) == 4:
        unique(path, entry[0], entry[3])
        by_name[(os.path.dirname(os.path.dirname(path)), entry[0])] = entry
for path, entry in members.items():
    if len(entry) != 3:
        continue
    name, attribute, variants = entry
    roster = []
    for variant, kind_path in variants:
        group = by_name.get((os.path.dirname(path), kind_path.split("::")[-1]))
        if not group:
            report(path, f"{name}::{variant}: group {kind_path} not found under this mutation root")
            continue
        roster += group[3]
    unique(path, name, roster)
    order = re.search(r"\border\s*=\s*([\w:]+)", attribute)
    if order:
        symbol = order.group(1).split("::")[-1]
        artifact = path.split("/🏅️standards/")[0]
        lists = [re.findall(r'"([^"]+)"', found.group(1)) for source, code in sources.items() if source.startswith(artifact + "/") for found in re.finditer(rf"\bconst\s+{symbol}\s*:\s*&(?:'static\s*)?\[[^\]]*\]\s*=\s*&\s*\[(.*?)\]\s*;", code, re.S)]
        kinds = [leaf["descriptor"]["semanticKind"] for _, leaf in roster]
        if not lists:
            report(path, f"{name}: order list {symbol} not read (not judged)")
        elif not any(sorted(items) == sorted(kinds) for items in lists):
            items = min(lists, key=lambda items: len(set(items) ^ set(kinds)))
            report(path, f"{name}: order {symbol} and leaves differ: {len(items)} listed, {len(kinds)} leaves, only listed {sorted(set(items) - set(kinds))[:6]}, only leaves {sorted(set(kinds) - set(items))[:6]}, repeated {sorted({item for item in items if items.count(item) > 1})[:6]}")

rostered = {leaf["path"] for entry in members.values() if len(entry) == 4 for _, leaf in entry[3]}
orphans = [leaf for group in leaves.values() for leaf in group if leaf["path"] not in rostered]
for finding in sorted(set(findings)):
    print(finding)
print(f"{sum(map(len, leaves.values()))} leaves, {len(aggregates)} aggregates, {len(rostered)} leaves in a roster, {len(orphans)} in none, {unjudged} without readable SEMANTICS, {len(set(findings))} findings", file=sys.stderr)
for leaf in orphans[:8]:
    print("unrostered", relative(leaf["owner"]).split("🗿️artifacts/")[-1], file=sys.stderr)
