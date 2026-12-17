"""🔎 Scan relative TypeScript imports for named bindings that their target module does not export."""
import os
import re
import subprocess

REPO = "/home/deck/semio"
T = "/home/deck/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END"
ROOTS = ["🧰️framework", "✏️s", "🌎️hub"]
SKIP_DIRS = {"node_modules", ".cache", ".git", ".nx", ".venv"}
EXTS = (".ts", ".tsx", ".mts")
OUT = os.path.join(T, "aimp17-missing-exports.md")

DECL_RE = re.compile(
    r"^\s*export\s+(?:declare\s+)?(?:abstract\s+)?(?:async\s+)?"
    r"(?:function\s*\*?|const\s+enum|enum|const|let|var|class|type|interface|namespace|module)\s+"
    r"([A-Za-z_$][\w$]*)",
    re.M,
)
DESTRUCT_RE = re.compile(r"^\s*export\s+(?:const|let|var)\s*\{([^}]*)\}", re.M)
LIST_RE = re.compile(r"\bexport\s+(?:type\s+)?\{([^}]*)\}(?:\s*from\s*[\"']([^\"']+)[\"'])?")
STAR_RE = re.compile(r"\bexport\s+\*\s*(?:as\s+([\w$]+)\s*)?from\s*[\"']([^\"']+)[\"']")
IMPORT_RE = re.compile(r"\bimport\s+([^;\"'()]*?)\s*from\s*[\"']([^\"']+)[\"']")
BRACE_RE = re.compile(r"\{([^}]*)\}")

_parse_cache = {}


def rel(p):
    return os.path.relpath(p, REPO).replace(os.sep, "/")


def esc(s):
    return s.replace("|", "\\|")


def strip_comments(src):
    src = re.sub(r"/\*.*?\*/", lambda m: "\n" * m.group(0).count("\n"), src, flags=re.S)
    return re.sub(r"(^|[^:\"'\\\w])//[^\n]*", r"\1", src, flags=re.M)


def items(body):
    out = []
    for raw in body.split(","):
        s = raw.strip()
        if s.startswith("type "):
            s = s[5:].strip()
        if not s:
            continue
        parts = re.split(r"\s+as\s+", s)
        out.append((parts[0].strip(), parts[-1].strip()))
    return out


def resolve(importer, spec):
    base = os.path.normpath(os.path.join(os.path.dirname(importer), spec))
    stem, ext = os.path.splitext(base)
    cands = [base]
    if ext in (".js", ".mjs", ".jsx"):
        cands += [stem + e for e in EXTS]
    cands += [base + e for e in EXTS] + [os.path.join(base, "index" + e) for e in EXTS]
    for c in cands:
        if c.endswith(EXTS) and os.path.isfile(c):
            return c
    return None


def read(path):
    with open(path, encoding="utf-8", errors="replace") as fh:
        return strip_comments(fh.read())


def parse(path):
    if path not in _parse_cache:
        src = read(path)
        names, stars = set(), []
        for m in DECL_RE.finditer(src):
            names.add(m.group(1))
        for m in DESTRUCT_RE.finditer(src):
            for part in m.group(1).split(","):
                nm = part.split(":")[-1].split("=")[0].strip().lstrip(".")
                if re.fullmatch(r"[A-Za-z_$][\w$]*", nm):
                    names.add(nm)
        for m in LIST_RE.finditer(src):
            for _, exp in items(m.group(1)):
                names.add(exp)
        for m in STAR_RE.finditer(src):
            if m.group(1):
                names.add(m.group(1))
            else:
                stars.append(m.group(2))
        _parse_cache[path] = (names - {"default"}, stars)
    return _parse_cache[path]


def build_exports(start):
    nodes = {}
    stack = list(start)
    while stack:
        p = stack.pop()
        if p in nodes:
            continue
        names, stars = parse(p)
        targets = [t for t in (resolve(p, s) for s in stars if s.startswith(".")) if t]
        nodes[p] = (set(names), targets)
        stack.extend(targets)
    exports = {p: set(n) for p, (n, _) in nodes.items()}
    changed = True
    while changed:
        changed = False
        for p, (_, targets) in nodes.items():
            for t in targets:
                before = len(exports[p])
                exports[p] |= exports[t]
                if len(exports[p]) != before:
                    changed = True
    return exports


def scan_files():
    files = []
    for root in ROOTS:
        for dp, dns, fns in os.walk(os.path.join(REPO, root)):
            dns[:] = [d for d in dns if d not in SKIP_DIRS]
            files += [os.path.join(dp, fn) for fn in fns if fn.endswith(EXTS)]
    return sorted(files)


def definitions(name):
    cmd = ["grep", "-rnwF", "--include=*.ts", "--include=*.tsx", "--include=*.mts"]
    cmd += [f"--exclude-dir={d}" for d in SKIP_DIRS]
    for pat in (f"function {name}", f"const {name}", f"type {name}"):
        cmd += ["-e", pat]
    cmd.append(REPO)
    res = subprocess.run(cmd, capture_output=True, text=True)
    hits = []
    for line in res.stdout.splitlines():
        parts = line.split(":", 2)
        if len(parts) == 3:
            hits.append((parts[0], parts[1], parts[2].strip()))
    return hits


