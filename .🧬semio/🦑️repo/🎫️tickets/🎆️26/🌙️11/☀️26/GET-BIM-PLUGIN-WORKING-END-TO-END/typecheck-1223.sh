#!/bin/sh
# 🔬️ Type-checks the files of typecheck-files-1223.txt in portions, each compiler held below 2 GB, one after another.
# Usage: sh typecheck-1223.sh [--list] [--only=N] [--match=REGEX] [--skip=REGEX] [--name=typecheck-1223] [--importers] [--portion=8] [--heap=1800]
# Result: errors per file, ours apart from the others', on screen and in 🗑️generated/typecheck-1223/summary.txt
here=$(cd "$(dirname "$0")" && pwd)
exec python3 -I - "$here" "$@" <<'PY'
import json, os, re, subprocess, sys, time

here = sys.argv[1]
options = dict((a.lstrip("-").split("=", 1) + [""])[:2] for a in sys.argv[2:])
portion, heap = int(options.get("portion") or 8), int(options.get("heap") or 1800)
root = here
while not os.path.exists(os.path.join(root, "nx.json")) and os.path.dirname(root) != root:
    root = os.path.dirname(root)
repo = os.environ.get("REPO", "repo")
out = os.path.join(here, "🗑️generated", options.get("name") or "typecheck-1223")

listed = [line.strip() for line in open(os.path.join(here, "typecheck-files-1223.txt"), encoding="utf-8") if line.strip()]
ours = sorted({os.path.normpath(path).replace(os.sep, "/") for path in listed})
files = [path for path in ours if path.endswith((".ts", ".tsx", ".mts")) and os.path.isfile(os.path.join(root, path))]
for path in sorted(set(ours) - set(files)):
    print("skipped (absent or not TypeScript):", path)

if options.get("match"):
    files = [path for path in files if re.search(options["match"], path)]
if options.get("skip"):
    files = [path for path in files if not re.search(options["skip"], path)]


def package(path):
    folder = os.path.dirname(path)
    while folder and not os.path.exists(os.path.join(root, folder, "package.json")):
        folder = os.path.dirname(folder)
    parts = path.split("/")
    return "/".join(parts[: max(len(folder.split("/")), 6)])


groups = {}
for path in files:
    groups.setdefault(package(path), []).append(path)
queue = []
for name in sorted(groups):
    for start in range(0, len(groups[name]), portion):
        part = groups[name][start : start + portion]
        if queue and len(queue[-1]) + len(part) <= portion:
            queue[-1] += part
        else:
            queue.append(list(part))

if options.get("only"):
    queue = [queue[int(options["only"]) - 1]]
    files = list(queue[0])

if "list" in options:
    for index, part in enumerate(queue, 1):
        print(f"portion {index}: {len(part)} file(s)")
        print("".join(f"  {path}\n" for path in part), end="")
    sys.exit(0)

os.makedirs(out, exist_ok=True)
environment = dict(os.environ)
environment["NODE_OPTIONS"] = f"{environment.get('NODE_OPTIONS', '')} --max-old-space-size={heap}".strip()
environment.setdefault("SEMIO_LANGUAGE", "en")
found, unchecked, cut, run = {}, [], False, 0
started = time.time()
while queue:
    part = queue.pop(0)
    run += 1
    command = [repo, "typecheck", "--json", "--local", "--all-errors"] + ([] if "importers" in options else ["--no-importers"]) + ["--"] + part
    print(f"[{run}] {len(part)} file(s), {len(queue)} portion(s) after this one", flush=True)
    log = os.path.join(out, f"portion-{run}.log")
    with open(log, "w", encoding="utf-8") as errors:
        answer = subprocess.run(command, cwd=root, env=environment, stdout=subprocess.PIPE, stderr=errors, text=True)
    result = None
    start = answer.stdout.find("{")
    if start >= 0:
        try:
            result = json.JSONDecoder().raw_decode(answer.stdout[start:])[0]
        except ValueError:
            pass
    crashed = result is None or "diagnostics" not in result or any(not row["file"] for row in result["diagnostics"]) or (result["status"] == "failed" and not result["diagnostics"] and not result["drift"])
    if crashed:
        with open(log, "a", encoding="utf-8") as errors:
            errors.write(answer.stdout)
        if len(part) > 1:
            print(f"    no result (exit {answer.returncode}), checking it in halves; see {log}")
            queue[:0] = [part[: len(part) // 2], part[len(part) // 2 :]]
        else:
            unchecked.append((part[0], log))
        continue
    cut = cut or result["truncated"]
    for row in result["diagnostics"]:
        print(f"    {'OURS' if row['file'] in ours else 'other'} {row['file']}:{row['line']} {row['code']} {row['message']}", flush=True)
    for row in result["diagnostics"]:
        found.setdefault(row["file"], set()).add((row["line"], row["column"], row["code"], row["message"]))
    for row in result["drift"]:
        found.setdefault(row["declaration"], set()).add((0, 0, "drift", json.dumps(row, ensure_ascii=False)))

lines = [f"type check of {len(files)} file(s) in {run} run(s), {int(time.time() - started)} s"]
for title, mine in (("OURS", True), ("OTHERS", False)):
    names = sorted((name for name in found if (name in ours) == mine), key=lambda name: (-len(found[name]), name))
    lines.append(f"\n{title}: {sum(len(found[name]) for name in names)} error(s) in {len(names)} file(s)")
    lines += [f"{len(found[name]):5}  {name}" for name in names]
    for name in names:
        lines.append(f"\n{name}")
        lines += [f"  {line}:{column} {code} {message}" for line, column, code, message in sorted(found[name])]
if unchecked:
    lines.append(f"\nNOT CHECKED ({len(unchecked)}; did not fit or did not run, see the log):")
    lines += [f"  {path}  {log}" for path, log in unchecked]
if cut:
    lines.append("\nSome error lists were cut short by the checker; fix the listed ones and run again.")
with open(os.path.join(out, "summary.txt"), "w", encoding="utf-8") as summary:
    summary.write("\n".join(lines) + "\n")
print("\n".join(lines))
sys.exit(1 if found or unchecked else 0)
PY
