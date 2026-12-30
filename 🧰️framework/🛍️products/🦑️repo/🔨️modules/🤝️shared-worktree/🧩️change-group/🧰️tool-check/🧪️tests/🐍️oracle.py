"""🔮️ Independent oracle of the tool check vectors (standard library): the same walk with its own parser of the source forms the vectors use, its own export tables and its own evaluation of what a load reads."""
import json
import posixpath
import re
import sys

URL = re.compile(r'new URL\(("[^"]+"|[\w.]+), import\.meta\.url\)')
DYNAMIC = re.compile(r'import\("([^"]+)"\)')
TOKEN = re.compile(r"""\s+|("[^"\n]*"|'[^'\n]*'|`[^`]*`|\d+|[^\W\d][\w$]*|\$[\w$]*|\.\.\.|\?\.|\?\?|&&|\|\||=>|===|!==|==|!=|.)""", re.S)
MISSING, UNKNOWN = object(), object()
PROTOTYPE = {"toString", "valueOf", "constructor", "__proto__", "hasOwnProperty"}


class Source:
    """📜️ The statements of one source: imports, re-exports, whole re-exports, own export names and what the load evaluates."""

    def __init__(self, text, first=1):
        self.tokens = [(m[1], text.count("\n", 0, m.start(1)) + first) for m in TOKEN.finditer(text) if m[1]]
        self.at = 0
        self.imports, self.stars, self.sides, self.own, self.steps, self.used = [], [], [], set(), [], set()
        while self.at < len(self.tokens):
            self.statement()

    def peek(self, ahead=0):
        return self.tokens[self.at + ahead][0] if self.at + ahead < len(self.tokens) else ""

    def line(self):
        return self.tokens[min(self.at, len(self.tokens) - 1)][1]

    def take(self, expected=None):
        token = self.peek()
        if expected is not None and token != expected:
            raise ValueError(f"line {self.line()}: expected {expected}, found {token}")
        self.at += 1
        return token

    def accept(self, token):
        if self.peek() != token:
            return False
        self.at += 1
        return True

    def balanced(self):
        depth = 0
        while True:
            token = self.take()
            depth += token in ("(", "[", "{")
            depth -= token in (")", "]", "}")
            if depth == 0:
                return

    def skip_to(self, *stops):
        while self.peek() and self.peek() not in stops:
            if self.peek() in ("(", "[", "{"):
                self.balanced()
            else:
                self.take()

    def specifier(self):
        value = self.take()[1:-1]
        if self.accept("with"):
            self.balanced()
        self.accept(";")
        return value

    def names(self):
        rows = []
        self.take("{")
        while not self.accept("}"):
            typed = self.peek() == "type" and self.peek(1) not in (",", "}", "as")
            if typed:
                self.take()
            line = self.line()
            name = self.take()
            local = self.take() if self.accept("as") else name
            rows.append((name, local, line, typed))
            self.accept(",")
        return rows

    def import_statement(self):
        self.take("import")
        typed = self.peek() == "type" and self.peek(1) != "from"
        if typed:
            self.take()
        rows = []
        if self.peek()[:1] == '"':
            line = self.line()
            self.sides.append((self.specifier(), line))
            return
        if self.peek() not in ("{", "*"):
            line = self.line()
            rows.append(("default", "default", self.take(), line))
            self.accept(",")
        if self.accept("*"):
            self.take("as")
            line = self.line()
            rows.append(("namespace", "*", self.take(), line))
        elif self.peek() == "{":
            rows += [("named", name, local, line) for name, local, line, only in self.names() if not only]
        self.take("from")
        specifier = self.specifier()
        if not typed:
            self.imports += [(form, name, local, line, specifier) for form, name, local, line in rows]

    def statement(self):
        word = self.peek()
        if word == "import" and self.peek(1) not in ("(", "."):
            return self.import_statement()
        exported = self.accept("export")
        word = self.peek()
        if exported and (word in ("{", "*") or word == "type" and self.peek(1) == "{"):
            typed = self.accept("type")
            if self.accept("*"):
                self.take("from")
                self.stars.append(self.specifier())
                return
            rows = self.names()
            if self.accept("from"):
                specifier = self.specifier()
                if not typed:
                    self.imports += [("reexport", name, "", line, specifier) for name, _, line, only in rows if not only]
            self.own |= {local for _, local, _, _ in rows}
            return
        if exported and word == "default":
            self.own.add(self.take())
            return
        if self.accept("async"):
            word = self.peek()
        if word in ("interface", "function", "class", "type"):
            self.take()
            name = self.take()
            if exported:
                self.own.add(name)
            if word == "class" and self.accept("extends"):
                line = self.line()
                self.steps.append(("eval", ("call", self.postfix(), [], False, False, line)))
            if word == "type":
                self.skip_to(";")
                self.accept(";")
                return
            self.skip_to("{")
            self.balanced()
            return
        if word in ("const", "let"):
            self.take()
            while True:
                pattern = self.pattern()
                if self.accept(":"):
                    self.skip_to("=")
                value = self.expression() if self.accept("=") else None
                if exported:
                    self.own |= set(self.bound(pattern))
                self.steps.append(("bind", pattern, value, word == "const"))
                if not self.accept(","):
                    break
        elif word in ("if", "for"):
            self.take()
            self.take("(")
            if word == "for":
                self.skip_to("of")
                self.take("of")
            self.steps.append(("eval", self.expression()))
            self.take(")")
            self.skip_statement()
            return
        elif word == "try":
            self.take()
            self.balanced()
            while self.peek() in ("catch", "finally"):
                self.skip_to("{")
                self.balanced()
            return
        elif word == "{":
            self.balanced()
            return
        elif word == "return":
            self.take()
            return
        elif word != ";":
            self.steps.append(("eval", self.expression()))
        self.accept(";")

    def skip_statement(self):
        if self.peek() == "{":
            self.balanced()
        else:
            self.skip_to(";")
            self.accept(";")

    def pattern(self):
        line = self.line()
        if self.peek() not in ("{", "["):
            return self.take()
        opening = self.take()
        closing, rows, index = "}" if opening == "{" else "]", [], 0
        while not self.accept(closing):
            key = str(index) if opening == "[" else self.peek()
            if opening == "[":
                inner = self.pattern()
            else:
                self.take()
                inner = self.pattern() if self.accept(":") else key
            default = self.accept("=")
            if default:
                self.expression()
            rows.append((key, inner, default))
            index += 1
            self.accept(",")
        return (rows, line)

    def bound(self, pattern):
        if isinstance(pattern, str):
            return [pattern]
        return [name for _, inner, _ in pattern[0] for name in self.bound(inner)]

    def expression(self):
        left = self.conditional()
        if self.accept("="):
            return ("assign", left, self.expression())
        return left

    def conditional(self):
        test = self.logical()
        if not self.accept("?"):
            return test
        first = self.expression()
        self.take(":")
        return ("cond", test, first, self.expression())

    def logical(self):
        left = self.binary()
        while self.peek() in ("&&", "||", "??"):
            self.take()
            left = ("logic", left, self.binary())
        return left

    def binary(self):
        left = self.unary()
        while self.peek() in ("+", "-", "*", "/", "<", ">", "===", "!==", "==", "!=", "in", "|"):
            self.take()
            left = ("list", [left, self.unary()])
        return left

    def unary(self):
        if self.accept("typeof"):
            self.unary()
            return ("literal",)
        if self.peek() in ("!", "-", "+", "await", "void", "..."):
            self.take()
            return ("list", [self.unary()])
        return self.postfix()

    def arguments(self, closing):
        rows = []
        while not self.accept(closing):
            rows.append(self.expression())
            self.accept(",")
        return rows

    def arrow_ahead(self):
        mark = self.at
        self.balanced()
        found = self.peek() == "=>"
        self.at = mark
        return found

    def primary(self):
        token = self.peek()
        if token == "(" and self.arrow_ahead() or self.peek(1) == "=>":
            self.skip_to("=>")
            self.take("=>")
            if self.peek() == "{":
                self.balanced()
            else:
                self.expression()
            return ("literal",)
        self.take()
        if token == "(":
            inner = self.expression()
            self.take(")")
            return ("group", inner)
        if token == "[":
            return ("list", self.arguments("]"))
        if token == "{":
            values = []
            while not self.accept("}"):
                if not self.accept("..."):
                    self.take()
                    if not self.accept(":"):
                        self.accept(",")
                        continue
                values.append(self.expression())
                self.accept(",")
            return ("list", values)
        if token[:1] == "`":
            return ("list", [Source(part + ";", self.tokens[self.at - 1][1]).steps[0][1] for part in re.findall(r"\$\{([^}]*)\}", token)])
        if token[:1] in ('"', "'") or token.isdigit():
            return ("literal",)
        if token == "new":
            line = self.line()
            callee = self.postfix()
            return ("list", [callee]) if callee[0] != "call" else ("call", callee[1], callee[2], False, False, line)
        self.used.add(token)
        return ("name", token)

    def postfix(self):
        node, chained = self.primary(), False
        while True:
            line = self.line()
            optional = self.accept("?.")
            chained = chained or optional
            if self.accept("("):
                node = ("call", node, self.arguments(")"), optional, chained, line)
            elif self.accept("["):
                key = self.expression()
                self.take("]")
                text = self.tokens[self.at - 2][0]
                node = ("member", node, text.strip("\"'") if text[:1] in ('"', "'") or text.isdigit() else None, optional, chained, line, key)
            elif self.accept(".") or optional:
                line = self.line()
                node = ("member", node, self.take(), optional, chained, line, None)
            elif self.accept("!"):
                continue
            else:
                return node


