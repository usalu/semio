#!/usr/bin/env python3
"""🏃️ Runs the selected test files on the copies, four processes at a time, resumably: see `suites.sh`."""
import json, os, re, signal, subprocess, sys, time, xml.etree.ElementTree as XML
from concurrent.futures import ThreadPoolExecutor, FIRST_COMPLETED, wait
from pathlib import Path

WORK = Path(os.environ.get("REHEARSAL", "/private/tmp/claude-501/s/646697236898/scratchpad/rehearsal"))
RESULTS = WORK / "results"
NAMED = ["🧪️folder-read-back", "🧪️folder-archive-persistence", "🧪️folder-archive-restore", "💾️folder-write-acknowledgment", "👀️folder-watch", "🎚️config-facet-fold",
         "🧪️attached-document-replacement", "🧾️app-channel-codec", "🧪️tests/📬️document-observer", "🗃️catalog-recorder", "📂️picked-file-opening", "🛬️picked-files",
         "💾️natural-scope", "📚️worker-law-suites", "document-load-effects", "document-load-wiring", "🧪️diff-only-law", "🏪️store/👷️worker/🟦️.ts"]
DEPTH = int(os.environ.get("DEPTH", "2"))
LIMIT = 75
WORKERS = int(os.environ.get("WORKERS", "4"))
FREE_MEMORY = int(os.environ.get("FREE_MEMORY", "0"))


def roomy():
    """🧠️ Whether the share of free memory still allows another test process."""
    if not FREE_MEMORY:
        return True
    found = re.search(r"percentage:\s*(\d+)", subprocess.run(["memory_pressure", "-Q"], capture_output=True, text=True).stdout)
    return found is None or int(found.group(1)) >= FREE_MEMORY


def config_lists():
    """📋️ Which vitest config (and switch) lists which test file."""
    configs = dict(line.split(" ", 1) for line in (WORK / "vl/configs").read_text().splitlines())
    listed = {}
    first = {"21": 0, "17": 1}
    order = lambda p: (first.get(p.name.split(".")[0], 2), int(p.name.split(".")[0]) if p.name.split(".")[0].isdigit() else 0)
    for output in sorted((p for p in (WORK / "vl").iterdir() if p.name.split(".")[0].isdigit()), key=order):
        number, _, variant = output.name.partition(".")
        if number not in configs:
            continue
        for line in output.read_text(errors="replace").splitlines():
            path = re.sub(r"^\[[^\]]*\]\s*", "", line.strip())
            if path.endswith((".ts", ".tsx")):
                listed.setdefault(path, (configs[number], variant))
    return listed


def selection():
    discovery = json.loads((WORK / "discovery.json").read_text())
    chosen = {path: entry["depth"] for path, entry in discovery["tests"].items() if entry["depth"] <= DEPTH}
    folders = {os.path.dirname(c) for c in discovery["changed"] if "/🧫️fixtures" not in c}
    for path, entry in discovery["tests"].items():
        if any(path.startswith(folder + "/") for folder in folders):
            chosen.setdefault(path, entry["depth"])
    for side in ("all", "base"):
        for top in ("🧰️framework", "✏️s", "🌎️hub", "🧪️tests"):
            for folder, directories, names in os.walk(WORK / side / top):
                directories[:] = [d for d in directories if d not in ("node_modules", "dist", "target")]
                for name in names:
                    relative = os.path.relpath(os.path.join(folder, name), WORK / side)
                    if name.endswith((".ts", ".tsx")) and any(n in relative for n in NAMED) and "🧫️fixtures" not in relative:
                        chosen.setdefault(relative, 0)
    return chosen


def kind(path, text, listed):
    if path in listed:
        return ("vitest",) + listed[path]
    calls = re.search(r"(?m)^\s*(?:test|it|describe)(?:\.\w+)*\s*(?:\(|\.each)", text)
    if ".test." in path or "bun:test" in text or (calls and re.search(r"from [\"'](?:vitest|node:test)[\"']", text)):
        return ("bun",)
    if re.search(r"export (?:async )?function register\w+", text):
        return ("register",)
    return ("bun",) if calls else ("none",)


def environment(side):
    env = dict(os.environ)
    env.update(PATH=f"{WORK}/shim:{env['PATH']}", TMPDIR=f"{WORK}/tmp", SEMIO_MACHINE_STATE_DIRECTORY=f"{WORK}/state", SEMIO_OFFLOAD="never",
               SEMIO_REPO_SELF_REINSTALL="off", SEMIO_LANGUAGE="en", LC_ALL="en_US.UTF-8")
    root = str(WORK / side)
    env["SEMIO_VITEST_POLICY"] = json.dumps({"version": 1, "cwd": root, "toolPath": f"{root}/node_modules/vitest/vitest.mjs", "runtime": "node", "coverageRuntime": "node",
                                             "cacheRoot": f"{WORK}/vitest-cache/{side}", "coverageDirectory": f"{WORK}/vitest-coverage/{side}", "budgetMs": 45000, "maxWorkers": 1})
    return env


def execute(command, root, env, limit, log):
    with open(log, "wb") as out:
        process = subprocess.Popen(command, cwd=root, env=env, stdout=out, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, start_new_session=True)
        try:
            return process.wait(limit)
        except subprocess.TimeoutExpired:
            return "timeout"
        finally:
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except (ProcessLookupError, PermissionError):
                pass


def cases_of_junit(report, root):
    cases = {}
    for case in XML.parse(report).iter("testcase"):
        name = f"{case.get('classname', '')} > {case.get('name')}"
        status = "fail" if case.find("failure") is not None or case.find("error") is not None else "skip" if case.find("skipped") is not None else "pass"
        while name in cases:
            name += " #"
        cases[name] = status
    return cases


