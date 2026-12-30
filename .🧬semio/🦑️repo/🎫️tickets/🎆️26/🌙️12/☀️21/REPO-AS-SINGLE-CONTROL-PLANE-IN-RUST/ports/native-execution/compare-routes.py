#!/usr/bin/env python3
"""⚖️ Runs sample commands on the installed `repo` over the native and the TypeScript semio route and prints plan, order, cache keys, outputs, exit code and time side by side.

python3 -I compare-routes.py <repository> <result folder> [--run] [--heavy] [--rust] [--without-graph] [--only=<name>,…] [--samples=<n>] [--timeout=<seconds>] [--repo=<program>]

Without --run every sample is only planned. With --run the samples marked `run` are executed: both routes without the cache, then both with it. Declared outputs are put aside before the first run and put back after every run. Sources are never written; a changed file below a planned project is named.
With --without-graph the machine must hold no sealed graph. All samples are planned natively first, because a TypeScript plan may seal one, and are held to the goals: median below 300 ms after one warming call, peak below 300 MB, no TypeScript process. A native plan is stopped as soon as it hands over. This mode only plans.
The TypeScript route is chosen by SEMIO_OFFLOAD=never, which the native planner declines and which keeps all work on this machine; both routes get the same number of tasks at a time.
@see ./compare-routes.json @see ./compare-routes.test.py"""
import hashlib, json, os, re, shutil, signal, statistics, subprocess, sys, threading, time
from pathlib import Path

FLOOR = 13.5 * 2**30
SLOTS = "2"
OFF = {"SEMIO_REPO_SELF_REINSTALL": "off", "SEMIO_REPO_DOWNLOADS": "off", "CARGO_NET_OFFLINE": "true", "RUSTUP_AUTO_INSTALL": "0", "GOTOOLCHAIN": "local", "SEMIO_LANGUAGE": "en", "SEMIO_REPO_PROFILE": "1"}
DROPPED = ("SEMIO_BUILD_PARALLEL", "SEMIO_BUILD_TOOL", "SEMIO_BUILD_GRAPH_POLICY", "SEMIO_BUILD_WORKERS", "SEMIO_OFFLOAD", "SEMIO_SCRIPT_PROCESS_INVOCATION")
ROUTES = ("native", "typescript")
NOTE = re.compile(r"^(\S+): \[semio\] (.*)$")
KEY = re.compile(r"^cache key ([0-9a-f]{64})$")
WAITED = re.compile(r"waiting for host capacity")
HANDOVER = re.compile(r"takes over|continues with the TypeScript reader|waiting for host capacity|Reading the project graph|^\[script\]")
GOAL_MS, GOAL_MB = 300, 300


class Refused(Exception):
    """🚫️ A sample that must not be started."""


def environment(route):
    env = {name: value for name, value in os.environ.items() if name not in DROPPED} | OFF
    return env | ({"SEMIO_BUILD_PARALLEL": SLOTS, "SEMIO_OFFLOAD": "never"} if route == "typescript" else {})


def call(program, root, words, route, timeout, bare=False):
    """▶️ One command in its own process group: exit code, both streams with the time of each line, the whole time in milliseconds and the peak memory of its largest process in MB. A bare command is stopped at the first sign of a handover."""
    begin = time.monotonic()
    child = subprocess.Popen([program, *words], cwd=root, env=environment(route), stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE, start_new_session=True)
    streams, handed = {"out": [], "err": []}, threading.Event()

    def read(name, pipe):
        for line in pipe:
            streams[name].append(((time.monotonic() - begin) * 1000, line.decode("utf-8", "replace").rstrip("\n")))
            if bare and name == "err" and HANDOVER.search(streams[name][-1][1]):
                handed.set()

    readers = [threading.Thread(target=read, args=row, daemon=True) for row in (("out", child.stdout), ("err", child.stderr))]
    [reader.start() for reader in readers]
    ended, late = None, False
    try:
        while not (ended := peak(child)):
            late = time.monotonic() - begin > timeout
            if late or handed.is_set():
                break
            time.sleep(0.002)
        code = child.returncode if ended else stop(child)
    except KeyboardInterrupt:
        stop(child)
        raise
    whole = (time.monotonic() - begin) * 1000
    [reader.join(5) for reader in readers]
    return {"code": "time limit" if late else code, "ms": whole, "mb": ended, "pid": child.pid, "handed": handed.is_set(), **streams}