class Throws(Exception):
    """💥️ A read that throws while the module loads."""


def member(value, key):
    if value is UNKNOWN or key is None:
        return UNKNOWN
    if isinstance(value, tuple):
        return UNKNOWN if value[1] is None or key in value[1] or key in PROTOTYPE else MISSING
    if isinstance(value, dict) and key in value:
        return value[key]
    if isinstance(value, list) and key.isdigit() and int(key) < len(value):
        return value[int(key)]
    if key in PROTOTYPE or key == "length" and isinstance(value, (list, str)):
        return UNKNOWN
    return MISSING


def nothing(value):
    return value is MISSING or value is None


def evaluate(source, modules):
    """🧮️ The rows (line, target) of the reads that throw; `modules` maps a specifier to (path, kind, value or names)."""
    bound, origin, rows = {}, {}, []
    for form, name, local, _, specifier in source.imports:
        module = modules.get(specifier)
        if module is None or not local:
            continue
        path, kind, content = module
        if kind == "code":
            value = ("namespace", content) if form == "namespace" else UNKNOWN
        else:
            space = {**(content if isinstance(content, dict) else {}), "default": content}
            value = content if form == "default" else space if form == "namespace" else space.get(name, UNKNOWN)
        bound[local], origin[local] = (value, path), path

    def root(node):
        return root(node[1]) if node[0] in ("member", "call", "group") else node[1] if node[0] == "name" else None

    for step in source.steps:
        if step[0] == "bind" and step[2] is not None and root(step[2]) in origin:
            for name in source.bound(step[1]):
                origin[name] = origin[root(step[2])]
        if step[0] == "eval" and step[1][0] == "call" and step[1][1][0] == "member" and step[1][1][2] == "assign" and step[1][2]:
            written = origin.get(root(step[1][2][0]))
            for name, path in origin.items():
                if path == written:
                    bound.pop(name, None)
                    origin[name] = None

    def run(node, line_target):
        kind = node[0]
        if kind == "name":
            if node[1] in bound:
                line_target[0] = bound[node[1]][1]
                return bound[node[1]][0], False
            return UNKNOWN, False
        if kind == "group":
            return run(node[1], line_target)[0], False
        if kind in ("member", "call"):
            target = [None]
            value, short = run(node[1], target)
            line_target[0] = target[0]
            optional, chained, line = node[3], node[4], node[5]
            if short and chained:
                return value, True
            if value is not UNKNOWN and nothing(value):
                if optional:
                    return MISSING, True
                if target[0] is not None:
                    rows.append((line, target[0]))
                raise Throws()
            if kind == "call":
                for argument in node[2]:
                    run(argument, [None])
                return UNKNOWN, False
            if node[6] is not None:
                run(node[6], [None])
            return member(value, node[2]), False
        if kind == "logic":
            run(node[1], [None])
        elif kind == "cond":
            run(node[1], [None])
        elif kind == "assign":
            run(node[2], [None])
        elif kind == "list":
            for item in node[1]:
                run(item, [None])
        return UNKNOWN, False

    def bind(pattern, value, path, line):
        if isinstance(pattern, str):
            bound[pattern] = (value, path)
            return
        rows_of, at = pattern
        if value is not UNKNOWN and nothing(value):
            rows.append((at, path))
            value = UNKNOWN
        for key, inner, default in rows_of:
            found = UNKNOWN if value is UNKNOWN else member(value, key)
            bind(inner, UNKNOWN if default and found is MISSING else found, path, line)

    for step in source.steps:
        target = [None]
        try:
            value = run(step[1] if step[0] == "eval" else step[2] or ("literal",), target)[0]
        except Throws:
            value = UNKNOWN
        if step[0] != "bind":
            continue
        if step[3] and target[0] is not None and step[2][0] != "call":
            bind(step[1], value, target[0], 0)
        else:
            for name in source.bound(step[1]):
                bound.pop(name, None)
    return rows


