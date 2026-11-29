"""Independent recomputation of the limits rules for the tests: Rust token facts (hot types, aggregates), Cargo requirement matching and the unit estimate. Usage: rust.py <mode> <cases.json>, one JSON array on stdout. Modes: hot, aggregates, semver, estimate, status."""
import json, re, sys

def lex(text):
    out, i, n, line = [], 0, len(text), 1
    def emit(kind, j):
        nonlocal i, line
        s = text[i:j]; out.append((kind, s, line)); line += s.count("\n"); i = j
    while i < n:
        c = text[i]
        if c == "\n": line += 1; i += 1
        elif c.isspace(): i += 1
        elif text.startswith("//", i):
            j = text.find("\n", i); i = n if j < 0 else j
        elif text.startswith("/*", i):
            depth, i = 1, i + 2
            while i < n and depth:
                if text.startswith("/*", i): depth, i = depth + 1, i + 2
                elif text.startswith("*/", i): depth, i = depth - 1, i + 2
                else:
                    if text[i] == "\n": line += 1
                    i += 1
        elif c in "rb" and re.match(r'b?r#*"', text[i:i + 12]):
            m = re.match(r'b?r(#*)"', text[i:i + 12]); end = '"' + m.group(1)
            j = text.find(end, i + m.end()); emit("str", n if j < 0 else j + len(end))
        elif c == '"' or text.startswith('b"', i):
            j = i + (1 if c == '"' else 2)
            while j < n and text[j] != '"': j += 2 if text[j] == "\\" else 1
            emit("str", min(j + 1, n))
        elif c == "'":
            m = re.match(r"'(\\.[^']*|[^\\'])'", text[i:i + 16])
            if m: emit("chr", i + m.end())
            else:
                m = re.match(r"'[^\W\d]\w*", text[i:])
                emit("life", i + m.end()) if m else emit("p", i + 1)
        elif re.match(r"[^\W\d]", c):
            m = re.match(r"\w+", text[i:]); emit("id", i + m.end())
        elif c.isdigit():
            m = re.match(r"[0-9][0-9A-Za-z_.]*", text[i:]); emit("num", i + m.end())
        else: emit("p", i + 1)
    return out

def close(tok, i):
    depth = 0
    for k in range(i, len(tok)):
        if tok[k][0] == "p" and tok[k][1] in "([{": depth += 1
        elif tok[k][0] == "p" and tok[k][1] in ")]}":
            depth -= 1
            if depth == 0: return k
    return len(tok) - 1

def split_top(tok, a, b):
    parts, cur, depth = [], [], 0
    for t in tok[a:b]:
        if t[0] == "p" and t[1] in "([{": depth += 1
        if t[0] == "p" and t[1] in ")]}": depth -= 1
        if t[0] == "p" and t[1] == "," and depth == 0: parts.append(cur); cur = []
        else: cur.append(t)
    if cur: parts.append(cur)
    return parts

def hot(source, hots, keywords):
    tok, found, i = lex(source), set(), 0
    while i < len(tok):
        t = tok[i]
        if t[0] == "id" and t[1] in keywords and i + 1 < len(tok) and tok[i + 1][0] == "id":
            j, depth = i + 2, 0
            while j < len(tok):
                x = tok[j]
                if x[:2] == ("p", "<"): depth += 1
                elif x[:2] == ("p", ">") and depth > 0 and tok[j - 1][:2] != ("p", "-"): depth -= 1
                elif depth == 0 and x[0] == "p" and (x[1] == ";" or (t[1] != "type" and x[1] in "({")): break
                j += 1
            if t[1] == "type": rng = range(i + 2, min(j, len(tok)))
            elif j < len(tok) and tok[j][1] != ";": rng = range(j, close(tok, j) + 1)
            else: rng = range(0)
            for k in rng:
                if tok[k][0] == "id" and tok[k][1] in hots: found.add(tok[k][1])
            i = j + 1
        else: i += 1
    return sorted(found)