def run(side, path, how, limit):
    result = attempt(side, path, how, limit)
    text = (WORK / side / path).read_text(errors="replace")
    if how == ("bun",) and status(result) != "pass" and re.search(r"from [\"']vitest[\"']", text):
        (WORK / side / "rehearsal.vitest.config.mts").write_text((Path(__file__).parent / "fallback.vitest.mts").read_text())
        other = attempt(side, path, ("vitest", "rehearsal.vitest.config.mts", "fallback"), limit)
        score = lambda r: (status(r) == "pass", list(r["cases"].values()).count("pass"))
        if score(other) > score(result):
            result = other
        key = f"{hash_of(path):x}"
        (RESULTS / side / f"{key}.json").write_text(json.dumps(result, ensure_ascii=False))
    return result


def attempt(side, path, how, limit):
    root = WORK / side
    key = f"{hash_of(path):x}" + ("-v" if how[-1] == "fallback" else "")
    folder = RESULTS / side
    folder.mkdir(parents=True, exist_ok=True)
    report, log = folder / f"{key}.report", folder / f"{key}.log"
    report.unlink(missing_ok=True)
    env = environment(side)
    env["REHEARSAL_ONLY"] = path
    if how[0] == "vitest":
        config, variant = how[1], how[2]
        env["SEMIO_TEST_LEVEL"] = "exhaustive"
        if variant.startswith("SEMIO_"):
            env[variant] = "1"
        command = ["node", "node_modules/vitest/vitest.mjs", "run", "--config", config, "--configLoader", "native", "--maxWorkers=1", "--testTimeout=45000",
                   "--hookTimeout=45000", "--reporter=default", "--reporter=json", f"--outputFile.json={report}", path]
    else:
        command = [BUN, "test", "--reporter=junit", f"--reporter-outfile={report}", "./" + path]
    started = time.time()
    code = execute(command, root, env, limit, log)
    cases, files = {}, []
    try:
        if how[0] == "vitest":
            data = json.loads(report.read_text())
            for suite in data["testResults"]:
                files.append(os.path.relpath(suite["name"], root))
                for assertion in suite["assertionResults"]:
                    name = f"{os.path.relpath(suite['name'], root)} > {assertion['fullName']}"
                    while name in cases:
                        name += " #"
                    cases[name] = {"passed": "pass", "failed": "fail"}.get(assertion["status"], "skip")
                if suite["status"] == "failed" and not suite["assertionResults"]:
                    cases[f"{os.path.relpath(suite['name'], root)} > <file did not load>"] = "fail"
        else:
            cases = cases_of_junit(report, root)
    except (OSError, ValueError, XML.ParseError):
        pass
    text = log.read_text(errors="replace")
    loaded_error = code not in (0, "timeout") and "fail" not in cases.values()
    result = {"path": path, "how": how, "code": code, "seconds": round(time.time() - started, 1), "cases": cases, "log": str(log),
              "error": text[-2500:] if code != 0 or not cases else "", "loadError": loaded_error}
    (folder / f"{key}.json").write_text(json.dumps(result, ensure_ascii=False))
    return result


def hash_of(path):
    import hashlib
    return int(hashlib.sha1(path.encode()).hexdigest()[:14], 16)


def done(side):
    folder = RESULTS / side
    return {r["path"]: r for r in (json.loads(p.read_text()) for p in folder.glob("*.json") if not p.stem.endswith("-v"))} if folder.is_dir() else {}


def status(result):
    if result["code"] == "timeout":
        return "timeout"
    values = list(result["cases"].values())
    if "fail" in values or result["code"] != 0:
        return "fail"
    return "pass" if "pass" in values else "not-run"


def plan(side):
    listed = config_lists()
    chosen = selection()
    jobs, idle = [], {}
    other = done("all") if side == "base" else {}
    changed = set(json.loads((WORK / "discovery.json").read_text())["changed"])
    direct = {p for p, e in json.loads((WORK / "discovery.json").read_text())["tests"].items() if e["depth"] == 1}
    for path in sorted(chosen, key=lambda p: (chosen[p], p)):
        file = WORK / side / path
        if not file.is_file():
            continue
        how = kind(path, file.read_text(errors="replace"), listed)
        if how[0] in ("register", "none"):
            idle[path] = how[0]
            continue
        if side == "base" and not os.environ.get("BASE_ALL"):
            before = other.get(path)
            if not (before is None or status(before) != "pass" or path in direct or path in changed or chosen[path] == 0):
                continue
        jobs.append((path, how))
    return jobs, idle


def main():
    side, budget = sys.argv[1], float(sys.argv[2])
    limit = float(os.environ.get("LIMIT", LIMIT))
    jobs, idle = plan(side)
    finished = done(side)
    waiting = [j for j in jobs if j[0] not in finished]
    print(f"{side}: {len(jobs)} files, {len(finished)} done, {len(waiting)} waiting, {len(idle)} not runnable alone")
    if os.environ.get("DRY"):
        return
    end = time.time() + budget
    with ThreadPoolExecutor(WORKERS) as pool:
        running = set()
        while waiting or running:
            while waiting and len(running) < WORKERS and time.time() < end and roomy():
                path, how = waiting.pop(0)
                running.add(pool.submit(run, side, path, how, limit))
            if not running:
                if waiting and time.time() < end:
                    time.sleep(3)
                    continue
                break
            complete, running = wait(running, return_when=FIRST_COMPLETED)
            for future in complete:
                future.result()
    counts = {}
    for result in done(side).values():
        counts[status(result)] = counts.get(status(result), 0) + 1
    print(f"{side}: {counts}; {len(waiting)} still waiting")


BUN = str(Path.home() / "Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun")
if __name__ == "__main__":
    main()
