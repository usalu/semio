"""🪢️ Merges this Mac's part back into files whose newest version comes from another machine and lacks lines of ours: three-way with the head our merge was built on as base. Reports; writes with --write; leaves conflicts under remerge/."""
import glob, hashlib, json, os, subprocess, sys, tempfile
B = "/Users/ueli/semio-g1-m10-integration-2026-12-27/"; blobs = "/Volumes/semio-store/v1/blobs/"
report = {row[2]: row for row in json.load(open(B + "survival.json")) if row[0]}
rows = {row["path"]: row for row in map(json.loads, open(B + "rows-final.jsonl")) if row["path"] in report}
newest = {}
for name in glob.glob("/Volumes/semio-store/v1/origins/*/segments/*"):
    for line in open(name, errors="replace"):
        if '"put"' not in line: continue
        try: event = json.loads(line)
        except ValueError: continue
        if event["path"] in rows and event["hlc"] > newest.get(event["path"], ("",))[0]: newest[event["path"]] = (event["hlc"], event["sha256"])
raw = lambda path: open(path, "rb").read() if os.path.exists(path) else b""
for path, row in sorted(rows.items(), key=lambda item: -report[item[0]][0]):
    now = raw(path); hlc, sha = newest.get(path, ("", "")); writer = hlc.split("-", 2)[-1]
    if "/🧊️gltf/" in path or hashlib.sha256(now).hexdigest() != sha or writer == "g1-m10" or "/🗺️surface/🎨️paint/" in path or path in ("📋️build-owners.json", "🧰️framework/Cargo.toml"): continue
    wanted = raw(B + "clash-final/merged/" + path) if row["class"].startswith("clash") else raw(B + "keep/local/" + path)
    base = raw(blobs + row["head"][:2] + "/" + row["head"]) if row["head"] else b""
    with tempfile.TemporaryDirectory() as folder:
        for name, data in (("now", now), ("base", base), ("ours", wanted)): open(folder + "/" + name, "wb").write(data)
        run = subprocess.run(["git", "merge-file", "-p", "--diff3", folder + "/now", folder + "/base", folder + "/ours"], capture_output=True)
    state = "nothing to add" if run.returncode == 0 and run.stdout == now else "clean" if run.returncode == 0 else f"conflict {run.returncode}"
    print(state, writer, f"{report[path][0]}/{report[path][1]}", path[-110:])
    if state.startswith("conflict"):
        for kind, data in (("now", now), ("base", base), ("ours", wanted), ("diff3", run.stdout)):
            goal = B + f"remerge/{kind}/{path}"; os.makedirs(os.path.dirname(goal), exist_ok=True); open(goal, "wb").write(data)
    elif state == "clean" and "--write" in sys.argv and raw(path) == now:
        temporary = path + ".tmp-remerge"; open(temporary, "wb").write(run.stdout); os.chmod(temporary, os.stat(path).st_mode & 0o777); os.replace(temporary, path)
