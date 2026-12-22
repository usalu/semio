"""Independent oracle of the policy reads: follows the module tree of every crate of the native collector, finds every policy name it reads with the type it expects, and prints {"files","reads":[{"file","path","type"}],"dynamic"}.
An optional argument names a schema document; then the reads are judged against its `definitions.Policy.const` (and, when the `jsonschema` library is installed, by it too) and the violations are printed as "missing"."""
import json, pathlib, re, sys

native = pathlib.Path(__file__).resolve().parents[2]
FUNCTION = re.compile(r"^(?:pub )?fn (\w+)\(([^)]*)\)[^{\n]*\{(.*?)(?:\}[ \t]*$|^\}$)", re.M | re.S)
MODULE = re.compile(r'^#\[path = "([^"]+)"\]\s*\n(?:pub )?mod \w+;', re.M)
TYPES = {"u64": "count", "str": "word", "array": "list", "f64": "number", None: "any"}


def compiled():
    queue = []
    for manifest in sorted(native.glob("🗑️unit-hashes/**/Cargo.toml")) + sorted(native.glob("🚰️gc-once/**/Cargo.toml")):
        library = re.search(r'^\[lib\]\s*\npath = "([^"]+)"', manifest.read_text(encoding="utf-8"), re.M)
        if library:
            queue.append((manifest.parent / library.group(1)).resolve())
    seen = []
    while queue:
        path = queue.pop(0)
        if path in seen or "🧪️tests" in path.parts:
            continue
        seen.append(path)
        queue += [(path.parent / child).resolve() for child in MODULE.findall(path.read_text(encoding="utf-8"))]
    return seen


def subscripts(text):
    return re.findall(r'\["(\w+)"\]', text)


def helpers(text):
    found = {"word": ([], "word"), "number": ([], "count"), "words": ([], "list")}
    declared = re.search(r"^fn rules\(\).*$", text, re.M)
    if declared:
        found["rules"] = (subscripts(declared.group(0)), "any")
    for name, parameters, body in FUNCTION.findall(text):
        kinds = [part.split(":", 1)[1].strip() for part in parameters.split(", ") if ":" in part and not part.startswith("values:")]
        if not kinds or any(not re.fullmatch(r"&(?:'static )?str", kind) for kind in kinds):
            continue
        cast = re.search(r"\.as_(u64|str|array|f64)\b", body)
        direct = re.search(r'\bpolicy\(\)((?:\["\w+"\]|\[\w+\])+)', body)
        if direct:
            found[name] = (subscripts(direct.group(1)), TYPES[cast and cast.group(1)])
            continue
        if re.search(r"\brules\(\)", body):
            found[name] = (found["rules"][0] + subscripts(body), TYPES[cast and cast.group(1)])
            continue
        for inner, (prefix, inherited) in list(found.items()):
            call = re.search(rf'\b{inner}\((?:"(\w+)")?', body) if inner != name else None
            if call:
                nested = prefix + ([call.group(1)] if call.group(1) else []) + subscripts(body)
                found[name] = (nested, TYPES[cast.group(1)] if cast else inherited)
                break
    return found


def scan(path):
    text = path.read_text(encoding="utf-8")
    local, reads, dynamic = helpers(text), [], []
    code = FUNCTION.sub(lambda m: "" if m.group(1) in local else m.group(0), text)
    code = "\n".join(line for line in code.splitlines() if not line.lstrip().startswith("//"))
    for chain, cast in re.findall(r'\bpolicy\(\)((?:\["\w+"\])+)(?:\.as_(\w+)\(\))?', code):
        reads.append((subscripts(chain), TYPES.get(cast or None, "any")))
    for chain, cast in re.findall(r'\brules\(\)((?:\["\w+"\])+)(?:\.as_(\w+)\(\))?', code):
        reads.append((local["rules"][0] + subscripts(chain), TYPES.get(cast or None, "any")))
    calls = [(name, name, code) for name in local if name != "rules"]
    for alias, variable, body in re.findall(r"let (\w+) = \|(\w+): &str\|(.*)$", code, re.M):
        for name in local:
            if re.search(rf"\b{name}\({variable}\)", body):
                calls.append((alias, name, code))
                code = code.replace(f"{name}({variable})", "")
    for _, variable, items, body in re.findall(r'^([ \t]*)for (\w+) in \[((?:"\w+"(?:, )?)+)\] \{\n(.*?)^\1\}', code, re.M | re.S):
        for name in local:
            if re.search(rf"\b{name}\({variable}\)", body):
                reads += [(local[name][0] + [item], local[name][1]) for item in re.findall(r'"(\w+)"', items)]
                code = code.replace(f"{name}({variable})", "")
    for called, name, _ in calls:
        prefix, kind = local[name]
        for match in re.finditer(rf"(?<![\w.:])(?:super::)?\b{called}\(", code):
            rest = code[match.end():]
            literal = re.match(r'"(\w+)"(?:,\s*"(\w+)")?', rest)
            if not literal:
                if not rest.startswith(")"):
                    dynamic.append(f"{path.relative_to(native)}: {called}({rest.splitlines()[0][:40]}")
                continue
            names = [part for part in literal.groups() if part]
            if prefix[:2] != ["kick", "mechanisms"]:
                names = names[:1]
            tail = re.match(r'"\w+"(?:,\s*"\w+")?(?:,[^\n]*?)?\)((?:\["\w+"\])*)(?:\.as_(\w+)\(\))?', rest)
            extra, cast = (subscripts(tail.group(1)), tail.group(2)) if tail else ([], None)
            reads.append((prefix + names + extra, TYPES.get(cast, "any") if cast else ("any" if extra else kind)))
    return [{"file": str(path.relative_to(native)), "path": p, "type": t} for p, t in reads], dynamic


def holds(value, kind):
    if kind == "count":
        return type(value) is int and value >= 0
    if kind == "number":
        return type(value) in (int, float)
    if kind == "word":
        return isinstance(value, str)
    if kind == "list":
        return isinstance(value, list)
    return value is not None


def library_verdict(policy, reads):
    try:
        import jsonschema
    except ImportError:
        return None
    shapes = {"count": {"type": "integer", "minimum": 0}, "number": {"type": "number"}, "word": {"type": "string"}, "list": {"type": "array"}, "any": {"not": {"type": "null"}}}
    refused = set()
    for read in reads:
        schema = shapes[read["type"]]
        for part in reversed(read["path"]):
            schema = {"type": "object", "required": [part], "properties": {part: schema}}
        if not jsonschema.Draft202012Validator(schema).is_valid(policy):
            refused.add(".".join(read["path"]))
    return sorted(refused)


sources = compiled()
reads, dynamic = [], []
for source in sources:
    found, unknown = scan(source)
    reads += found
    dynamic += unknown
report = {"files": len(sources), "reads": reads, "dynamic": dynamic}
if len(sys.argv) > 1:
    policy = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))["definitions"]["Policy"]["const"]
    missing = set()
    for read in reads:
        value = policy
        for part in read["path"]:
            value = value.get(part) if isinstance(value, dict) else None
        if not holds(value, read["type"]):
            missing.add(f'{".".join(read["path"])} ({read["type"]}) read by {read["file"]}')
    report = {**report, "reads": len(reads), "missing": sorted(missing), "library": library_verdict(policy, reads)}
print(json.dumps(report, ensure_ascii=False, indent=1))
