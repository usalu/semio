"""🔑️ Keys that the committed ISO 16757 documents lack, misspell or invent, judged against the JSON schemas; reading only.

`python3 -I iso16757-missing-keys.py` from the repository root; `--calibrate` also judges damaged copies in memory and expects each to be reported.
"""
import copy, glob, json, os, re, sys, zlib
A = os.path.join(os.getcwd(), "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any")
read = lambda path: open(path, encoding="utf-8").read()
SCHEMAS = {}
for path in glob.glob(glob.escape(A) + "/🧬️schema/**/🔣️.json", recursive=True):
    schema = json.loads(read(path))
    if isinstance(schema, dict) and schema.get("$id"):
        SCHEMAS[schema["$id"]] = schema
BASE = "https://json.schemas.assets.semio-tech.com/s/norm/iso16757/"
SNAPSHOT = SCHEMAS[BASE + "snapshot.json"]
TYPES = {"object": dict, "array": list, "string": str, "boolean": bool, "null": type(None)}


def is_type(value, name):
    if name in ("number", "integer"):
        return isinstance(value, (int, float)) and not isinstance(value, bool) and (name == "number" or value == int(value))
    return isinstance(value, TYPES[name])


def judge(value, node, root, at="$"):
    """⚖️ Every violation of required, unknown, typed, enumerated and constant members of `value`."""
    if node is True or not node:
        return []
    if "$ref" in node:
        base, _, pointer = node["$ref"].partition("#")
        if base and base not in SCHEMAS:
            return [f"{at}: schema {base} not found"]
        root = SCHEMAS[base] if base else root
        target = root
        for part in [p for p in pointer.split("/") if p]:
            target = target[part.replace("~1", "/").replace("~0", "~")]
        return judge(value, target, root, at)
    out = []
    for word in ("anyOf", "oneOf"):
        if word in node:
            tries = [judge(value, branch, root, at) for branch in node[word]]
            if all(tries):
                out += min(tries, key=lambda t: (any("is not the constant" in e for e in t), any("is no " in e for e in t), len(t)))
    for branch in node.get("allOf", []):
        out += judge(value, branch, root, at)
    names = node.get("type")
    if names:
        names = names if isinstance(names, list) else [names]
        if not any(is_type(value, name) for name in names):
            return out + [f"{at}: is no {'/'.join(names)}"]
    if "const" in node and value != node["const"]:
        out.append(f"{at}: is not the constant {node['const']!r}")
    if "enum" in node and value not in node["enum"]:
        out.append(f"{at}: {value!r} is not listed")
    if isinstance(value, dict):
        known = node.get("properties", {})
        out += [f"{at}: missing {key}" for key in node.get("required", []) if key not in value]
        for key, entry in value.items():
            if key in known:
                out += judge(entry, known[key], root, f"{at}.{key}")
            elif node.get("additionalProperties") is False:
                out.append(f"{at}: unknown {key}")
            elif isinstance(node.get("additionalProperties"), dict):
                out += judge(entry, node["additionalProperties"], root, f"{at}.{key}")
    if isinstance(value, list) and isinstance(node.get("items"), dict):
        for index, entry in enumerate(value):
            out += judge(entry, node["items"], root, f"{at}[{index}]")
    return out


def kebab(name):
    return re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "-", name).lower()


NAMES, TAGGED, MAPS = set(), {}, set()


def collect(node):
    if isinstance(node, dict):
        properties = node.get("properties", {})
        if isinstance(properties, dict):
            NAMES.update(k for k in properties if isinstance(k, str))
            MAPS.update(kebab(k) for k, v in properties.items() if isinstance(v, dict) and isinstance(v.get("additionalProperties"), dict))
            if "const" in properties.get("kind", {}):
                TAGGED[properties["kind"]["const"]] = (set(properties), set(node["required"]))
        for child in node.values():
            collect(child)
    elif isinstance(node, list):
        for child in node:
            collect(child)


collect(SNAPSHOT)


WORDS = {}
for path in glob.glob(glob.escape(A) + "/🧬️schema/📸️snapshot/**/🦀️.rs", recursive=True):
    WORDS.update({variant: word for word, variant in re.findall(r'#\[dsl\(key = "([^"]+)"[^\]]*\)\]\s*([A-Z]\w*)', read(path))})