def peak(child):
    """🧠️ The peak memory in MB once the command has ended, else nothing."""
    done, status, used = os.wait4(child.pid, os.WNOHANG)
    if not done:
        return None
    child.returncode = os.waitstatus_to_exitcode(status)
    return max(used.ru_maxrss / (2**20 if sys.platform == "darwin" else 2**10), 0.1)


def stop(child):
    for number, wait in ((signal.SIGINT, 20), (signal.SIGTERM, 15), (signal.SIGKILL, 5)):
        try:
            os.killpg(child.pid, number)
            return child.wait(wait)
        except subprocess.TimeoutExpired:
            continue
        except ProcessLookupError:
            return child.wait(5)
    return child.returncode


def route_of(result):
    """🧭️ The route a command really took, from the profile of its own process, and why the native one declined; a task's script prints profiles too."""
    rows, own = [], False
    for _, line in result["err"]:
        if line.startswith("#repo-profile"):
            own = f"pid={result['pid']}" in line.split("\t")
        elif own and re.match(r"^\d+\t\d+\t", line):
            rows.append(line.split("\t"))
    reasons = [row[6] for row in rows if row[2].endswith((".declined", ".unavailable")) and len(row) > 6 and row[6]]
    script = result["handed"] or any(row[2] == "door.runtime" for row in rows)
    return ("typescript" if script else "native"), "; ".join(reasons)


def plan_of(result):
    text = "\n".join(line for _, line in result["out"])
    try:
        plan = json.loads(text)
        graph = plan["tasks"]
        edges = {task: sorted(graph["dependencies"].get(task, [])) for task in graph["tasks"]}
        return {"selected": sorted(plan["selected"]), "tasks": graph["tasks"], "dependencies": edges, "continuous": {task: sorted(row) for task, row in graph["continuousDependencies"].items() if row}}
    except (ValueError, KeyError, TypeError):
        return None


def runs_of(result, plan):
    """🎬️ Per task the first line it printed, its cache key or the reason it has none, and what it wrote, without times."""
    tasks = {}
    for at, line in sorted(result["out"] + result["err"], key=lambda row: row[0]):
        name = next((task for task in plan["tasks"] if line.startswith(task + ": ")), None)
        if name is None:
            continue
        row = tasks.setdefault(name, {"at": at, "key": None, "note": [], "text": []})
        note = NOTE.match(line)
        if note and (key := KEY.match(note[2])):
            row["key"] = key[1]
        elif note:
            row["note"].append(note[2])
        else:
            row["text"].append(re.sub(r"\d+(?:\.\d+)?\s?(?:ms|s)\b|\b\d\d:\d\d:\d\d\b", "<time>", re.sub(r"\x1b\[[0-9;]*m", "", line[len(name) + 2:])))
    return tasks


def order_faults(tasks, plan):
    """🪜️ Tasks that began before one of their dependencies; parallel tasks may begin in any order."""
    return [f"{task} before {other}" for task, row in tasks.items() for other in plan["dependencies"].get(task, []) if other in tasks and tasks[other]["at"] > row["at"]]


def declared(root, owners, plan):
    """📤️ The existing places of all declared outputs of a plan; a placeholder or glob that cannot be named exactly refuses the sample."""
    places = set()
    for task, row in plan["tasks"].items():
        project, target = row["target"]["project"], row["target"]["target"]
        owner = owners.get(project)
        if owner is None:
            raise Refused(f"no manifest known for {project}")
        definition = json.loads((root / owner["manifest"]).read_text("utf-8")).get("targets", {}).get(target)
        if definition is None:
            raise Refused(f"{task} is not authored in {owner['manifest']}")
        for output in definition.get("outputs") or []:
            path = output.replace("{projectRoot}", owner["root"]).replace("{workspaceRoot}/", "")
            if "{" in path or "*" in path or "?" in path or path.startswith("/") or ".." in path.split("/") or os.path.normpath(path) in (".", os.path.normpath(owner["root"])):
                raise Refused(f"output {output} of {task} cannot be put aside by name")
            places.add(os.path.normpath(path))
    return sorted(place for place in places if not any(place.startswith(other + "/") for other in places))


