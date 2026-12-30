"""🔎️ Reads Rust sources without compiling and reports field accesses and struct literal fields that the struct does not declare. Usage: rustB-fields.py <norm> [<norm> ...] (run from the live root; the framework is read from ~/norm-frozen)."""
import collections, glob, os, re, sys

N = "✏️s/🔌️plugins/📕️norm/"
FROZEN = os.path.expanduser("~/norm-frozen/")
SKIP = {"target", "node_modules", "🗑️generated", "__pycache__", ".git", ".cache", ".🧬semio"}
DEEP = "--deep" in sys.argv


def files(root):
    for folder, subs, names in os.walk(root):
        subs[:] = [s for s in subs if s not in SKIP]
        yield from (os.path.join(folder, n) for n in names if n.endswith(".rs"))


def code(path):
    text = open(path, encoding="utf-8", errors="replace").read()
    def blank(m):
        t = m.group(0)
        return t if t.startswith("'") and len(t) > 4 else ('""' if t.startswith(('"', "r", "b")) else " " * 0) + "\n" * t.count("\n")
    return re.sub(r'//[^\n]*|/\*.*?\*/|b?r(#*)".*?"\1|b?"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'', blank, text, flags=re.S)


def closing(text, at):
    pairs = {"(": ")", "{": "}", "[": "]", "<": ">"}
    opener, depth = text[at], 0
    for i in range(at, len(text)):
        if text[i] == opener:
            depth += 1
        elif text[i] == pairs[opener] and not (opener == "<" and text[i - 1] in "-="):
            depth -= 1
            if not depth:
                return i
    return len(text) - 1


def split(text):
    out, depth, start = [], 0, 0
    for i, c in enumerate(text):
        if c in "([{<":
            depth += 1
        elif c in ")]}" or (c == ">" and text[i - 1] not in "-="):
            depth -= 1
        elif c == "," and depth == 0:
            out.append(text[start:i]); start = i + 1
    return out + [text[start:]]


class Tier:
    def __init__(self, paths):
        self.structs, self.returns, self.fields = collections.defaultdict(dict), collections.defaultdict(set), set()
        for path in paths:
            text = code(path)
            for m in re.finditer(r"\bstruct\s+(\w+)\s*(<[^{;(]*>)?\s*(?:where[^{]*)?\{", text):
                body = text[m.end():closing(text, m.end() - 1)]
                for part in split(body):
                    f = re.match(r"\s*(?:#\[.*?\]\s*)*(?:pub(?:\([^)]*\))?\s+)?(\w+)\s*:\s*(.+)", part, re.S)
                    if f:
                        self.structs[m.group(1)][f.group(1)] = f.group(2).strip()
                        self.fields.add(f.group(1))
            for m in re.finditer(r"\b(?:enum)\s+\w+[^{;]*\{", text):
                body = text[m.end():closing(text, m.end() - 1)]
                self.fields.update(re.findall(r"\b([a-z_]\w*)\s*:(?!:)", body))
            for m in re.finditer(r"\bfn\s+(\w+)\s*(?:<[^(]*>)?\s*\(", text):
                end = closing(text, m.end() - 1)
                r = re.match(r"\s*->\s*([^{;]+?)\s*(?:where\b[^{;]*)?[{;]", text[end + 1:end + 400])
                if r:
                    arity = len([a for a in split(text[m.end():end]) if a.strip() and not re.match(r"\s*&?\s*(?:'\w+\s+)?(?:mut\s+)?self\b", a)])
                    self.returns[m.group(1)].add((arity, bare(r.group(1))))


def bare(type_):
    t = re.sub(r"'\w+\s*|\bmut\s+|\bdyn\s+", "", (type_ or "").strip()).lstrip("& ").strip()
    while True:
        m = re.match(r"(?:\w+::)*(Box|Arc|Rc|Cow)<\s*(.*)>$", t, re.S)
        if not m:
            break
        t = split(m.group(2))[-1].strip().lstrip("& ")
    return t


def element(type_):
    t = bare(type_)
    m = re.match(r"(?:\w+::)*(Vec|Option|BTreeSet|HashSet|VecDeque|Result)<\s*(.*)>$", t, re.S)
    if m:
        return split(m.group(2))[0].strip()
    m = re.match(r"(?:\w+::)*(BTreeMap|HashMap)<\s*(.*)>$", t, re.S)
    if m:
        return split(m.group(2))[-1].strip()
    m = re.match(r"\[\s*(.*?)(;[^\]]*)?\]$", t, re.S)
    return m.group(1) if m else None


class Reader:
    def __init__(self, tiers, path):
        self.tiers, self.text, self.local = tiers, code(path), Tier([path])

    def struct(self, type_):
        name = re.match(r"(?:\w+::)*(\w+)", bare(type_) or "")
        name = name and name.group(1)
        found = [tier.structs[name] for tier in self.tiers if name in tier.structs]
        return name, {field: kind for fields in reversed(found) for field, kind in fields.items()} or None

    def returned(self, name, arity):
        for tier in [self.local, *self.tiers]:
            found = {kind for count, kind in tier.returns.get(name, ()) if count == arity}
            if found:
                named = {kind for kind in found if self.struct(kind)[1]}
                return next(iter(named or found)) if len(named or found) == 1 else None
        return None

    def postfix(self, end):
        """Start of the postfix expression that ends before `end`."""
        i, t = end, self.text
        while True:
            while i and t[i - 1].isspace():
                i -= 1
            if i and t[i - 1] in ")]":
                close, depth = t[i - 1], 0
                opener = "(" if close == ")" else "["
                while i:
                    i -= 1
                    depth += (t[i] == close) - (t[i] == opener)
                    if not depth:
                        break
                continue
            if i and t[i - 1] == "?":
                i -= 1
                continue
            m = re.search(r"(?:\b\w+::)*\b\w+(?:::<[^()]*?>)?$", t[max(0, i - 200):i])
            if not m:
                return i
            i -= len(m.group(0))
            j = i
            while j and t[j - 1].isspace():
                j -= 1
            if j and t[j - 1] == "." and not t[:j - 1].endswith("."):
                i = j - 1
                continue
            return i

    def type_of(self, expr, at, depth=0):
        if depth > 12:
            return None
        expr = expr.strip().lstrip("&*! ").strip()
        if expr.startswith("mut "):
            expr = expr[4:]
        m = re.match(r"((?:\w+::)*)(\w+)", expr)
        if not m:
            return None
        head, path, rest, kind = m.group(2), m.group(1), expr[m.end():], None
        call = re.match(r"\s*(?:::<[^()]*?>)?\(", rest)
        literal = re.match(r"\s*\{", rest)
        if call:
            arity = len([a for a in split(rest[call.end():closing(rest, call.end() - 1)]) if a.strip()])
            rest = rest[closing(rest, call.end() - 1) + 1:]
            owner = path.rstrip(":").split("::")[-1] if path else ""
            kind = self.returned(head, arity)
            if kind == "Self":
                kind = owner or None
        elif literal and head[:1].isupper():
            kind, rest = head, rest[closing(rest, literal.end() - 1) + 1:]
        elif head == "self":
            impls = [x for x in re.finditer(r"\bimpl(?:<[^>]*>)?\s+(?:[\w:<>']+\s+for\s+)?(\w+)", self.text[:at])]
            kind = impls[-1].group(1) if impls else None
        else:
            kind = self.binding(head, at, depth)
        while rest.strip() and kind:
            rest = rest.strip()
            index = rest.startswith("[") and closing(rest, 0)
            if index:
                kind, rest = (kind if ".." in rest[:index] else element(kind)), rest[index + 1:]
                continue
            step = re.match(r"\??\s*(?:\.\s*(\w+))?", rest)
            if not step.group(0):
                return None
            rest = rest[step.end():]
            name = step.group(1)
            if name is None:
                kind = element(kind)
                continue
            call = re.match(r"\s*(?:::<[^()]*?>)?\(", rest)
            if not call:
                _, fields = self.struct(kind)
                kind = fields.get(name) if fields else None
                continue
            rest = rest[closing(rest, call.end() - 1) + 1:]
            if name in ("clone", "as_ref", "as_slice", "iter", "iter_mut", "into_iter", "filter", "as_mut", "rev", "skip", "take", "cloned", "copied", "to_vec", "to_owned", "sorted"):
                continue
            if name in ("unwrap", "expect", "unwrap_or_default", "unwrap_or_else", "unwrap_or"):
                kind = element(kind) if re.match(r"(?:\w+::)*(Option|Result)<", bare(kind)) else kind
            elif name in ("first", "last", "next", "find", "get", "get_mut", "last_mut", "first_mut", "nth", "min_by", "max_by", "min_by_key", "max_by_key", "pop"):
                kind = f"Option<{element(kind)}>" if element(kind) else None
            else:
                return None
        return kind

    def binding(self, name, at, depth):
        before = self.text[:at]
        start = max(before.rfind("\nfn "), before.rfind(" fn "))
        start = start if start >= 0 else 0
        scope = before[start:]
        found = []
        for m in re.finditer(r"\blet\s+(?:mut\s+)?(?:Some\()?%s\)?\s*(?::\s*([^=;]+?))?\s*(?:=\s*|;)" % name, scope):
            found.append((m.start(), "let", m))
        for m in re.finditer(r"[(,]\s*(?:mut\s+)?%s\s*:\s*(?!:)([^,)|{=]+(?:<[^()|{]*>)?)" % name, scope):
            found.append((m.start(), "param", m))
        for m in re.finditer(r"\bfor\s+(?:\(\s*\w+\s*,\s*)?%s\)?\s+in\s+" % name, scope):
            found.append((m.start(), "for", m))
        for m in re.finditer(r"\|\s*&?%s\s*(?::\s*([^|,]+))?\|" % name, scope):
            found.append((m.start(), "closure", m))
        if not found:
            return None
        _, how, m = max(found, key=lambda f: f[0])
        at_ = start + m.start()
        if how != "for" and m.group(1):
            return m.group(1)
        if how == "param":
            return None
        if how == "closure":
            call = re.search(r"\.\s*(map|any|all|find|filter|filter_map|flat_map|for_each|position|find_map|is_some_and|take_while|min_by_key|max_by_key)\(\s*$", self.text[:at_])
            if not call:
                return None
            receiver = self.text[self.postfix(call.start()):call.start()]
            return element(self.type_of(receiver, call.start(), depth + 1))
        rest = self.text[start + m.end():]
        level, end = 0, 0
        for end, c in enumerate(rest):
            if how == "for" and c == "{" and not level:
                break
            level += c in "([{"
            level -= c in ")]}"
            if level < 0 or (c == ";" and not level):
                break
        value = rest[:end]
        if how == "for":
            kind = self.type_of(value, at_, depth + 1)
            return element(kind) or kind
        value = re.split(r"\belse\s*\{", value)[0]
        kind = self.type_of(value, at_, depth + 1)
        return element(kind) if "Some(" in m.group(0) else kind

    def check(self, path, known):
        out = []
        line = lambda at: self.text.count("\n", 0, at) + 1
        for m in re.finditer(r"(?<![.\d])\.\s*([a-z_]\w*)\b(?!\s*(?:\(|::|!))", self.text):
            name = m.group(1)
            if name == "await":
                continue
            receiver = self.text[self.postfix(m.start()):m.start()]
            struct, fields = self.struct(self.type_of(receiver, m.start()))
            if fields and name not in fields:
                out.append((line(m.start()), f".{name} is no field of {struct}: {' '.join(receiver.split())[-80:]}"))
            elif name not in known:
                out.append((line(m.start()), f".{name} is a field of no struct: {' '.join(receiver.split())[-80:]}"))
        for m in re.finditer(r"(?<![\w.])((?:\w+::)*)([A-Z]\w*)\s*\{", self.text):
            struct, fields = self.struct(m.group(2))
            head = self.text[max(0, m.start() - 60):m.start()]
            if not fields or re.search(r"(\bstruct|\bimpl|\bfor|\benum|\btrait|->|\bmod|\bunion|>)\s*$", head) or (m.group(1) and m.group(1).rstrip(":").split("::")[-1][:1].isupper()):
                continue
            for part in split(self.text[m.end():closing(self.text, m.end() - 1)]):
                f = re.match(r"\s*(\w+)\s*(?::(?!:)|$)", part.strip())
                if f and f.group(1) not in fields and not f.group(1).isdigit():
                    out.append((line(m.start()), f"{m.group(2)} {{ {f.group(1)} }} is no field of {m.group(2)}"))
        return out


shared = Tier([p for d in glob.glob(N + "*") if not d.endswith("🗿️artifacts") for p in files(d)])
framework = Tier(files(FROZEN + "🧰️framework"))
for norm in [a for a in sys.argv[1:] if not a.startswith("--")]:
    roots = glob.glob(N + f"🗿️artifacts/*{norm}")
    assert len(roots) == 1, (norm, roots)
    paths = list(files(roots[0]))
    own = Tier(paths)
    tiers = [own, shared, framework]
    known = own.fields | shared.fields | framework.fields
    hits = [(p, *hit) for p in paths for hit in Reader(tiers, p).check(p, known)]
    print(f"== {norm}: {len(paths)} files, {len(hits)} finds")
    for p, at, what in hits:
        print(f"  {p.split('🧬️schema/')[-1].split('✳️any/')[-1]}:{at} {what}")
