"""⚖️ Both compilers over every file that ever differed between them (the two lists in typecheck-native.md and the sample outputs), on the present tree, each with the options the stage writes; names every difference left, one row each. Usage: typecheck-native-differences.py <out>"""
import json, os, re, subprocess, sys, time
R = "/Users/ueli/Documents/semio/"; T = os.path.dirname(os.path.abspath(__file__)); out = os.path.abspath(sys.argv[1]); os.makedirs(out, exist_ok=True)
L = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/"; P = "🧰️framework/🔨️modules/🏃️process/"
named = set()
for path in re.findall(r"^- `((?:🔨️modules|🛍️products)/[^`]+)` \d+:\d+ TS", open(T + "/typecheck-native.md", encoding="utf8").read(), re.M): named.add("🧰️framework/" + path)
named |= set(json.load(open(T + "/typecheck-native-difference-files.json", encoding="utf8")))
gone = sorted(path for path in named if not os.path.isfile(R + path)); named = sorted(named - set(gone))
options = json.load(open(T + "/typecheck-three-files-options.json"))["compilerOptions"]
matchers = R + L + "📦️packages/🟦️typescript/bun-test-matchers.d.ts"
library = [path for path in named if path.startswith((L, P))]
configs = {"library": (R + L + "📦️packages/🟦️typescript/tsconfig.json", {k: v for k, v in options.items() if k != "types"}, library), "workspace": (R + "tsconfig.json", options, [path for path in named if path not in library])}
compilers = {"7.0.2": [R + "node_modules/@typescript/typescript-darwin-arm64/lib/tsc", "--checkers", "1"], "5.9.3": ["node", "--max-old-space-size=12000", R + "node_modules/typescript/lib/tsc.js"]}
print("files", len(named), "gone since:", len(gone), *gone, flush=True); broken = False
for name, (extends, chosen, files) in configs.items():
    config = f"{out}/{name}.json"; json.dump({"extends": extends, "compilerOptions": chosen, "include": [], "files": [matchers] + [R + path for path in files]}, open(config, "w"), ensure_ascii=False)
    rows = {}; before = time.time_ns()
    for version, command in compilers.items():
        began = time.time(); run = subprocess.run(["/usr/bin/time", "-l", *command, "-p", config, "--listFiles"], capture_output=True, text=True, cwd=R)
        open(f"{out}/{name}-{version}.out", "w").write(run.stdout); open(f"{out}/{name}-{version}.err", "w").write(run.stderr)
        read = [os.path.normpath(os.path.join(R, line)) for line in run.stdout.splitlines() if re.search(r"\.(m|c)?tsx?$|\.json$", line) and "error TS" not in line and not line.startswith(" ")]
        rows[version] = (read, {(os.path.normpath(os.path.join(R, m[1])).removeprefix(R), int(m[2]), int(m[3]), m[4]): m[5][:200] for m in re.finditer(r"^(.+?)\((\d+),(\d+)\): error (TS\d+): (.*)$", run.stdout, re.M)})
        ok = run.returncode in (0, 1, 2) and bool(read); broken |= not ok
        print(name, version, "exit", run.returncode, "" if ok else "BROKE OFF " + run.stderr[:600], "files", len(read), "errors", len(rows[version][1]), "seconds", round(time.time() - began), "footprint MB", int((re.search(r"(\d+)\s+peak memory footprint", run.stderr) or [0, 0])[1]) >> 20, flush=True)
    moved = sorted({path for read, _ in rows.values() for path in read if os.path.exists(path) and max(os.stat(path).st_mtime_ns, os.stat(path).st_ctime_ns) >= before})
    print(name, "changed during the runs:", len(moved), *moved[:5])
    a, b = rows["5.9.3"][1], rows["7.0.2"][1]
    print(name, "files with an error, 5.9.3:", len({k[0] for k in a}), "7.0.2:", len({k[0] for k in b}), "same files:", {k[0] for k in a} == {k[0] for k in b})
    for label, one, other in (("only 5.9.3", a, b), ("only 7.0.2", b, a)):
        for key in sorted(set(one) - set(other)):
            twin = [f"{k[2]} {k[3]}" for k in set(other) - set(one) if k[:2] == key[:2]]
            print(name, label, key[0], f"{key[1]}:{key[2]}", key[3], "| same line in the other:" if twin else "| LINE ONLY HERE", *twin, "|", one[key][:140])
sys.exit(4 if broken else 0)
