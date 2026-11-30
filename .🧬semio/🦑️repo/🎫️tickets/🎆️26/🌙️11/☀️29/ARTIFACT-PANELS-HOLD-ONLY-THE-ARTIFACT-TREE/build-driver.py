"""🏗️ Runs `repo cargo` once per Cargo workspace for the crates whose Rust sources changed since the ticket opened, one queue slot at a time."""
import os, re, subprocess, sys, time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[7]
OUT = Path(sys.argv[1]); MODE = sys.argv[2]; ONLY = sys.argv[3:]
SINCE = time.mktime((2026, 11, 29, 0, 28, 0, 0, 0, -1))
ENV = {**{k: v for k, v in os.environ.items() if k not in ("SDKROOT", "CPATH", "LIBRARY_PATH", "MANPATH", "__PYVENV_LAUNCHER__", "__CFBundleIdentifier")}, "SEMIO_LANGUAGE": "en"}
SKIP = {"node_modules", ".git", ".cache", "target", "🗑️generated", "🎫️tickets", "dist"}

def manifests():
    for top in (ROOT / "🧰️framework", ROOT / "✏️s"):
        for d, dirs, files in os.walk(top):
            dirs[:] = [x for x in dirs if x not in SKIP]
            if "Cargo.toml" in files:
                yield Path(d) / "Cargo.toml"

def changed():
    out = []
    for top in (ROOT / "🧰️framework", ROOT / "✏️s"):
        for d, dirs, files in os.walk(top):
            dirs[:] = [x for x in dirs if x not in SKIP]
            out += [Path(d) / f for f in files if f.endswith(".rs") and (Path(d) / f).stat().st_mtime >= SINCE]
    return out

def workspace(m):
    t = m.read_text()
    r = re.search(r'^workspace *= *"([^"]+)"', t, re.M)
    if r: return (m.parent / r.group(1)).resolve()
    for p in [m.parent, *m.parent.parents]:
        c = p / "Cargo.toml"
        if c.exists() and re.search(r"^\[workspace\]", c.read_text(), re.M): return p
        if p == ROOT: return ROOT

crates = []
for m in manifests():
    t = m.read_text(); n = re.search(r'^name *= *"([^"]+)"', t, re.M)
    if not n or "[package]" not in t: continue
    lib = re.findall(r'^path *= *"([^"]+\.rs)"', t, re.M)
    home = [(m.parent / p).resolve().parent for p in lib] or [m.parent]
    crates.append((n.group(1), m, home))
homes = {h: c for c in crates for h in c[2]}
owners = {}
for f in changed():
    best = next((homes[p] for p in f.parents if p in homes), None)
    if best: owners[best[0]] = best[1]
groups = {}
for name, m in owners.items(): groups.setdefault(workspace(m), []).append(name)
order = sorted(groups, key=lambda w: (next((i for i, o in enumerate(ONLY) if o in str(w)), 99), len(groups[w])))
for w in order:
    rel = str(w.relative_to(ROOT))
    if "🗿️artifacts" not in rel and rel not in ("✏️s/🔌️plugins/📕️norm", "✏️s/🔌️plugins/🗄️stdio"): continue
    if ONLY and not any(o in rel for o in ONLY): continue
    names = sorted(groups[w])
    if MODE == "list": print(rel or ".", *names); continue
    log = OUT / (re.sub(r"[^A-Za-z0-9]+", "_", rel).strip("_") or "root"); log = log.with_suffix(f".{MODE}.txt")
    args = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--", "check" if MODE == "lib" else MODE] + ({"test": ["--no-fail-fast", "--lib"], "check": ["--tests", "--keep-going"], "lib": ["--lib", "--keep-going"]}[MODE]) + [x for n in names for x in ("-p", n)]
    for _ in range(3):
        with log.open("w") as f: code = subprocess.run(args, cwd=w, stdout=f, stderr=subprocess.STDOUT, env=ENV).returncode
        if code != 137 and not (code == 1 and " Checking" not in log.read_text(errors="replace")): break
    text = log.read_text(errors="replace")
    print(f"{rel or 'ROOT'} exit={code} errors={len(re.findall(r'^error', text, re.M))} results={len(re.findall(r'^test result: ok', text, re.M))} failed={len(re.findall(r'^test .*FAILED', text, re.M))} log={log.name}", flush=True)
