import concurrent.futures as cf, glob, os, pathlib, re, subprocess, sys, time
ROOT = pathlib.Path("/Users/ueli/Documents/semio")
TESTS = ROOT / "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests"
TICKET = ROOT / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END"
OUT = TICKET / "🗑️generated" / "oracles-dec5"
ENV = {**os.environ, "SEMIO_MACHINE_STATE_DIRECTORY": str(ROOT / ".cache"), "PYTHONIOENCODING": "utf-8"}
REPO = "/Users/ueli/.local/bin/repo"
PY = "/Users/ueli/Documents/semio/.cache/b/d/m/python/environments/workspace-3b97251b6599d245/bin/python"
SKIP = {"🏗️export-bim-1-ifc/🏷️classification-psets/🐍️.py"}  # sub-modules imported by the parent
MODULES = {p for p in glob.glob(str(TESTS / "🏗️export-bim-1-ifc/*/🐍️.py"))}

def snapshot():
    out = {}
    for dp, _, fns in os.walk(TESTS):
        for fn in fns:
            p = os.path.join(dp, fn)
            st = os.stat(p)
            out[p] = (st.st_mtime_ns, st.st_size)
    return out

def entries():
    rows = []
    for f in sorted(TESTS.glob("*/🐍️.py")) + sorted(TESTS.glob("*/*/🐍️.py")) + sorted(TESTS.glob("*/🟦️.ts")):
        rel = f.relative_to(TESTS).as_posix()
        if str(f) in MODULES and "🏗️export-bim-1-ifc/" in rel and rel != "🏗️export-bim-1-ifc/🐍️.py":
            continue
        if f.suffix == ".ts":
            tsrc = f.read_text(encoding="utf-8")
            tm = re.search(r"bun 🟦️\.ts check <(?:path to )?([^>`]+?)>", tsrc)
            if tm:
                rows.append((rel, "bun", [f, "check", str(TESTS / tm.group(1).strip())]))
            else:
                rows.append((rel, "bun", [f]))
            continue
        src = f.read_text(encoding="utf-8")
        m = re.search(r"python 🐍️\.py check <(?:path to )?([^>`]+?)>", src)
        if not m:
            rows.append((rel, "py-noargs", [f]))
            continue
        target = m.group(1).strip().replace("<S>/", "")
        if target == "S": target = "🧫️fixtures/🧬️mutations"
        rows.append((rel, "py", [f, "check", str(TESTS / target)]))
    return rows

def run(row):
    rel, kind, args = row
    name = rel.replace("/", "__")
    log = OUT / f"{name}.log"
    if kind == "py-noargs":
        return (rel, "SKIP", "no check usage in docstring", "", log)
    if kind in ("py", "bun") and len(args) > 2 and not pathlib.Path(args[2]).exists():
        return (rel, "NOPATH", args[2], "", log)
    cmd = [PY] + [str(a) for a in args] if kind == "py" else [REPO, "tools", "exec", "--light", "bun", "--"] + [str(a) for a in args]
    t0 = time.time()
    try:
        r = subprocess.run(cmd, cwd=str(TESTS), capture_output=True, text=True, timeout=900, env=ENV)
        code = r.returncode; text = r.stdout + r.stderr
    except subprocess.TimeoutExpired as e:
        code = "TIMEOUT"; text = str(e)
    log.write_text(f"$ {' '.join(cmd)}\n# exit {code}\n{text}", encoding="utf-8")
    lines = [l for l in text.splitlines() if l.strip()]
    err = next((l for l in lines if re.search(r"error|Error|assert|Traceback|FAIL|disagree|mismatch|ModuleNotFound", l)), lines[-1] if lines else "")
    return (rel, "PASS" if code == 0 else f"FAIL({code})", err[:220].replace("|", "/"), " ".join(cmd), log)

if __name__ == "__main__":
    mode = sys.argv[1] if len(sys.argv) > 1 else "run"
    rows = entries()
    if mode == "list":
        for r in rows: print(r[0], r[1], r[2][1:] if len(r[2]) > 1 else r[2])
        print(len(rows), "entries"); sys.exit(0)
    before = snapshot()
    results = []
    with cf.ThreadPoolExecutor(max_workers=4) as ex:
        for res in ex.map(run, rows):
            results.append(res); print(res[0], res[1], res[2], flush=True)
    after = snapshot()
    changed = [p for p in set(before) | set(after) if before.get(p) != after.get(p)]
    print("CHANGED_FILES_DURING_RUN", len(changed), changed[:20])
    with open(OUT / "results.tsv", "w", encoding="utf-8") as f:
        for r in results: f.write("\t".join(str(x) for x in r[:4]) + "\n")