def text_keys(text):
    """🗣️ Record keys must be the kebab form of a schema name, keys of a tagged value its exact schema names, all present."""
    out = []
    bare = re.sub(r'"(?:\\.|[^"\\])*"', lambda m: '"' + "x" * (len(m.group(0)) - 2) + '"', text)
    blocks = []
    for m in re.finditer(r'\bkind="', bare):
        start = bare.rfind("{", 0, m.start())
        depth, end = 0, start
        for end in range(start, len(bare)):
            depth += (bare[end] == "{") - (bare[end] == "}")
            if not depth:
                break
        blocks.append((start, end))
        tag = text[m.end():text.index('"', m.end())]
        flat, level = "", 0
        for i in range(start + 1, end):
            level -= bare[i] in "}]"
            flat += bare[i] if not level else " "
            level += bare[i] in "{["
        keys = re.findall(r"([\w-]+)=", flat)
        line = text.count("\n", 0, start) + 1
        if tag not in TAGGED:
            out.append(f"line {line}: unknown kind {tag}")
            continue
        known, required = TAGGED[tag]
        out += [f"line {line}: {tag}: missing {k}" for k in sorted(required - set(keys))]
        out += [f"line {line}: {tag}: unknown {k}" for k in keys if k not in known]
    allowed = {kebab(n) for n in NAMES}
    holders, stack = {}, []
    for i, sign in enumerate(bare):
        if sign in "{[":
            stack.append((re.search(r"([\w.-]+)=$", bare[max(0, i - 80):i]) or [None, None])[1])
        elif sign in "}]" and stack:
            stack.pop()
        holders[i] = stack[-1] if stack else None
    for m in re.finditer(r"(?<![\w.-])([A-Za-z_][\w.-]*)(?==)|(?<![\w.-])([a-z][\w-]*)(?=:[A-Z]+)", bare):
        if any(a < m.start() < b for a, b in blocks) or holders[m.start()] in MAPS:
            continue
        key = m.group(1) or m.group(2)
        if key not in allowed:
            out.append(f"line {text.count(chr(10), 0, m.start()) + 1}: no schema name: {key}")
    return out


TOKEN = re.compile(r'\s*("(?:\\.|[^"\\])*"|[\[\]{}]|[^\s\[\]{}"=]+=?|=)')


