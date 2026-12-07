"""Independent recomputation of the consistency rules of the limits check for the tests: the `#[path]` mounts of Rust sources with the files a compiler takes for them, and the Cargo workspace rules (duplicate members, inherited dependencies, path dependency closure against the lock). Usage: 🐍️.py <modules|workspaces> <cases.json>; reads cases, prints one JSON list of results."""
import ast, importlib.util, json, os, posixpath, re, sys

here = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("rust_oracle", os.path.join(here, "..", "🐍️rust.py"))
rust = importlib.util.module_from_spec(spec); spec.loader.exec_module(rust)

def literal(text):
    m = re.match(r'^b?r(#*)"(.*)"\1$', text, re.S)
    if m: return m.group(2)
    try: return ast.literal_eval(text)
    except Exception: return None

def mounts(source):
    tok, found, stack, i = rust.lex(source), [], [], 0
    def txt(k): return tok[k][1] if 0 <= k < len(tok) else ""
    while i < len(tok):
        while stack and stack[-1][0] < i: stack.pop()
        path, line = None, 0
        if txt(i) == "#" and txt(i + 1) == "[":
            while txt(i) == "#" and txt(i + 1) == "[":
                e = rust.close(tok, i + 1)
                if txt(i + 2) == "path" and txt(i + 3) == "=" and e == i + 5 and tok[i + 4][0] == "str":
                    path, line = literal(tok[i + 4][1]), tok[i + 4][2]
                i = e + 1
            j = i
            if txt(j) == "pub": j = rust.close(tok, j + 1) + 1 if txt(j + 1) == "(" else j + 1
            if txt(j) != "mod": continue
            i = j
        elif txt(i) != "mod" or txt(i - 1) == "::":
            i += 1; continue
        if i + 1 >= len(tok) or tok[i + 1][0] != "id": i += 1; continue
        name, boundary = tok[i + 1][1], txt(i + 2)
        if boundary == ";":
            if path is not None: found.append((name, path, line, [s for _, s in stack]))
            i += 3
        elif boundary == "{":
            stack.append((rust.close(tok, i + 2), path if path is not None else name)); i += 3
        else: i += 1
    return found

def candidates(file, path, inline):
    if re.match(r"^[\\/]", path) or re.search(r"[\\:\0]", path): return None
    d, stem = posixpath.dirname(file), posixpath.basename(file)[:-3]
    bases = [posixpath.join(d, *inline)] if not inline else [posixpath.join(d, *inline), posixpath.join(d, stem, *inline)]
    out = []
    for b in bases:
        c = posixpath.normpath(posixpath.join(b, path))
        if c not in out: out.append(c)
    return None if any(c == "." or c == ".." or c.startswith("../") for c in out) else out

def owner(files, directory):
    d = directory or "."
    while True:
        for sub in ([], ["📦️packages", "🦀️rust"]):
            m = posixpath.normpath(posixpath.join(d, *sub, "Cargo.toml"))
            if m in files and re.search(r"^\[package\]", files[m], re.M): return d
        if d in (".", ""): return None
        d = posixpath.dirname(d) or "."

def modules(case):
    files = case["files"]
    scan = {f for f in case["written"] if f.endswith(".rs")}
    owners = set()
    for f in list(scan) + [r for r in case.get("removed", []) if r.endswith(".rs")]:
        o = owner(files, posixpath.dirname(f))
        if o not in (None, "."): owners.add(o)
    for o in owners:
        scan |= {f for f in files if f.endswith(".rs") and f.startswith(o + "/")}
    out = []
    for f in sorted(scan):
        if f not in files: continue
        for name, path, line, inline in mounts(files[f]):
            c = candidates(f, path, inline)
            if c is not None and not any(x in files for x in c): out.append([f, line, path])
    return sorted(out)

def parse_toml(text):
    root, table, pending = {}, None, ""
    table = root
    def cut(s):
        out, q = "", None
        for ch in s:
            if q: 
                out += ch
                if ch == q: q = None
            elif ch in "\"'": q = ch; out += ch
            elif ch == "#": break
            else: out += ch
        return out.strip()
    def split_dots(s):
        parts, cur, q = [], "", None
        for ch in s:
            if q:
                if ch == q: q = None
                else: cur += ch
            elif ch in "\"'": q = ch
            elif ch == ".": parts.append(cur.strip()); cur = ""
            else: cur += ch
        parts.append(cur.strip()); return parts
    def value(s):
        s = s.strip()
        if s[0] in "\"'": return s[1:-1]
        if s == "true": return True
        if s == "false": return False
        if s[0] == "[": return [value(x) for x in split_top(s[1:-1])]
        if s[0] == "{": 
            d = {}
            for x in split_top(s[1:-1]):
                k, v = x.split("=", 1); d[k.strip()] = value(v)
            return d
        return s
    def split_top(s):
        parts, cur, depth, q = [], "", 0, None
        for ch in s:
            if q:
                cur += ch
                if ch == q: q = None
            elif ch in "\"'": q = ch; cur += ch
            elif ch in "[{": depth += 1; cur += ch
            elif ch in "]}": depth -= 1; cur += ch
            elif ch == "," and depth == 0: parts.append(cur); cur = ""
            else: cur += ch
        if cur.strip(): parts.append(cur)
        return [p for p in parts if p.strip()]
    for raw in text.split("\n"):
        line = cut(raw)
        if pending:
            pending += " " + line
            if pending.count("[") == pending.count("]"):
                k, v = pending.split("=", 1); table[k.strip()] = value(v); pending = ""
            continue
        if not line: continue
        if line.startswith("[["):
            keys = split_dots(line[2:-2]); t = root
            for k in keys[:-1]: t = t.setdefault(k, {})
            t = t.setdefault(keys[-1], []); t.append({}); table = t[-1]
        elif line.startswith("["):
            t = root
            for k in split_dots(line[1:-1]): t = t.setdefault(k, {})
            table = t
        else:
            k, v = line.split("=", 1)
            if v.strip().count("[") != v.strip().count("]"): pending = line; continue
            table[k.strip()] = value(v)
    return root