def tree(root, places):
    """🧮️ Every file, folder and link below the places, with a digest of its content."""
    rows = {}
    for place in places:
        pending = [root / place]
        while pending:
            path = pending.pop()
            name = str(path.relative_to(root))
            if path.is_symlink():
                rows[name] = "link " + os.readlink(path)
            elif path.is_dir():
                rows[name] = "folder"
                pending += path.iterdir()
            elif path.exists():
                rows[name] = f"{path.stat().st_mode & 0o777:o} " + hashlib.sha256(path.read_bytes()).hexdigest()
    return rows


def copy(source, target):
    target.parent.mkdir(parents=True, exist_ok=True)
    if source.is_symlink():
        os.symlink(os.readlink(source), target)
    elif source.is_dir():
        shutil.copytree(source, target, symlinks=True)
    elif source.exists():
        shutil.copy2(source, target)


def discard(path):
    if path.is_dir() and not path.is_symlink():
        shutil.rmtree(path)
    elif path.is_symlink() or path.exists():
        path.unlink()


def put_back(root, aside, places, before):
    for place in places:
        if tree(root, [place]) != {name: row for name, row in before.items() if name == place or name.startswith(place + "/")}:
            discard(root / place)
            copy(aside / place, root / place)
    assert tree(root, places) == before, "the outputs are not as before; the originals are in " + str(aside)


def sources(root, owners, plan):
    folders = sorted({owners[row["target"]["project"]]["root"] for row in plan["tasks"].values()} - {"."})
    if not folders:
        return set()
    done = subprocess.run(["git", "--no-optional-locks", "status", "--porcelain", "-z", "--", *folders], cwd=root, capture_output=True)
    rows = set()
    for row in done.stdout.decode("utf-8", "replace").split("\0"):
        path = root / row[3:]
        rows.add((row, hashlib.sha256(path.read_bytes()).hexdigest() if row and path.is_file() else ""))
    return rows


def shown(value):
    return f"{value:.0f} ms" if isinstance(value, float) else str(value)


def table(rows):
    print("| | native | TypeScript | same |\n| --- | --- | --- | --- |")
    for name, left, right, same in rows:
        print(f"| {name} | {shown(left)} | {shown(right)} | {'' if same is None else 'yes' if same else '**no**'} |")


def remember(folder, name, result):
    folder.mkdir(parents=True, exist_ok=True)
    for stream in ("out", "err"):
        (folder / f"{name}.{stream}").write_text("".join(f"{at:9.0f} {line}\n" for at, line in result[stream]), "utf-8")


def sealed(root):
    """🔏️ Whether a sealed graph may exist, by the rule of the native reader (graph_generation_absent)."""
    graph = root / ".cache/b/g"
    missing = lambda path: not os.path.lexists(path)
    return not (missing(graph / "serving/current") and (missing(graph / "m") or (graph / "m/format.json").is_file() and missing(graph / "m/generations/current.json")))


def measured(options, case, folder, route):
    """📐️ One route's plan of a sample: plan, exit code, median time, the way it took, peak memory and the route."""
    bare = options["bare"] and route == "native"
    results = []
    for _ in range(options["samples"] + bare):
        if bare and sealed(options["root"]):
            raise SystemExit("a sealed graph exists: --without-graph measures only before the first seal")
        results.append(call(options["repo"], options["root"], [*case["words"], "--dry-run", *case.get("tail", [])], route, options["timeout"], bare))
        if results[-1]["handed"]:
            break
    results = results[1:] if len(results) > options["samples"] else results
    remember(folder, f"plan-{route}", results[-1])
    found, why = route_of(results[-1])
    waited = any(WAITED.search(line) for result in results for _, line in result["err"])
    way = found + (f" ({why})" if why else "") + (", waited for memory" if waited else "")
    return plan_of(results[-1]), results[-1]["code"], statistics.median(result["ms"] for result in results), way, max((result["mb"] or 0.0 for result in results)), found