def line(text, at):
    return text.count("\n", 0, at) + 1


def resolve(importer, specifier):
    return posixpath.normpath(posixpath.join(posixpath.dirname(importer), specifier))


def references(path, text):
    source = Source(text)
    rows = [(row[4], row[3]) for row in source.imports] + source.sides
    rows += [(specifier, next(i + 1 for i, t in enumerate(text.split("\n")) if specifier in t)) for specifier in source.stars]
    rows += [(m[1], line(text, m.start(1))) for m in DYNAMIC.finditer(text)]
    seen = set()
    for specifier, at in rows:
        if specifier.startswith(".") and specifier not in seen:
            seen.add(specifier)
            yield specifier, at, False
    for match in URL.finditer(text):
        if match[1].startswith('"'):
            yield match[1][1:-1], line(text, match.start()), True


def offered(path, files, seen):
    if path not in files:
        return None
    seen.add(path)
    source = Source(files[path])
    names = set(source.own)
    for specifier in source.stars:
        target = resolve(path, specifier) if specifier.startswith(".") else None
        if target not in files:
            return None
        if target in seen:
            continue
        more = offered(target, files, seen)
        if more is None:
            return None
        names |= more - {"default"}
    return names


def module(path, files):
    if path.endswith(".json"):
        return (path, "json", json.loads(files[path]))
    return (path, "code", offered(path, files, set()))


