"""🧪️ Runs the suites of the interim series tree (site-int-test.sh) in small groups, each only with spare memory; resumable: `python3 site-int-test.py <state.json>`."""
import json, os, re, subprocess, sys, time, glob, pathlib
tree = pathlib.Path.home() / ".l/3f08/int-test/tree"
state = pathlib.Path(sys.argv[1])
done = json.loads(state.read_text()) if state.exists() else {}
filters = ["NodeGraph/", "ShellHost/", "📥️invocation-frames/", "📤️document-transfer-tabs/", "open-window-effect/", "World3dHost/", "PluginRuntime/", "canvas-pick/", "WasmSessionLoader/", "wasm-bindings/", "zoom-to-fit", "Canvas2dHost/", "🌊️flow/🕸️wasm/🧪️tests/"]
vit, bun = [], []
for path in sorted((tree / "🧰️framework").rglob("🟦️*.ts*")):
    rel = path.relative_to(tree).as_posix()
    if "node_modules" in rel or not any(f in rel for f in filters):
        continue
    if not (re.search(r"\.(test|spec)\.tsx?$", rel) or ("/🧪️tests/" in rel and re.search(r"/🟦️\.tsx?$", rel))):
        continue
    (bun if 'from "bun:test"' in path.read_text() else vit).append(rel)
for path in sorted((tree / "🧰️framework").rglob("*.test.ts*")):
    rel = path.relative_to(tree).as_posix()
    if "node_modules" not in rel and any(f in rel for f in filters) and rel not in vit and rel not in bun:
        (bun if 'from "bun:test"' in path.read_text() else vit).append(rel)
runtime = glob.glob(str(pathlib.Path.home() / "Library/Caches/semio/runtimes/bun/*/bun"))[0]
def spare():
    out = subprocess.run(["repo", "capacity", "status", "--json", "--summary"], cwd=pathlib.Path.home() / "Documents/semio", capture_output=True, text=True).stdout
    return json.loads(out)["headroomMegabytes"]
groups = [("vitest", vit[i:i + 5]) for i in range(0, len(vit), 5)] + [("bun", [f]) for f in bun]
start = time.time()
for index, (runner, files) in enumerate(groups):
    key = runner + ":" + "|".join(files)
    if key in done:
        continue
    while spare() < 700 and time.time() - start < 540:
        time.sleep(15)
    if time.time() - start >= 540 or spare() < 700:
        break
    command = [runtime, "x", "--no-install", "vitest", "run", "-c", "vitest.config.mjs", *files] if runner == "vitest" else [runtime, "test", "./" + files[0]]
    result = subprocess.run(command, cwd=tree, capture_output=True, text=True, timeout=400)
    text = result.stdout + result.stderr
    if runner == "vitest":
        summary = re.findall(r"^\s*Tests\s+(.*)$", re.sub(r"\x1b\[[0-9;]*m", "", text), re.M)
        counts = dict((word, int(number)) for number, word in re.findall(r"(\d+) (passed|failed)", summary[-1])) if summary else {}
    else:
        counts = {"passed": int((re.findall(r"^\s*(\d+) pass$", text, re.M) or [0])[-1]), "failed": int((re.findall(r"^\s*(\d+) fail$", text, re.M) or [0])[-1])}
    done[key] = {"status": result.returncode, **counts, "failures": re.findall(r"^\s*(?:FAIL|\(fail\)) .*$", text, re.M)[:8], "tail": "" if result.returncode == 0 else text[-1500:]}
    state.write_text(json.dumps(done, ensure_ascii=False, indent=1))
rows = list(done.values())
print(f"{len(done)}/{len(groups)} groups, {len(vit)} vitest files, {len(bun)} bun files; passed {sum(r.get('passed',0) for r in rows)}, failed {sum(r.get('failed',0) for r in rows)}, red groups {sum(1 for r in rows if r['status'])}")
for row in rows:
    if row["status"]:
        print("\n".join(row["failures"]) or row["tail"][-600:])
