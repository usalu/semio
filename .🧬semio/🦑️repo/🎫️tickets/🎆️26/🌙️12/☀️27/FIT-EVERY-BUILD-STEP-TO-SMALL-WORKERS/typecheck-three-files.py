"""🔬️ Both compilers over the three files whose "module not found" only 5.9.3 reported; valid only when both ended by themselves with their files listed and no file either of them read changed from before the first run to after the last. Then the same with one import made to miss, which both must report."""
import json, os, re, subprocess, sys, time
R = "/Users/ueli/Documents/semio/"; out = sys.argv[1]; os.makedirs(out, exist_ok=True)
E = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/"
files = [E + "🎯️targets/🧊️wgpu/🌐️browser-host/🟦️.ts", E + "🧱️elements/🌐️World3dHost/🔍️view-fit/🎥️flight.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/📋️contract/🟦️.ts"]
options = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "typecheck-three-files-options.json")))["compilerOptions"]
matchers = R + "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/bun-test-matchers.d.ts"
compilers = {"7.0.2": [R + "node_modules/@typescript/typescript-darwin-arm64/lib/tsc", "--checkers", "1"], "5.9.3": ["node", "--max-old-space-size=9000", R + "node_modules/typescript/lib/tsc.js"]}
stamp = lambda path: (lambda row: (row.st_mtime_ns, row.st_ctime_ns, row.st_size, row.st_ino))(os.stat(path))
def check(name, roots):
    config = f"{out}/{name}.json"; json.dump({"extends": R + "tsconfig.json", "compilerOptions": options, "include": [], "files": [matchers] + roots}, open(config, "w"), ensure_ascii=False)
    rows = {}; broken = []
    for version, command in compilers.items():
        began = time.time(); run = subprocess.run(["/usr/bin/time", "-l", *command, "-p", config, "--listFiles"], capture_output=True, text=True, cwd=R)
        read = {os.path.normpath(os.path.join(R, line)) for line in run.stdout.splitlines() if re.search(r"\.(m|c)?tsx?$|\.json$", line) and "error TS" not in line and not line.startswith(" ")}
        errors = {(os.path.normpath(os.path.join(R, m[1])).removeprefix(R), int(m[2]), m[3], m[4][:160]) for m in re.finditer(r"^(.+?)\((\d+),\d+\): error (TS\d+): (.*)$", run.stdout, re.M)}
        open(f"{out}/{name}-{version}.out", "w").write(run.stdout); open(f"{out}/{name}-{version}.err", "w").write(run.stderr)
        if run.returncode not in (0, 1, 2) or not read: broken.append(version); print(name, version, "BROKE OFF, exit", run.returncode, "|", run.stderr.strip()[:600], flush=True)
        rows[version] = (began, read, errors); print(name, version, "files", len(read), "errors", len(errors), "seconds", round(time.time() - began), "footprint MB", int((re.search(r"(\d+)\s+peak memory footprint", run.stderr) or [0, 0])[1]) >> 20, flush=True)
    if broken: print("NOT VALID: no complete answer from", *broken); sys.exit(4)
    return rows
before = time.time_ns(); real = check("three", [R + path for path in files])
read = {path for _, names, _ in real.values() for path in names if os.path.exists(path)}
moved = sorted(path for path in read if max(stamp(path)[:2]) >= before)
print("read", len(read), "changed since the start:", len(moved), *moved[:5]); print("VALID" if not moved else "NOT VALID")
for version, (_, _, errors) in real.items():
    print(version, "TS2307 anywhere:", sorted(row for row in errors if row[2] == "TS2307")); print(version, "errors in the three files:", sorted(row for row in errors if row[0] in files))
place = lambda errors: {row[:2] for row in errors}
a, b = place(real["5.9.3"][2]), place(real["7.0.2"][2]); print("only 5.9.3 by line:", sorted(a - b)); print("only 7.0.2 by line:", sorted(b - a))
missing = f"{out}/missing.ts"; open(missing, "w").write('import {nothing} from "./not-there.ts";\nexport const value=nothing;\n')
for version, (_, _, errors) in check("missing", [missing]).items(): print(version, "reports the missing module:", any(row[2] == "TS2307" for row in errors))
sys.exit(3 if moved else 0)