def modspec(frm, to_path):
    p = os.path.relpath(os.path.splitext(to_path)[0], os.path.dirname(frm)).replace(os.sep, "/")
    if p.endswith("/index"):
        p = p[:-6]
    return p if p.startswith(".") else "./" + p


def suggest(imp_abs, tgt_abs, name, hits):
    if not hits:
        return "No definition found in the repo; the symbol was likely removed or renamed. Inspect manually."
    exp_re = re.compile(
        r"^\s*export\s+(?:declare\s+)?(?:async\s+)?(?:function\s*\*?|const|let|var|class|type|interface|enum)\s+"
        + re.escape(name) + r"\b"
    )
    exported = [h for h in hits if exp_re.search(h[2])]
    cands = exported or hits
    path = cands[0][0]
    note = "" if exported else " The definition has no `export` keyword."
    count = f" {len(cands)} candidate definitions; first one used." if len(cands) > 1 else ""
    if os.path.abspath(path) == os.path.abspath(tgt_abs):
        return f"Target `{rel(tgt_abs)}` defines `{name}` but does not export it. Add `export` to that declaration.{note}{count}"
    return (
        f"Option A (preferred): change the import in `{rel(imp_abs)}` to `from \"{modspec(imp_abs, path)}\"` "
        f"(defined in `{rel(path)}`). "
        f"Option B: re-export it from the target by adding `export {{ {name} }} from \"{modspec(tgt_abs, path)}\";` "
        f"to `{rel(tgt_abs)}`.{note}{count}"
    )


def main():
    for r in ROOTS:
        if not os.path.isdir(os.path.join(REPO, r)):
            raise SystemExit(f"missing root: {r}")
    files = scan_files()
    checked = 0
    unresolved = []
    bindings, reexports = [], []
    for f in files:
        src = read(f)
        for m in IMPORT_RE.finditer(src):
            clause, spec = m.group(1), m.group(2)
            if not spec.startswith("."):
                continue
            bm = BRACE_RE.search(clause)
            if not bm:
                continue
            names = [imp for imp, _ in items(bm.group(1)) if imp != "default"]
            if not names:
                continue
            t = resolve(f, spec)
            if t is None:
                unresolved.append((rel(f), spec))
                continue
            bindings += [(f, t, n) for n in names]
        for m in LIST_RE.finditer(src):
            spec = m.group(2)
            if not spec or not spec.startswith("."):
                continue
            t = resolve(f, spec)
            if t is None:
                unresolved.append((rel(f), spec))
                continue
            reexports += [(f, t, imp) for imp, _ in items(m.group(1)) if imp != "default"]

    exports = build_exports({t for _, t, _ in bindings + reexports})
    checked = len(bindings)
    missing = [b for b in bindings if b[2] not in exports[b[1]]]
    reexp_missing = [b for b in reexports if b[2] not in exports[b[1]]]

    cases = [("import", *c) for c in missing] + [("re-export", *c) for c in reexp_missing]
    defs = {}
    for _, _, _, n in cases:
        if n not in defs:
            defs[n] = definitions(n)

    lines = [
        "# 🔎 Missing Named Exports (aimp17)",
        "",
        f"- Files scanned: {len(files)}",
        f"- Named import bindings checked: {checked}",
        f"- Missing imported names: {len(missing)}",
        f"- Missing re-exported names (`export {{...}} from`): {len(reexp_missing)}",
        f"- Unresolved relative targets: {len(unresolved)}",
        "",
        "## Missing imports",
        "",
        "| importer | target | name |",
        "| --- | --- | --- |",
    ]
    for f, t, n in missing:
        lines.append(f"| {esc(rel(f))} | {esc(rel(t))} | {esc(n)} |")
    lines += ["", "## Missing re-exports", "", "| importer | target | name |", "| --- | --- | --- |"]
    for f, t, n in reexp_missing:
        lines.append(f"| {esc(rel(f))} | {esc(rel(t))} | {esc(n)} |")
    lines += ["", "## Unresolved relative targets", "", "| importer | specifier |", "| --- | --- |"]
    for f, spec in unresolved:
        lines.append(f"| {esc(f)} | {esc(spec)} |")
    lines += ["", "## Details and suggested fixes", ""]
    for i, (kind, f, t, n) in enumerate(cases, 1):
        hits = defs[n]
        lines.append(f"### {i}. `{rel(f)}` ({kind}) `{n}` from `{rel(t)}`")
        lines.append("")
        if hits:
            for p, lno, text in hits[:5]:
                lines.append(f"- `{rel(p)}:{lno}`: {text.replace('`', chr(39))}")
            if len(hits) > 5:
                lines.append(f"- ... {len(hits) - 5} more matches")
        else:
            lines.append("- no definition matches")
        lines.append("")
        lines.append(f"Suggested fix: {suggest(f, t, n, hits)}")
        lines.append("")
    with open(OUT, "w", encoding="utf-8") as fh:
        fh.write("\n".join(lines) + "\n")

    print(f"files={len(files)} checked={checked} missing={len(missing)} "
          f"reexport_missing={len(reexp_missing)} unresolved={len(unresolved)}")
    for f, t, n in (missing + reexp_missing)[:15]:
        print(f"{rel(f)} -> {rel(t)} :: {n}")


if __name__ == "__main__":
    main()