class Reader:
    """📖️ A text document as its JSON form, read along the snapshot schema; a key no open record knows is an error."""

    def __init__(self, text):
        self.tokens = [m.group(1) for m in TOKEN.finditer(text)]
        self.at = 3

    def peek(self):
        return self.tokens[self.at] if self.at < len(self.tokens) else ""

    def take(self, expected=None):
        token = self.peek()
        assert token and (expected is None or token == expected), f"token {self.at}: {token!r} where {expected!r} belongs, after {self.tokens[max(0, self.at - 6):self.at]}"
        self.at += 1
        return token

    @staticmethod
    def plain(node):
        while True:
            if "$ref" in node:
                node = SNAPSHOT["$defs"][node["$ref"].split("/")[-1]]
                continue
            branches = [b for w in ("anyOf", "oneOf") for b in node.get(w, []) if b.get("type") != "null"]
            if len(branches) == 1:
                node = branches[0]
                continue
            return node, branches

    def record(self, properties, closed):
        names, out = {kebab(k): k for k in properties}, {}
        while True:
            token = self.peek()
            key = token[:-1] if token.endswith("=") else token
            if not token or token == "}" or names.get(key) is None or names[key] in out:
                assert not closed or token == "}", f"token {self.at}: unknown or repeated key {token!r} among {sorted(names)}"
                return out
            self.take()
            out[names[key]] = self.value(properties[names[key]])

    def value(self, node):
        node, branches = self.plain(node)
        token = self.peek()
        if token == "_":
            self.take()
            return None
        if branches and all("properties" in self.plain(b)[0] for b in branches):
            return self.tagged([self.plain(b)[0] for b in branches])
        if "properties" in node:
            if token != "{":
                return self.record(node["properties"], False)
            self.take()
            out = self.record(node["properties"], True)
            self.take("}")
            return out
        if isinstance(node.get("additionalProperties"), dict):
            self.take("{")
            out = {}
            while self.peek() != "}":
                key = self.take()[:-1]
                out[key] = self.value(node["additionalProperties"])
            self.take("}")
            return out
        if node.get("type") == "array" and token == "[":
            return self.rows(node["items"]) if ":" in self.tokens[self.at + 1] else self.array(node["items"])
        text = self.take()
        if node.get("type") == "array":
            return [float(x) for x in text.split(",")]
        if text.startswith('"'):
            return json.loads(text)
        if "enum" in node:
            return next((e for e in node["enum"] if text in (WORDS.get(e, kebab(str(e))), e)), text)
        names = node.get("type")
        if {"number", "integer"} & set(names if isinstance(names, list) else [names]):
            return float(text) if "." in text else int(text)
        return text == "true" if names == "boolean" else text

    def tagged(self, branches):
        self.take("{")
        constants = {(k, v["const"]): b for b in branches for k, v in b["properties"].items() if "const" in v}
        node_tag = next((k for k, _ in constants if k == "node"), None)
        if node_tag:
            if self.peek() == "}":
                self.take()
                return None
            word = self.take()
            tag = next(v for k, v in constants if k == "node" and kebab(v) == word)
            out = {"node": tag, **self.record({k: v for k, v in constants["node", tag]["properties"].items() if k != "node"}, True)}
        else:
            depth, i = 1, self.at
            while depth and not (depth == 1 and self.tokens[i] == "kind="):
                depth += (self.tokens[i] in "{[") - (self.tokens[i] in "}]")
                i += 1
            tag = json.loads(self.tokens[i + 1])
            properties, out = constants["kind", tag]["properties"], {}
            while self.peek() != "}":
                key = self.take()[:-1]
                assert key in properties, f"token {self.at}: {tag} has no {key}"
                out[key] = self.value(properties[key]) if key != "kind" else json.loads(self.take())
        self.take("}")
        return out

    def array(self, item):
        self.take("[")
        out = []
        while self.peek() != "]":
            out.append(self.value(item))
        self.take("]")
        return out

    def rows(self, item):
        self.take("[")
        columns = []
        while self.peek() != "]":
            columns.append(self.take().rsplit(":", 1)[0])
        self.take("]")
        self.take("{")
        properties = self.plain(item)[0]["properties"]
        names, out = {kebab(k): k for k in properties}, []
        while self.peek() != "}":
            out.append({names[c]: self.value(properties[names[c]]) for c in columns})
        self.take("}")
        return out

    def document(self):
        out = self.record(SNAPSHOT["properties"], False)
        assert not self.peek(), f"token {self.at}: {self.peek()!r} belongs to no open record, after {self.tokens[max(0, self.at - 6):self.at]}"
        return out


def read_text(text):
    try:
        value = Reader(text).document()
    except (AssertionError, StopIteration, KeyError, ValueError) as error:
        return None, [f"does not read: {error}"]
    return value, judge(value, SNAPSHOT, SNAPSHOT)


def without_null(node):
    if isinstance(node, dict):
        return {k: without_null(v) for k, v in node.items() if v is not None}
    return [without_null(v) for v in node] if isinstance(node, list) else float(node) if isinstance(node, int) and not isinstance(node, bool) else node


def differences(a, b, at="$"):
    if isinstance(a, dict) and isinstance(b, dict):
        return [d for k in sorted(set(a) | set(b)) for d in (differences(a[k], b[k], f"{at}.{k}") if k in a and k in b else [f"{at}.{k}: only on one side"])]
    if isinstance(a, list) and isinstance(b, list) and len(a) == len(b):
        return [d for i, (x, y) in enumerate(zip(a, b)) for d in differences(x, y, f"{at}[{i}]")]
    return [] if a == b else [f"{at}: {a!r} and {b!r}"]


def pack_words(path):
    """🎒️ The printable words of the deflated parts of a pack."""
    raw, at, words = open(path, "rb").read(), 0, []
    while at < len(raw):
        try:
            stream = zlib.decompressobj(-15)
            data = stream.decompress(raw[at:])
            if stream.eof and len(data) > 20:
                words += [w.decode() for w in re.findall(rb"[ -~]{3,}", data)]
                at = len(raw) - len(stream.unused_data)
                continue
        except zlib.error:
            pass
        at += 1
    return words


