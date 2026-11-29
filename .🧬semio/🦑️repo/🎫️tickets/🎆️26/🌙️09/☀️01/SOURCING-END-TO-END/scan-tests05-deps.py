# 🔍 Scan framework crates for transitively mounted sources that reference semio_plugin_tests_05_N and report missing Cargo dependencies
import os, re, sys, json
ROOT = "/Users/ueli/Documents/semio/🧰️framework"
PATH_RE = re.compile(r'#\[path\s*=\s*"([^"]+)"\]')
REF_RE = re.compile(r'semio_plugin_tests_05_(\d+)')
TOML_PATH_RE = re.compile(r'^\s*path\s*=\s*"([^"]+)"', re.M)

def toml_targets(cargo):
    txt = open(cargo, encoding="utf-8").read()
    out = []
    for m in re.finditer(r'\[\[test\]\]|\[\[bench\]\]|\[\[example\]\]|\[lib\]', txt):
        seg = txt[m.end():m.end() + 400].split("\n[")[0]
        pm = TOML_PATH_RE.search(seg)
        if pm:
            out.append(os.path.normpath(os.path.join(os.path.dirname(cargo), pm.group(1))))
    return out

def walk_sources(roots):
    seen, stack = set(), list(roots)
    while stack:
        f = stack.pop()
        if f in seen or not os.path.isfile(f):
            continue
        seen.add(f)
        if f.endswith(".rs"):
            txt = open(f, encoding="utf-8", errors="ignore").read()
            for m in PATH_RE.finditer(txt):
                stack.append(os.path.normpath(os.path.join(os.path.dirname(f), m.group(1))))
    return seen

crates = []
for dp, dns, fns in os.walk(ROOT):
    if "Cargo.toml" in fns and "/target" not in dp:
        crates.append(os.path.join(dp, "Cargo.toml"))

report = []
for cargo in sorted(crates):
    d = os.path.dirname(cargo)
    txt = open(cargo, encoding="utf-8").read()
    name = re.search(r'^name\s*=\s*"([^"]+)"', txt, re.M)
    if not name:
        continue
    roots = []
    for cand in ["🦀️.rs", "src/lib.rs", "src/main.rs"]:
        p = os.path.join(d, cand)
        if os.path.isfile(p):
            roots.append(p)
    for cand in ["tests", "src"]:
        pd = os.path.join(d, cand)
        if os.path.isdir(pd):
            for dp, _, fns in os.walk(pd):
                roots += [os.path.join(dp, x) for x in fns if x.endswith(".rs")]
    roots += toml_targets(cargo)
    if os.path.isfile(os.path.join(d, "🦀️.rs")):
        pass
    srcs = walk_sources(roots)
    refs = {}
    for f in srcs:
        if f.endswith(".rs"):
            for m in REF_RE.finditer(open(f, encoding="utf-8", errors="ignore").read()):
                refs.setdefault(m.group(1), set()).add(os.path.relpath(f, ROOT))
    if not refs:
        continue
    dep_names = {f"semio-plugin-tests-05-{n}" for n in refs}
    # the crate itself is excluded from needing its own dep
    own = name.group(1)
    needed = sorted(x for x in dep_names if x != own)
    present = {m.group(1) for m in re.finditer(r'^(semio-plugin-tests-05[\w-]*)\s*=', txt, re.M)}
    missing = [x for x in needed if x not in present]
    report.append({"crate": own, "cargo": os.path.relpath(cargo, ROOT), "needs": needed, "missing": missing,
                   "files": sorted(refs.get(n, set()) for n in []) or sorted({f for n in refs for f in refs[n]})[:50]})

json.dump(report, open(sys.argv[1], "w", encoding="utf-8"), ensure_ascii=False, indent=1)
for r in report:
    print(("MISSING " if r["missing"] else "ok      ") + r["crate"] + " needs=" + ",".join(r["needs"]) + " missing=" + ",".join(r["missing"]))
