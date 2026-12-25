"""Lists, per crate, identifiers each mounted file needs from outside itself and the crate-root imports that nothing uses."""
import pathlib, re, sys
W = pathlib.Path(__file__).resolve().parent
ROOT = W.parents[9]
def find_root(p):
    while not (p / "🧰️framework").is_dir(): p = p.parent
    return p
ROOT = find_root(W)
HOST = "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host"
def path(p):
    s = W / "tree" / p
    return s if s.exists() else ROOT / p
def strip(s):
    s = re.sub(r'//[^\n]*', '', s)
    return re.sub(r'"(\\.|[^"\\])*"', '""', s)
def mounted(file, tests):
    out = [file]; s = path(file).read_text()
    for m in re.finditer(r'((?:#\[cfg\([^\n]*\)\]\s*)?)#\[path\s*=\s*"([^"]+)"\]\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+;', s):
        if "cfg(test)" in m.group(1) and not tests: continue
        base = (ROOT / file).parent
        parts = []
        for q in (base / m.group(2)).relative_to(ROOT).parts:
            if q == "..": parts.pop()
            else: parts.append(q)
        out += mounted("/".join(parts), tests)
    return out
def imports(s):
    names = {}
    for stmt in re.findall(r'^(?:pub(?:\([^)]*\))? )?use ([^;]+);', s, re.M | re.S):
        def walk(t, prefix):
            t = t.strip()
            if "{" in t:
                i = t.index("{"); head = prefix + t[:i]; body = t[i+1:t.rindex("}")]
                depth = 0; cur = ""
                for c in body + ",":
                    if c == "," and depth == 0:
                        if cur.strip(): walk(cur, head)
                        cur = ""; continue
                    depth += c == "{"; depth -= c == "}"; cur += c
            else:
                m = re.match(r'(.*?)(?:\s+as\s+(\w+))?$', t, re.S)
                full = prefix + m.group(1); name = m.group(2) or full.split("::")[-1]
                if name == "self": name = full.split("::")[-2]
                names[name] = full
        walk(" ".join(stmt.split()), "")
    return names
KEYWORDS = set("Self Some None Ok Err Box Vec String Option Result Default Clone Copy Debug PartialEq Eq Drop From Into Iterator FnMut FnOnce Fn std str usize u32 u64 u8 f64 bool i32 as_ref format write matches assert assert_eq panic unreachable include_str vec".split())
ITEM = r'\b(?:fn|struct|enum|const|static|type|trait|mod)\s+(\w+)'
def analyse(label, rootfile, tests):
    files = mounted(rootfile, tests)
    texts = {f: strip(path(f).read_text()) for f in files}
    rootnames = imports(texts[rootfile])
    defined = {n for t in texts.values() for n in re.findall(ITEM, t)}
    print(f"== {label} ({len(files)} files)")
    missing = {}
    for f, t in texts.items():
        local = imports(t); body = re.sub(r'^\s*(?:pub(?:\([^)]*\))? )?use [^;]+;', '', t, flags=re.M)
        used = set()
        for m in re.finditer(r'(?<![\w.:\'])([A-Za-z_]\w*)(?=\s*(?:::|\(|<|\{|\b))', body):
            n = m.group(1)
            if n[0].isupper() or re.match(r'\s*(\(|::)', body[m.end():m.end()+3]): used.add(n)
        unknown = sorted(used - KEYWORDS - defined - set(local) - set(rootnames) - set(re.findall(r'\b([a-z_]\w*)\s*=\s*\|', body)) - set(re.findall(r'let\s+(?:mut\s+)?(\w+)', body)))
        if unknown: print("  unresolved?", f.split("🖥️host/")[1], unknown)
    everything = "\n".join(re.sub(r'^\s*(?:pub )?use [^;]+;', '', t, flags=re.M | re.S) if False else t for t in texts.values())
    bodies = "\n".join(re.sub(r'^(?:pub(?:\([^)]*\))? )?use [^;]+;', '', t, flags=re.M) for t in texts.values())
    pubuse = {n for s in re.findall(r'^pub use ([^;]+);', texts[rootfile], re.M | re.S) for n in imports("use " + s + ";")}
    for n, full in rootnames.items():
        if n not in pubuse and not re.search(rf'\b{n}\b', bodies): print("  unused import:", n, "<-", full)
old, new = f"{HOST}/🧱️flow-host-model/🦀️.rs", f"{HOST}/📚️vocabulary/🦀️.rs"
for tests in (False, True):
    analyse("old tests" if tests else "old", old, tests)
    analyse("new tests" if tests else "new", new, tests)