def planned(options, plans):
    rows, faults = [], []
    taken = {route: plans[route][5] for route in ROUTES}
    (left, code, ms, way, mb), (right, other, more, path, megabytes) = (plans[route][:5] for route in ROUTES)
    rows += [("route taken", way, path, None), ("exit code of the plan", code, other, code == other), (f"time of the plan, median of {options['samples']}", ms, more, None), ("peak memory of the plan's largest process", *(f"{value:.0f} MB" if value else "stopped" for value in (mb, megabytes)), None)]
    if options["bare"] and taken["native"] == "native":
        faults += [f"the native plan takes {ms:.0f} ms, goal {GOAL_MS}"] * (ms >= GOAL_MS) + [f"the native plan takes {mb:.0f} MB, goal {GOAL_MB}"] * (mb >= GOAL_MB)
    count = lambda plan: "none" if plan is None else f"{len(plan['tasks'])} tasks, {sum(map(len, plan['dependencies'].values()))} edges"
    same = left is not None and left == right
    rows.append(("plan", count(left), count(right), same))
    if taken["native"] != "native":
        faults.append("the native route did not serve the plan")
    if taken["typescript"] != "typescript":
        faults.append("the TypeScript route was not taken")
    if not same:
        faults.append("the plans differ" if left and right else "a plan is missing")
    return rows, left if same else None, faults


def executed(options, case, folder, plan):
    root, owners = options["root"], options["owners"]
    places = declared(root, owners, plan)
    before, guarded = tree(root, places), sources(root, owners, plan)
    aside = folder / "aside"
    [copy(root / place, aside / place) for place in places]
    rows, faults = [], []
    try:
        for title, words, order in (("without cache", ["--skip-cache"], ROUTES), ("with cache", [], ROUTES[::-1])):
            seen = {}
            for route in order:
                if shutil.disk_usage(root).free < FLOOR:
                    raise Refused("less than 13.5 GiB free")
                result = call(options["repo"], root, [*case["words"], "--verbose", f"--parallel={SLOTS}", *words, *case.get("tail", [])], route, options["timeout"])
                remember(folder, f"{title.replace(' ', '-')}-{route}", result)
                tasks = runs_of(result, plan)
                found, why = route_of(result)
                waited = ", waited for memory" if any(WAITED.search(line) for _, line in result["err"]) else ""
                seen[route] = {"code": result["code"], "ms": result["ms"], "first": min((row["at"] for row in tasks.values()), default="none"), "tasks": tasks, "tree": tree(root, places), "route": found, "way": found + (f" ({why})" if why else "") + waited}
                put_back(root, aside, places, before)
            left, right = seen["native"], seen["typescript"]
            keys = [{task: row["key"] for task, row in side["tasks"].items()} for side in (left, right)]
            texts = [{task: sorted(row["text"]) for task, row in side["tasks"].items()} for side in (left, right)]
            replayed = [sum(any(note.startswith("replaying") for note in row["note"]) for row in side["tasks"].values()) for side in (left, right)]
            wrong = [order_faults(side["tasks"], plan) for side in (left, right)]
            rows += [
                (f"{title}: route taken", left["way"], right["way"], None),
                (f"{title}: exit code", left["code"], right["code"], left["code"] == right["code"]),
                (f"{title}: whole time", left["ms"], right["ms"], None),
                (f"{title}: until the first task", left["first"], right["first"], None),
                (f"{title}: tasks seen", len(left["tasks"]), len(right["tasks"]), set(left["tasks"]) == set(right["tasks"])),
                (f"{title}: order", *("follows the plan" if not row else "; ".join(row) for row in wrong), not any(wrong)),
                (f"{title}: outputs", f"{len(left['tree'])} entries", f"{len(right['tree'])} entries", left["tree"] == right["tree"]),
                (f"{title}: task text", *(f"{sum(map(len, text.values()))} lines" for text in texts), texts[0] == texts[1]),
            ]
            if not words:
                rows += [("with cache: keys", *(f"{sum(key is not None for key in side.values())} of {len(side)}" for side in keys), keys[0] == keys[1]), ("with cache: replayed", *replayed, None)]
            faults += [f"{title}: the {route} route was not taken" for route in ROUTES if seen[route]["route"] != route]
        after = sources(root, owners, plan)
        if changed := sorted({row for row, _ in after ^ guarded}):
            print(f"Changed below the planned projects while this ran (others work here too): {', '.join(row[3:] for row in changed[:8])}\n")
    finally:
        put_back(root, aside, places, before)
    faults += [f"{row[0]} differs" for row in rows if row[3] is False]
    return rows, faults