def report(kind, path, found, seen):
    seen.setdefault(kind, []).append(len(found))
    for line in found:
        print(f"{kind}\t{os.path.relpath(path, A)}\t{line}")


def main():
    seen = {}
    lone = json.loads(json.dumps(SCHEMAS[BASE + "mutations.json"]))
    for path in sorted(glob.glob(glob.escape(A) + "/**/*.json", recursive=True)):
        if "node_modules" in path or "/target/" in path:
            continue
        value = json.loads(read(path))
        if path.endswith(".mutation.json"):
            report("mutation", path, judge(value, lone, lone), seen)
        elif path.endswith(".diff.json"):
            report("diff", path, judge(value, SCHEMAS[BASE + "diff.json"], SCHEMAS[BASE + "diff.json"]), seen)
        elif isinstance(value, dict) and {"catalogue", "geometry", "partNumberRule"} <= set(value):
            report("snapshot", path, judge(value, SNAPSHOT, SNAPSHOT), seen)
        elif isinstance(value, (dict, list)) and "schema" not in os.path.basename(path) and "$schema" not in value:
            rules = []

            def rule(node, at="$"):
                if isinstance(node, dict):
                    if node.get("kind") in ("literal", "table", "script") and at.endswith("partNumberRule"):
                        rules.extend(judge(node, SNAPSHOT["$defs"]["PartNumberRule"], SNAPSHOT, at))
                    for k, v in node.items():
                        rule(v, f"{at}.{k}")
                elif isinstance(node, list):
                    for i, v in enumerate(node):
                        rule(v, f"{at}[{i}]")
            rule(value)
            report("other", path, rules, seen)
    texts = sorted(glob.glob(glob.escape(A) + "/🖼️assets/**/*.dsl.semio", recursive=True))
    for path in texts:
        value, found = read_text(read(path))
        if value and "demo" in path:
            vector = json.loads(read(A + "/🧪️tests/🧫️fixtures/🧬️mutations/🚦️change-script-limits/✅apply/🔣️.before.json"))
            found += ["differs from the vector: " + d for d in differences(without_null(value), without_null(vector))]
        report("text", path, text_keys(read(path)) + found, seen)
    for path in sorted(glob.glob(glob.escape(A) + "/🖼️assets/**/*.pack.semio", recursive=True)):
        words = pack_words(path)
        known = set(NAMES)
        found = [f"key {w} is no schema name" for w in words if re.fullmatch(r"[a-z]+(?:_[a-z]+)+", w) and w not in known]
        if "partno" in words and "functionId" not in words:
            found.append("missing functionId")
        report("pack", path, found, seen)
    for kind, counts in seen.items():
        print(f"{kind}: {len(counts)} documents, {sum(counts)} findings in {sum(c > 0 for c in counts)}")
    if "--calibrate" in sys.argv:
        whole = json.loads(read(glob.glob(glob.escape(A) + "/🧪️tests/🧫️fixtures/🧬️mutations/🚦️change-script-limits/✅apply/🔣️.before.json")[0]))
        damaged = missed = 0

        def paths(node, at=()):
            if isinstance(node, dict):
                for k, v in node.items():
                    yield at + (k,)
                    yield from paths(v, at + (k,))
            elif isinstance(node, list):
                for i, v in enumerate(node):
                    yield from paths(v, at + (i,))
        silent = []
        for where in paths(whole):
            twin = copy.deepcopy(whole)
            node = twin
            for step in where[:-1]:
                node = node[step]
            node[where[-1] + "_x"] = node.pop(where[-1])
            damaged += 1
            if not judge(twin, SNAPSHOT, SNAPSHOT):
                silent.append(".".join(map(str, where)))
        print(f"calibration JSON: {damaged} renamed keys, silent (map keys only expected): {silent}")
        text = read(next(p for p in texts if "demo" in p))
        spans = [m.span() for m in re.finditer(r'(?<![\w.-])[A-Za-z][\w-]*=(?:"[^"]*"|[^\s\[\]{}"=]+)(?=[\s\]}])', text)]
        silent = [text[a:b] for a, b in spans if not read_text(text[:a] + text[b:])[1]]
        print(f"calibration text: {len(spans)} removed entries, silent (optional or map entries only expected): {silent}")


main()