EXPORT = re.compile(r"(?m)^export\s+(?:async\s+)?(?:function|const)\s+(\w+)")


def check(case, files):
    last, given = case["last"], set(case["members"])
    members = given - {p for p in case.get("same", []) if p in files}
    importers = lambda target: [p for p, imports in last.items() if target in imports.values()]
    queue = [p for m in sorted(members) for p in (importers(m) if m not in files else [m] if m in last else [])]
    parents, queued = {}, set(queue)
    seen, via, findings, walked = set(), {}, [], []
    finding = lambda kind, path, at, target=None: findings.append({"kind": kind, "path": path, "line": at, "target": target, "importerGiven": path in given, "targetGiven": target in given})
    while queue:
        path = queue.pop(0)
        if path in seen or path not in files:
            seen.add(path)
            continue
        seen.add(path)
        walked.append(path)
        text = files[path]
        if text.count("{") != text.count("}"):
            finding("parse", path, text.rstrip().count("\n") + 1)
            continue
        if path.endswith(".json"):
            continue
        computed = [m for m in URL.finditer(text) if not m[1].startswith('"')]
        if computed:
            finding("undeclared-site", path, line(text, computed[0].start()))
        for specifier, at, lenient in references(path, text):
            target = resolve(path, specifier)
            if target not in files:
                if not lenient:
                    finding("missing-target", path, at, target)
            elif target in members or target not in last:
                via.setdefault(target, (path, at))
                if target not in queued:
                    queued.add(target)
                    queue.append(target)
                    if target not in given:
                        parents[target] = path
    for path in walked:
        declared = EXPORT.findall(files[path])
        if len(declared) != len(set(declared)) and path in via:
            finding("unloadable-kind", via[path][0], via[path][1], path)
    checked = {p for p in walked if not p.endswith(".json") and files[p].count("{") == files[p].count("}")}
    followed = list(members)
    climbed = set(followed)
    while followed:
        changed = followed.pop(0)
        for importer in importers(changed):
            if importer not in files:
                continue
            checked.add(importer)
            stars = Source(files[importer]).stars
            if importer not in climbed and any(s.startswith(".") and resolve(importer, s) == changed for s in stars):
                climbed.add(importer)
                followed.append(importer)
    for path in sorted(checked):
        source = Source(files[path])
        modules = {}
        for specifier in [row[4] for row in source.imports]:
            target = resolve(path, specifier)
            if specifier.startswith(".") and target in files:
                modules[specifier] = module(target, files)
        for form, name, local, at, specifier in source.imports:
            if specifier not in modules or form == "namespace" or form != "reexport" and local not in source.used:
                continue
            target, kind, content = modules[specifier]
            names = content if kind == "code" else set(content) | {"default"} if isinstance(content, dict) else None
            if names is not None and name not in names:
                finding("missing-export", path, at, target)
        thrown = evaluate(source, modules)
        for at, target in thrown:
            finding("missing-member", path, at, target)
        for form, _, local, _, specifier in source.imports:
            if form != "default" or specifier not in modules or modules[specifier][1] != "json":
                continue
            target, _, content = modules[specifier]
            definitions = content.get("definitions", {})
            for match in re.finditer(r"(?<![\w$.])" + re.escape(local) + r"\.definitions\.([\w$]+)(\.const)?", files[path]):
                found = definitions.get(match[1])
                at = line(files[path], match.start())
                if (found is None or match[2] and "const" not in found) and (at, target) not in thrown:
                    finding("missing-definition", path, at, target)
    bad = {p for p in walked if len(EXPORT.findall(files[p])) != len(set(EXPORT.findall(files[p])))}
    outside = lambda p: p not in given and (p not in last or p in bad)

    def placed(row):
        chain = [row["path"]]
        while chain[0] in parents:
            chain.insert(0, parents[chain[0]])
        if len(chain) == 1 and row["path"] not in given and row["target"] in given and row["path"] not in seen:
            chain.insert(0, row["target"])
        branch = next((p for p in chain if outside(p)), None)
        if branch is None and row["kind"] != "missing-target" and row["target"] is not None and outside(row["target"]):
            branch = row["target"]
        full = chain + [row["target"]] if row["kind"] == "unloadable-kind" and row["target"] else chain
        return {**row, "distance": len(chain) - 1, "chain": full, "branch": branch}

    return sorted(map(placed, findings), key=lambda row: (row["distance"], *key(row)))


