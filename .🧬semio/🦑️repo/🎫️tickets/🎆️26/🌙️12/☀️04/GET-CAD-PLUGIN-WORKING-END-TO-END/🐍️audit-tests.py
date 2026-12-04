import os, sys, re, json
P = sys.argv[1]
out = []
def w(s=""): out.append(s)
def rel(p): return os.path.relpath(p, P)
def walk(base):
    for dp, dn, fn in os.walk(base):
        dn[:] = [d for d in dn if d not in ("node_modules", "target", ".git")]
        for f in fn: yield os.path.join(dp, f)
files = list(walk(P))
# Rust
w("## Rust crates (#[test] counts, crate = dir with Cargo.toml containing [package])")
crates = []
for f in files:
    if os.path.basename(f) == "Cargo.toml":
        try: t = open(f, encoding="utf-8").read()
        except: continue
        if "[package]" in t: crates.append(os.path.dirname(f))
tot = 0; zero = []
for c in sorted(crates):
    n = 0; inline = 0; itests = 0
    for f in walk(c):
        if f.endswith(".rs"):
            s = open(f, encoding="utf-8", errors="ignore").read()
            n += len(re.findall(r"#\[(?:tokio::|async_std::)?test\b", s))
            if "/tests/" in f.replace(os.sep, "/"): itests += 1
    tot += n
    if n == 0: zero.append(rel(c))
    w(f"{n:5d}  {rel(c)}")
w(f"TOTAL #[test] = {tot}, crates = {len(crates)}, crates with 0 tests = {len(zero)}")
for z in zero: w(f"  ZERO: {z}")
w("")
# TS
w("## TypeScript test-like files")
ts_tests = []
for f in files:
    if f.endswith((".ts", ".tsx", ".mjs", ".js")) and "/node_modules/" not in f:
        p = rel(f)
        low = p.lower()
        if "🧪" in p or "test" in low:
            ts_tests.append(p)
w(f"files under 🧪 or with 'test' in path: {len(ts_tests)}")
named = [x for x in ts_tests if re.search(r"\.(test|spec)\.", x)]
w(f"  *.test/*.spec named: {len(named)}")
calls = 0; runners = {}
for f in files:
    if f.endswith((".ts", ".tsx", ".mjs", ".js")) and "/node_modules/" not in f:
        s = open(f, encoding="utf-8", errors="ignore").read()
        m = re.findall(r"from\s+['\"](node:test|vitest|bun:test|jest|@jest/globals)['\"]", s)
        if m or re.search(r"^\s*(it|test|describe)\(", s, re.M):
            calls += 1
            for x in m: runners[x] = runners.get(x, 0) + 1
w(f"  files importing test runners or calling it/test/describe: {calls} runners={runners}")
w("")
# JSON test cases / fixtures
w("## JSON test cases and fixtures")
jtest = []
for f in files:
    if f.endswith(".json") and "/node_modules/" not in f:
        p = rel(f)
        if "🧪" in p or "fixture" in p.lower() or "🧫" in p:
            jtest.append(p)
w(f"JSON under 🧪 or fixture folders: {len(jtest)}")
# python oracles
oracles = [rel(f) for f in files if f.endswith(".py") and "/node_modules/" not in f]
w(f"python oracle/tooling files: {len(oracles)}")
for o in oracles: w(f"  {o}")
w("")
# feature folders without tests
w("## Feature folders with no test subtree (candidates)")
std = os.path.join(P, "🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any")
exts = os.path.join(P, "🧩️extensions")
feat = []
for base in [std, exts]:
    for dp, dn, fn in os.walk(base):
        if "node_modules" in dp: continue
        if dp == base: continue
        depth = os.path.relpath(dp, base).count(os.sep)
        if depth > 2: continue
        content = [f for f in fn if f.endswith((".json", ".rs", ".ts"))]
        if not content and not dn: continue
        subtree = []
        for r, d2, f2 in os.walk(dp):
            for x in f2:
                if x.endswith((".rs", ".ts", ".json")) and (("🧪" in r) or ("test" in r.lower()) or x.endswith((".test.ts", ".spec.ts")) or x == "Cargo.toml"):
                    subtree.append(x)
        has_test = any(("🧪" in r) or ("test" in r.lower()) for r, _, _ in os.walk(dp))
        has_rs_test = False
        for r, d2, f2 in os.walk(dp):
            for x in f2:
                if x.endswith(".rs"):
                    if "#[test]" in open(os.path.join(r, x), encoding="utf-8", errors="ignore").read(): has_rs_test = True; break
            if has_rs_test: break
        if not has_test and not has_rs_test:
            feat.append(rel(dp))
w(f"folders (depth<=2) with no test folder and no #[test]: {len(feat)}")
for x in feat: w(f"  {x}")
open(sys.argv[2], "w", encoding="utf-8").write("\n".join(out) + "\n")
print("ok", len(out))
