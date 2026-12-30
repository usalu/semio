#!/usr/bin/env python3
"""🦀️ Runs `check` and `test` of one small crate through the installed `repo` from the sealed graph: plan, first run, run from the cache, the same where no process may be started.

python3 -I crate-from-start-to-finish.py <repository> <new result folder outside it> [--crate=semio-framework-hash] [--targets=check,test] [--plan] [--repo=<program>] [--timeout=<seconds>]

It compiles one crate, so it needs the build slot. --plan only plans. A run that hands over to TypeScript is stopped at once.
@see ./crate-from-start-to-finish.test.py @see ./compare-routes.py"""
import importlib.util, json, re, shutil, statistics, subprocess, sys, threading, time
from pathlib import Path

SHARED = importlib.util.spec_from_file_location("routes", Path(__file__).with_name("compare-routes.py"))
routes = importlib.util.module_from_spec(SHARED)
SHARED.loader.exec_module(routes)

BAN = ["/usr/bin/sandbox-exec", "-p", "(version 1)(allow default)(deny process-fork)"]
OVER = re.compile(r"takes over|continues with the TypeScript reader")
KERNEL = "🏗️build/📜️script.ts"
KEY = re.compile(r"(?:^|(\S+): )\[semio\] cache key ([0-9a-f]{64})$")
END = re.compile(r"^\[semio\] (\S+) (\S+) \(\d+/\d+\)$")


def family(pid):
    """👪️ The living descendants of a process as pid to command, and the memory of all of them with it in MB."""
    rows = {}
    for line in subprocess.run(["ps", "-axo", "pid=,ppid=,rss=,command="], capture_output=True).stdout.decode("utf-8", "replace").splitlines():
        own, parent, size, words = (line.split(None, 3) + [""])[:4]
        rows[int(own)] = (int(parent), int(size), words)
    found, pending = {}, [pid]
    while pending:
        above = pending.pop()
        for own, (parent, _, words) in rows.items():
            if parent == above and own not in found:
                found[own] = words
                pending.append(own)
    return found, sum(rows[own][1] for own in (pid, *found) if own in rows) / 1024


def call(options, words, profile=False, banned=False):
    """▶️ One command: exit code, time, peak memory of all its processes, how many processes it was seen to start, its lines and whether TypeScript took over."""
    env = {name: value for name, value in routes.environment("native").items() if profile or name != "SEMIO_REPO_PROFILE"}
    begin = time.monotonic()
    child = subprocess.Popen([*(BAN if banned else []), options["repo"], *words], cwd=options["root"], env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE, start_new_session=True)
    lines, over, seen, most = [], threading.Event(), {}, 0.0

    def read(name, pipe):
        for raw in pipe:
            line = raw.decode("utf-8", "replace").rstrip("\n")
            lines.append(((time.monotonic() - begin) * 1000, name, line))
            if OVER.search(line):
                over.set()

    readers = [threading.Thread(target=read, args=row, daemon=True) for row in (("out", child.stdout), ("err", child.stderr))]
    [reader.start() for reader in readers]
    ended, looked = None, 0.0
    try:
        while not (ended := routes.peak(child)):
            if over.is_set() or time.monotonic() - begin > options["timeout"]:
                break
            if not banned and time.monotonic() - looked > 0.25:
                looked = time.monotonic()
                now, size = family(child.pid)
                seen, most = seen | now, max(most, size)
                if any(KERNEL in words for words in now.values()):
                    over.set()
            time.sleep(0.002)
        code = child.returncode if ended else routes.stop(child)
    except KeyboardInterrupt:
        routes.stop(child)
        raise
    whole = (time.monotonic() - begin) * 1000
    [reader.join(5) for reader in readers]
    return {"code": code, "ms": whole, "mb": max(most, ended or 0.0), "seen": len(seen), "lines": lines, "over": over.is_set(), "late": not ended and not over.is_set()}


def told(result, target):
    """🗣️ What a run said about its tasks: the end and the cache key of each, and the text without the engine's own lines."""
    ends, keys, text = {}, {}, []
    for _, _, line in result["lines"]:
        if row := END.match(line):
            ends[row[2]] = row[1]
        elif row := KEY.search(line):
            keys[row[1] or target] = row[2]
        elif "[semio]" not in line:
            text.append(line)
    return ends, keys, sorted(text)


def why(result):
    if result["late"]:
        return "it reached the time limit"
    said = [line for _, name, line in result["lines"] if name == "err" and line and not re.match(r"^(#|\d+\t)", line)]
    return " / ".join([line for line in said if OVER.search(line)] or said[-3:])[:600] or f"exit code {result['code']}, no message"