SECTIONS = ("dependencies", "dev-dependencies", "build-dependencies")

def workspaces(case):
    files = case["files"]
    tomls = {}
    def read(p):
        if p not in tomls: tomls[p] = parse_toml(files[p]) if p in files else None
        return tomls[p]
    def join(*a): return posixpath.normpath(posixpath.join(*a))
    def root_of(manifest, doc):
        d = posixpath.dirname(manifest) or "."
        if "workspace" in doc: return d
        up = posixpath.dirname(d) if d != "." else "."
        while True:
            m = join(up, "Cargo.toml"); h = read(m)
            if h and "workspace" in h and d in [join(up, x) for x in h["workspace"].get("members", [])]: return up
            if up == ".": return d
            up = posixpath.dirname(up) or "."
    out, seen, dup = set(), set(), set()
    def duplicates(file, holder):
        if file in dup: return
        dup.add(file); keys = set()
        for entry in holder.get("workspace", {}).get("members", []):
            k = join(posixpath.dirname(file) or ".", entry)
            if k in keys: out.add(("member-duplicate", entry))
            keys.add(k)
    def check(file, doc, lockdir, holder_doc, home):
        pack = doc.get("package")
        if pack is None or (lockdir, file) in seen: return
        seen.add((lockdir, file))
        lockfile = join(lockdir, "Cargo.lock")
        if lockfile not in files: return
        packages = [p for p in read(lockfile).get("package", []) if "source" not in p]
        name = pack["name"]
        shared = holder_doc.get("workspace", {}).get("dependencies", {}) if holder_doc else {}
        version = pack.get("version")
        if isinstance(version, dict): version = (holder_doc or {}).get("workspace", {}).get("package", {}).get("version")
        entry = next((p for p in packages if p["name"] == name and p["version"] == version), None) or next((p for p in packages if p["name"] == name), None)
        if entry is None: out.add(("member", name)); return
        if version is not None and entry["version"] != version: out.add(("version", name)); return
        listed = {d.split(" ")[0] for d in entry.get("dependencies", [])}
        wanted, paths = set(), []
        tables = [doc] + list(doc.get("target", {}).values())
        for t in tables:
            for sec in SECTIONS:
                for key, raw in t.get(sec, {}).items():
                    own = raw if isinstance(raw, dict) else {"version": raw}
                    merged = own
                    if own.get("workspace") is True:
                        base = shared.get(key)
                        if base is None:
                            out.add(("workspace-dependency", f"{name} -> {key}")); wanted.add(own.get("package", key)); continue
                        merged = {**(base if isinstance(base, dict) else {"version": base}), **own}
                    real = merged.get("package", key); wanted.add(real)
                    if "path" in merged: paths.append((real, merged["path"], posixpath.dirname(file) or "." if "path" in own else home))
        for dep in wanted:
            if dep not in listed: out.add(("dependency", f"{name} -> {dep}"))
        for dep in listed:
            if dep not in wanted: out.add(("stale", f"{name} -> {dep}"))
        for dep, path, base in paths:
            target = join(base, path)
            if target.startswith(".."): continue
            nested_file = join(target, "Cargo.toml"); nested = read(nested_file)
            if nested is None: out.add(("path", f"{name} -> {dep}")); continue
            nhome = root_of(nested_file, nested)
            nholder = nested if "workspace" in nested else read(join(nhome, "Cargo.toml"))
            check(nested_file, nested, lockdir, nholder, nhome)
    for m in case["manifests"]:
        doc = read(m)
        if doc is None: continue
        lockdir = root_of(m, doc)
        holder = doc if "workspace" in doc else read(join(lockdir, "Cargo.toml"))
        if holder: duplicates(m if "workspace" in doc else join(lockdir, "Cargo.toml"), holder)
        check(m, doc, lockdir, holder, lockdir)
        if "workspace" in doc:
            for entry in doc["workspace"].get("members", []):
                mm = join(lockdir, entry, "Cargo.toml"); d = read(mm)
                if d: check(mm, d, lockdir, doc, lockdir)
    return sorted([list(x) for x in out])

if __name__ == "__main__":
    mode, cases = sys.argv[1], json.load(open(sys.argv[2], encoding="utf8"))
    print(json.dumps([modules(c) if mode == "modules" else workspaces(c) for c in cases]))