def main(words):
    flags = [word for word in words if word.startswith("--")]
    root, results = (Path(word).resolve() for word in words if not word.startswith("--"))
    named = dict(word[2:].split("=", 1) for word in flags if "=" in word)
    unknown = set(flags) - {"--run", "--heavy", "--rust", "--without-graph"} - {f"--{name}={value}" for name, value in named.items() if name in ("only", "samples", "timeout", "repo", "cases")}
    if unknown:
        raise SystemExit(f"unknown: {' '.join(sorted(unknown))}")
    if {"--run", "--without-graph"} <= set(flags):
        raise SystemExit("--without-graph only plans")
    if results.is_relative_to(root) or results.exists():
        raise SystemExit("the result folder must be new and outside the repository")
    cases = json.loads(Path(named.get("cases", Path(__file__).with_name("compare-routes.json"))).read_text("utf-8"))["cases"]
    owners = {row["name"]: row for row in json.loads((root / "📋️build-owners.json").read_text("utf-8"))["owners"]}
    options = {"bare": "--without-graph" in flags, "root": root, "owners": owners, "repo": named.get("repo", "repo"), "samples": int(named.get("samples", 3)), "timeout": float(named.get("timeout", 600))}
    chosen = [case for case in cases if "only" not in named or case["name"] in named["only"].split(",")]
    if options["bare"] and sealed(root):
        raise SystemExit("a sealed graph exists: --without-graph measures only before the first seal")
    failed = {}
    early = {case["name"]: measured(options, case, results / case["name"], "native") for case in chosen} if options["bare"] else {}
    print(f"# Native and TypeScript route\n\n{time.strftime('%d %b %Y %H:%M')}, load {os.getloadavg()[0]:.0f}, {shutil.disk_usage(root).free / 2**30:.1f} GiB free\n")
    for case in chosen:
        assert "--tool=semio" in case["words"], case["name"]
        folder = results / case["name"]
        print(f"## {case['name']}\n\n`repo {' '.join([*case['words'], *case.get('tail', [])])}`: {case['shows']}\n", flush=True)
        try:
            rows, plan, faults = planned(options, {route: early[case["name"]] if route == "native" and early else measured(options, case, folder, route) for route in ROUTES})
            wanted = "--run" in flags and case.get("run") and all(kind not in case or f"--{kind}" in flags for kind in ("heavy", "rust"))
            if wanted and plan and not faults:
                more, wrong = executed(options, case, folder, plan)
                rows, faults = rows + more, faults + wrong
            table(rows)
            print("" if wanted and plan else "\nOnly planned.")
        except Refused as refusal:
            faults = [f"not run: {refusal}"]
            print(f"Not run: {refusal}")
        failed |= {case["name"]: faults} if faults else {}
        print(flush=True)
    print(f"## Result\n\n{len(chosen) - len(failed)} of {len(chosen)} samples agree.\n")
    [print(f"- {name}: {'; '.join(faults)}") for name, faults in failed.items()]
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