def planned(options, target, keep):
    """🗓️ The plan of one target, warm: the faults and the plan."""
    results = [call(options, ["run", target, "--tool=semio", "--dry-run"], profile=True) for _ in range(4)]
    keep("plan", results[-1])
    last = results[-1]
    lines = [line for _, _, line in last["lines"]]
    notes = [line for line in lines if line.lower().startswith("graph:")]
    plan = routes.plan_of({"out": [(at, line) for at, name, line in last["lines"] if name == "out"]})
    if last["over"] or last["code"] or plan is None:
        return [f"no native plan: {why(last)}"], None
    ms, mb = statistics.median(row["ms"] for row in results[1:]), max(row["mb"] for row in results)
    print(f"| plan, warm, median of 3 | {ms:.0f} ms | {mb:.0f} MB | {len(plan['tasks'])} tasks |")
    [print(f"| | | | {note} |") for note in notes]
    faults = [f"the plan takes {ms:.0f} ms, goal {routes.GOAL_MS}"] * (ms >= routes.GOAL_MS) + [f"the plan takes {mb:.0f} MB, goal {routes.GOAL_MB}"] * (mb >= routes.GOAL_MB)
    return faults + ([] if notes else ["the plan did not come from a sealed graph, so nothing was run"]), plan if notes else None


def finished(options, target, keep):
    """🏁️ First run, run from the cache, the same without any new process, and the control that the ban really stops an executing run."""
    def run(name, *flags, banned=False):
        if shutil.disk_usage(options["root"]).free < routes.FLOOR:
            raise SystemExit("less than 13.5 GiB free")
        result = call(options, ["run", target, "--tool=semio", "--verbose", *flags], banned=banned)
        keep(name, result)
        ends, keys, text = told(result, target)
        started = "none possible" if banned else f"at least {result['seen']} processes"
        print(f"| {name} | {result['ms']:.0f} ms | {result['mb']:.0f} MB | exit {result['code']}, {ends.get(target, 'no end seen')}, {started} |", flush=True)
        return result, ends, keys, text

    first, ends, keys, text = run("first run")
    if first["over"] or first["code"]:
        return ["TypeScript took over: " * first["over"] + "the first run failed: " * (not first["over"]) + why(first)]
    faults = []
    if ends.get(target) != "executed":
        print("| | | | the store held this result already; the next row executes it |")
        forced, forced_ends, _, _ = run("run without the cache", "--skip-cache")
        if forced["over"] or forced["code"] or forced_ends.get(target) != "executed":
            return [f"the run without the cache failed: {why(forced)}"]
    if target not in keys:
        return ["the first run named no cache key, so its result is not stored"]
    for name, banned in (("run from the cache", False), *((("the same, no process allowed", True),) if options["ban"] else ())):
        result, ends, again, same = run(name, banned=banned)
        if again.get(target, keys[target]) != keys[target]:
            faults.append(f"{name}: another cache key; an input changed meanwhile, or the key is not stable")
        elif result["over"] or result["code"]:
            faults.append(f"{name}: failed: {why(result)}")
        elif wrong := sorted(task for task in keys if ends.get(task) != "restored"):
            faults.append(f"{name}: not from the cache: {', '.join(wrong)}")
        elif same != text:
            faults.append(f"{name}: the replayed text differs")
    if options["ban"]:
        control = run("control: executing, no process allowed", "--skip-cache", banned=True)[0]
        faults += ["the control succeeded: the ban proves nothing"] * (control["code"] == 0)
    else:
        faults.append("no proof without processes: it needs sandbox-exec of macOS")
    return faults


def main(words):
    flags = dict((word[2:].split("=", 1) + [""])[:2] for word in words if word.startswith("--"))
    if unknown := set(flags) - {"crate", "targets", "plan", "repo", "timeout"}:
        raise SystemExit(f"unknown: {' '.join(sorted(unknown))}")
    root, results = (Path(word).resolve() for word in words if not word.startswith("--"))
    if results.is_relative_to(root) or results.exists():
        raise SystemExit("the result folder must be new and outside the repository")
    options = {"root": root, "repo": flags.get("repo", "repo"), "timeout": float(flags.get("timeout", 1800)), "ban": Path(BAN[0]).exists()}
    shared, private = routes.sealed(root), (root / ".cache/b/g/native/generations").is_dir()
    print(f"# One crate from start to finish\n\n{time.strftime('%d %b %Y %H:%M')}, {shutil.disk_usage(root).free / 2**30:.1f} GiB free, shared graph: {'yes' if shared else 'no'}, private native graph: {'yes' if private else 'no'}\n", flush=True)
    if not shared and not private:
        raise SystemExit("no sealed graph: seal one first")
    failed = {}
    for verb in flags.get("targets", "check,test").split(","):
        target = f"{flags.get('crate', 'semio-framework-hash')}:{verb}"
        folder = results / verb
        folder.mkdir(parents=True)
        keep = lambda name, result: (folder / f"{re.sub('[^a-z]+', '-', name)}.txt").write_text("".join(f"{at:9.0f} {stream} {line}\n" for at, stream, line in result["lines"]), "utf-8")
        print(f"## {target}\n\n| | time | memory, all processes | |\n| --- | --- | --- | --- |", flush=True)
        faults, plan = planned(options, target, keep)
        if plan and "plan" not in flags:
            faults += finished(options, target, keep)
        failed |= {target: faults} if faults else {}
        print()
    print("## Result\n\n" + ("\n".join(f"- {target}: {fault}" for target, faults in failed.items() for fault in faults) or ("Planned only, no fault." if "plan" in flags else "All held.")))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