def aggregates(source, derive, attribute):
    tok, out, i = lex(source), [], 0
    while i < len(tok):
        if tok[i][:2] == ("p", "#") and i + 1 < len(tok) and tok[i + 1][:2] == ("p", "["):
            attrs = []
            while i + 1 < len(tok) and tok[i][:2] == ("p", "#") and tok[i + 1][:2] == ("p", "["):
                e = close(tok, i + 1); attrs.append(tok[i + 2:e]); i = e + 1
            j = i
            while j < len(tok) and tok[j][1] in ("pub", "(", "crate", "super", "in", ")", "self"): j += 1
            if j + 1 < len(tok) and tok[j][1] in ("enum", "struct"):
                kind, name = tok[j][1], tok[j + 1][1]; mut, keys = False, []
                for a in attrs:
                    if a and a[0][1] == "derive" and any(t[0] == "id" and t[1] == derive for t in a[1:]): mut = True
                    if a and a[0][1] == attribute and len(a) > 1 and a[1][1] == "(":
                        for part in split_top(a, 2, close(a, 1)):
                            if part and part[0][0] == "id": keys.append(part[0][1])
                if mut:
                    variants = []
                    k = j + 2
                    while k < len(tok) and tok[k][1] not in ("{", ";"): k += 1
                    if kind == "enum" and k < len(tok) and tok[k][1] == "{":
                        for part in split_top(tok, k + 1, close(tok, k)):
                            q = 0
                            while q < len(part) and part[q][1] == "#" and q + 1 < len(part) and part[q + 1][1] == "[": q = close(part, q + 1) + 1
                            if q < len(part): variants.append(part[q][1])
                    out.append({"name": name, "kind": kind, "keys": keys, "variants": variants})
            continue
        i += 1
    return out

def parse_version(text):
    m = re.match(r"^(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?(?:\+.*)?$", text)
    return (int(m.group(1)), int(m.group(2)), int(m.group(3)), m.group(4) or "") if m else None

def key(v):
    return (v[0], v[1], v[2], (1, "") if v[3] == "" else (0, v[3]))

def satisfies(version, requirement):
    v = parse_version(version)
    if v is None: return False
    anchors = []
    for raw in requirement.split(","):
        m = re.match(r"^\s*(\^|~|=|>=|<=|>|<)?\s*([0-9]+|[*xX])(?:\.([0-9]+|[*xX]))?(?:\.([0-9]+|[*xX]))?(?:-([0-9A-Za-z.-]+))?\s*$", raw)
        if not m: return False
        nums = []
        for g in (m.group(2), m.group(3), m.group(4)):
            if g is None or g in "*xX": break
            nums.append(int(g))
        op, pre = m.group(1), m.group(5) or ""
        if not nums: continue
        n = len(nums); lo = (nums[0], nums[1] if n > 1 else 0, nums[2] if n > 2 else 0, pre)
        if n == 3: anchors.append(lo)
        def upper_next():
            return (lo[0] + 1, 0, 0, "") if n == 1 else (lo[0], lo[1] + 1, 0, "") if n == 2 else (lo[0], lo[1], lo[2] + 1, "")
        wildcard = op is None and any(g is not None and g in "*xX" for g in (m.group(2), m.group(3), m.group(4)))
        op = op or "^"
        if wildcard: lo_ok, hi = True, upper_next()
        if wildcard: ok = key(v) >= key(lo) and key(v) < key(hi)
        elif op == "=": ok = key(v) == key(lo) if n == 3 else key(lo) <= key(v) < key(upper_next())
        elif op == ">": ok = key(v) > key(lo) if n == 3 else key(v) >= key(upper_next())
        elif op == ">=": ok = key(v) >= key(lo)
        elif op == "<": ok = key(v) < key(lo)
        elif op == "<=": ok = key(v) <= key(lo) if n == 3 else key(v) < key(upper_next())
        elif op == "~": ok = key(lo) <= key(v) < key((lo[0] + 1, 0, 0, "") if n == 1 else (lo[0], lo[1] + 1, 0, ""))
        else:
            hi = (lo[0] + 1, 0, 0, "") if (lo[0] > 0 or n == 1) else (0, lo[1] + 1, 0, "") if (lo[1] > 0 or n == 2) else (0, 0, lo[2] + 1, "")
            ok = key(lo) <= key(v) < key(hi)
        if not ok: return False
    if v[3] != "" and not any(a[3] != "" and a[:3] == v[:3] for a in anchors): return False
    return True

def status(value, limit, warn):
    return "over" if value > limit else ("near" if value * 10000 >= limit * warn else "ok")

def estimate(weighted, base, per_thousand):
    return base + -(-weighted * per_thousand // 1000)

if __name__ == "__main__":
    mode, cases = sys.argv[1], json.load(open(sys.argv[2], encoding="utf8"))
    if mode == "hot": print(json.dumps([hot(c["source"], set(c["hotValues"]), c["keywords"]) for c in cases]))
    elif mode == "aggregates": print(json.dumps([aggregates(c["source"], c["derive"], c["attribute"]) for c in cases]))
    elif mode == "semver": print(json.dumps([satisfies(c["version"], c["requirement"]) for c in cases]))
    elif mode == "estimate": print(json.dumps([{"megabytes": estimate(c["weighted"], c["base"], c["perThousand"]), "status": status(estimate(c["weighted"], c["base"], c["perThousand"]), c["ceiling"], c["warn"])} for c in cases]))
    else: print(json.dumps([status(c["value"], c["limit"], c["warn"]) for c in cases]))