def fold(findings):
    rows, branches = [], {}
    for row in findings:
        if row["branch"] in branches:
            branches[row["branch"]]["behind"] += 1
            continue
        shown = {"path": row["path"], "line": row["line"], "kind": row["kind"], "behind": 0, "chain": row["chain"]}
        rows.append(shown)
        if row["branch"] is not None:
            branches[row["branch"]] = shown
    return rows


def bare(findings):
    return sorted(({k: v for k, v in row.items() if k not in ("distance", "chain", "branch")} for row in findings), key=key)


def key(row):
    return (row["path"], row["line"], row["kind"], row["target"] or "")


def judged(case):
    found = check(case, case["files"])
    if "live" in case:
        known = {(row["kind"], row["path"], row["target"]) for row in check(case, case["live"])}
        found = [{**row, "alreadyOnLive": (row["kind"], row["path"], row["target"]) in known} for row in found]
    return found


def verdict(findings, release):
    if not findings:
        return {"kind": "passed", "reason": "passed"}
    return {"kind": "passed", "reason": "byHand"} if release and release.strip() else {"kind": "red", "reason": "red"}


vectors = json.load(open(sys.argv[1], encoding="utf-8"))
failures = [[c["id"], judged(c)] for c in vectors["cases"] if bare(judged(c)) != sorted(c["findings"], key=key)]
failures += [["shown " + c["id"], fold(judged(c))] for c in vectors["cases"] if "shown" in c and fold(judged(c)) != c["shown"]]
failures += [["verdict", v] for v in vectors["verdicts"] if verdict(v["findings"], v["release"]) != v["verdict"]]
json.dump({"cases": len(vectors["cases"]) + len(vectors["verdicts"]), "failures": failures}, sys.stdout, ensure_ascii=False)
