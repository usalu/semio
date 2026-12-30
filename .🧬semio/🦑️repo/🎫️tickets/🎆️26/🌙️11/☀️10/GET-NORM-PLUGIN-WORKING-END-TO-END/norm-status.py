"""📊️ Writes norm-status-<date>.md, one row per norm, from files only: run logs, run records, sources, registry and fixtures. Runs no test and no build.
usage: python3 -I -B norm-status.py"""
import collections, datetime, glob, json, pathlib, re, subprocess

TICKET = pathlib.Path(__file__).resolve().parent
ROOT = next(p for p in TICKET.parents if (p / "CLAUDE.md").is_file())
PLUGIN = ROOT / "✏️s/🔌️plugins/📕️norm"
GENERATED = TICKET / "🗑️generated"
NORMS = "en1990 en1991 en1992 en1993 en1994 en1995 en1996 en1997 en1998 en1999 din4108 din16798 din18599 iso16757 vdi3805".split()
STALE, PROVEN, FAILING = "not run since the last change", "proven", "**failing**"
IGNORED_FOLDERS = {"__pycache__", "node_modules", "target", "dist"}
PACK_TEST = re.compile(r"^test \S*(every_pack_and_json_twin_equals|snapshot_asset_is_the_pack_print|committed_dsl_pack_assets)\S* \.\.\. (ok|FAILED)", re.M)


def clock(stamp):
    """🕰️ Local time of a time stamp, with the day when it is not today."""
    moment = datetime.datetime.fromtimestamp(stamp)
    return moment.strftime("%H:%M" if moment.date() == datetime.date.today() else "%d.%m. %H:%M")


def files(folder):
    """📁️ Source files of a folder, without documents and caches."""
    for path in folder.rglob("*"):
        if path.is_file() and path.suffix != ".md" and path.name != ".DS_Store" and not IGNORED_FOLDERS & set(path.parts):
            yield path


def newest(paths):
    """⏱️ Latest modification among files and the file that has it."""
    return max(((p.stat().st_mtime, p) for p in paths), default=(0.0, None))


def compiled(path):
    """🦀️ Whether a Rust run reads the file."""
    return path.suffix not in (".py", ".feature", ".ts", ".tsx")


def shared_files():
    """🧩️ Norm plugin files that every norm builds on."""
    for child in PLUGIN.iterdir():
        if child.name == "🗿️artifacts" or child.name in IGNORED_FOLDERS:
            continue
        if child.is_dir():
            yield from files(child)
        elif child.suffix in (".rs", ".toml"):
            yield child


def run_logs(norm, mode):
    """🗂️ Logs of one norm and mode, oldest start first."""
    name = re.compile(rf"^(stopped-)?{norm}-(test-)?{mode}(-stopped)?(-\d+)?\.txt$")
    return sorted((p for p in GENERATED.glob("*.txt") if name.match(p.name)), key=lambda p: p.stat().st_birthtime)


def evaluate_log(path):
    """🧮️ Counts of one log as norm-run-report.sh takes them, its exit code and the pack test verdicts."""
    report = subprocess.run(["sh", str(TICKET / "norm-run-report.sh"), str(path)], capture_output=True, text=True, errors="replace").stdout
    counts = re.search(r"^counted (\d+) pass (\d+) fail (\d+) ignored (\d+)", report, re.M)
    ended = re.search(r"ended with exit code (\d+)", report.split("\n", 1)[0])
    text = path.read_text(encoding="utf-8", errors="replace").replace("\r", "\n")
    code = int(ended.group(1)) if ended else None
    return {
        "log": path.name,
        "start": path.stat().st_birthtime,
        "exit": code,
        "stopped": "stopped" in path.name or code in (130, 137, 143),
        "counted": [int(v) for v in counts.groups()] if counts else [0, 0, 0, 0],
        "unaccounted": "WARNING" in report,
        "broken": bool(re.search(r"^error(\[|: could not)", text, re.M)),
        "packs": [verdict for _, verdict in PACK_TEST.findall(text)],
    }


def run_cell(runs, changed):
    """🏃️ State of the latest run that was not stopped, with its numbers."""
    complete = [r for r in runs if not r["stopped"] and r["exit"] is not None]
    later = f"; {len(runs) - runs.index(complete[-1]) - 1} later run(s) stopped or unfinished" if complete and runs[-1] is not complete[-1] else ""
    if not complete:
        return STALE, f"{STALE}<br>no finished run" + (f"; latest `{runs[-1]['log']}` stopped or unfinished" if runs else "")
    run = complete[-1]
    counted, passed, failed, ignored = run["counted"]
    good = run["exit"] == 0 and counted > 0 and not failed and not run["unaccounted"]
    state = STALE if run["start"] < changed else PROVEN if good else FAILING
    numbers = f"counted {counted}, passed {passed}, failed {failed}, ignored {ignored}, exit {run['exit']}"
    warning = (", tests without a verdict" if run["unaccounted"] else "") + (", compile errors in the log" if run["broken"] else "")
    return state, f"{state}<br>{numbers}{warning}<br>`{run['log']}` {clock(run['start'])}{later}"


def golden_cell(norm, folder, runs):
    """🏅️ Committed pack, DSL and scene files against the last golden run; proven needs a passed pack test for the packs and a passed small run for the scene fixtures."""
    packs = list(folder.rglob("*.pack.semio"))
    scene = [p for p in files(folder) if "🎬️scene" in p.parts and "🧫️fixtures" in p.parts]
    inputs = packs + [p for p in folder.rglob("*.dsl.semio")] + scene
    changed = newest(inputs)[0]
    older = sum(1 for p in packs if (p.parent / "🗣️.dsl.semio").is_file() and (p.parent / "🗣️.dsl.semio").stat().st_mtime > p.stat().st_mtime)
    tested = [r for r in runs if r["packs"] and not r["stopped"]]
    state = STALE
    packed = tested and tested[-1]["start"] >= changed
    small = [r for r in (evaluate_log(p) for p in run_logs(norm, "small")) if not r["stopped"] and r["exit"] is not None]
    scened = not scene or (small and small[-1]["start"] >= newest(scene)[0] and small[-1]["exit"] == 0 and small[-1]["counted"][0] > 0)
    if packed and "FAILED" in tested[-1]["packs"]:
        state = FAILING
    elif packed and packs and scened:
        state = PROVEN
    golden = run_logs(norm, "golden") + run_logs(norm, "test-golden")
    last = max(golden, key=lambda p: p.stat().st_birthtime, default=None)
    if last:
        result = evaluate_log(last)
        since = sum(1 for p in packs + scene if p.stat().st_mtime > result["start"])
        golden_text = f"last golden `{last.name}` {clock(result['start'])} (passed {result['counted'][1]} of {result['counted'][0]}, exit {result['exit']}), {since} of {len(packs) + len(scene)} files changed after it"
    else:
        golden_text = "no golden run log"
    verdicts = tested[-1]["packs"] if tested else []
    test_text = f"pack test {verdicts.count('ok')} ok, {verdicts.count('FAILED')} failed in `{tested[-1]['log']}`" if tested else "no pack test verdict"
    return state, f"{state}<br>{len(packs)} packs, {len(scene)} scene fixtures, newest {clock(changed)}, {older} DSL newer than its pack<br>{golden_text}<br>{test_text}"


def feature_runs():
    """🥒️ Real (not dry) `repo test-file` runs that name a Norm feature file, from the run records."""
    found = []
    for record in glob.glob(str(ROOT / ".cache/f/runs/*/run.json")):
        try:
            data = json.loads(pathlib.Path(record).read_text(encoding="utf-8"))
        except (OSError, ValueError):
            continue
        command = data.get("command", "")
        if " test-file " not in command or "--dry-run" in command or data.get("exitCode") is None:
            continue
        log = pathlib.Path(record).parent / "output.log"
        text = command + "\n" + (log.read_text(encoding="utf-8", errors="replace") if log.is_file() else "")
        named = set(re.findall(r"📕️norm/🗿️artifacts/[^/\n]*?(en199\d|din\d+|iso16757|vdi3805)/[^\n\"']*?🧪️tests/([^/\n\"']+)/🥒️\.feature", text))
        if named:
            found.append((data["startedAtMs"] / 1000, data["exitCode"], data["id"], named))
    return sorted(found)


def suite_state(norm, suites, runs, changed):
    """🚥️ State of a set of suites from the latest recorded run of each."""
    latest = {}
    for start, code, identifier, named in runs:
        for owner, suite in named:
            if owner == norm and suite in suites:
                latest[suite] = (start, code, identifier)
    current = {s: r for s, r in latest.items() if r[0] >= changed}
    if any(r[1] for r in current.values()):
        return FAILING, latest
    return (PROVEN if suites and len(current) == len(suites) else STALE), latest


def record_text(suites, latest):
    """🧾️ Which runs are on record for a set of suites."""
    if not latest:
        return "no Rust-side run on record"
    start, code, identifier = max(latest.values())
    return f"{len(latest)} of {len(suites)} on record, latest `{identifier}` {clock(start)} exit {code}"


def outcome_counts(path):
    """🚦️ Outcome table rows by pinned status."""
    rows = [[c.strip() for c in line.strip().strip("|").split("|")] for line in path.read_text(encoding="utf-8").split("\n") if line.strip().startswith("|")]
    header = next(r for r in rows if "status" in r and "check" in r)
    return collections.Counter(r[header.index("status")] for r in rows[rows.index(header) + 1 :] if len(r) == len(header))


def registry_norm(row):
    """📇️ The norm a registry row belongs to."""
    code = row["code"].lower().replace(" v ", " ").replace(" spec ", " ").replace(" ts ", " ")
    match = re.search(r"(en|din|iso|vdi)\D*?(\d{4,5})", code)
    return next((n for n in NORMS if match and n.endswith(match.group(2))), row["code"])


def confirmations():
    """✅️ Open confirmations, confirmed sides and assumptions per norm."""
    registry = json.loads(next(PLUGIN.glob("⚖️compliance/📜️annex-and-tables/🔖️ndp/🔣️.json")).read_text(encoding="utf-8"))["entries"]
    out = collections.defaultdict(collections.Counter)
    for row in registry:
        counts = out[registry_norm(row)]
        sides = [row.get("annexStatus", {}).get(side, {}).get("status", row.get("status")) for side in ("en", "naDe")]
        counts["rows"] += 1
        if row.get("source", {}).get("basis") == "ownAssumption":
            counts["assumptions"] += 1
        elif sides == ["verified", "verified"]:
            counts["confirmed"] += 1
        else:
            counts["open"] += 1
            counts["partly"] += "verified" in sides
    return out


def route_cell(norm, table, routes, changed):
    """🛣️ Pinned expectation of the hosted acceptance and the latest hosted log that judges the norm."""
    row = next((r for r in table if r["id"] == norm), None)
    pinned = f"pins {row['infer']['status']}" if row else "**no feature row**"
    listed = "" if any(r["id"] == norm for r in routes) else ", **no route**"
    state, judged = STALE, "no hosted run on record"
    for log in sorted(GENERATED.glob("hostedA-run*.log"), key=lambda p: p.stat().st_birthtime):
        verdicts = [line for line in log.read_text(encoding="utf-8", errors="replace").split("\n") if re.search(rf"(✓|✗|\(pass\)|\(fail\)).*\b{norm}\b", line)]
        if verdicts:
            failed = any("✗" in line or "(fail)" in line for line in verdicts)
            state = STALE if log.stat().st_birthtime < changed else FAILING if failed else PROVEN
            judged = f"`{log.name}` {clock(log.stat().st_birthtime)}"
    return state, f"{state}<br>{pinned}{listed}; {judged}"


def main():
    """📝️ Collects every column and writes the table."""
    shared = list(shared_files())
    shared_rust = newest(p for p in shared if compiled(p))
    shared_all = newest(shared)
    routes_folder = PLUGIN / "🧪️tests/🛣️browser-routes/🧫️fixtures"
    table = json.loads((routes_folder / "🔣️features.json").read_text(encoding="utf-8"))["rows"]
    routes = json.loads((routes_folder / "🔣️.json").read_text(encoding="utf-8"))["routes"]
    runs, open_rows = feature_runs(), confirmations()
    lines, states = [], collections.defaultdict(collections.Counter)
    for norm in NORMS:
        folder = next(p for p in (PLUGIN / "🗿️artifacts").iterdir() if p.name.endswith(norm))
        sources = list(files(folder))
        own = newest(sources)
        rust = max(newest(p for p in sources if compiled(p))[0], shared_rust[0])
        everything = max(own[0], shared_all[0])
        small, large = ([evaluate_log(p) for p in run_logs(norm, mode)] for mode in ("small", "large"))
        cells = {"small": run_cell(small, rust), "large": run_cell(large, rust)}
        cells["golden"] = golden_cell(norm, folder, sorted(small + large + [evaluate_log(p) for p in run_logs(norm, "golden")], key=lambda r: r["start"]))
        features = sorted(folder.glob("🏅️standards/*/🪆️subsets/*/🧪️tests/*/🥒️.feature"))
        suites = {p.parent.name for p in features}
        state, latest = suite_state(norm, suites, runs, everything)
        hosts = sum((p.parent / "🦀️.rs").is_file() for p in features)
        cells["features"] = state, f"{state}<br>{len(suites)} suites, {hosts} with a Rust host; {record_text(suites, latest)}"
        outcome = [p for p in features if "check-outcome" in p.parent.name]
        if outcome:
            names = {outcome[0].parent.name}
            state, latest = suite_state(norm, names, runs, everything)
            counts = outcome_counts(outcome[0])
            cells["outcomes"] = state, f"{state}<br>{sum(counts.values())} rows ({', '.join(f'{v} {k}' for k, v in counts.most_common())}); {record_text(names, latest)}"
        else:
            cells["outcomes"] = STALE, "**no outcome suite**"
        readme = folder / "README.md"
        cells["readme"] = ("present", f"present, {clock(readme.stat().st_mtime)}" + (", older than the last change" if readme.stat().st_mtime < own[0] else "")) if readme.is_file() else ("missing", "**missing**")
        cells["route"] = route_cell(norm, table, routes, everything)
        counts = open_rows[norm]
        cells["confirmations"] = "count", f"{counts['open']} open ({counts['partly']} of them confirmed on one side), {counts['confirmed']} confirmed, {counts['assumptions']} own assumptions, {counts['rows']} rows"
        for key, (state, _) in cells.items():
            states[key][state] += 1
        changed = f"{clock(own[0])} `{own[1].parent.name}/{own[1].name}`"
        lines.append("| " + " | ".join([norm, changed] + [cells[k][1] for k in ("small", "large", "golden", "features", "outcomes", "readme", "route", "confirmations")]) + " |")
    now = datetime.datetime.now()
    unknown = {n: c["rows"] for n, c in open_rows.items() if n not in NORMS}
    summary = [f"| {label} | {states[key][PROVEN]} | {states[key][STALE]} | {states[key][FAILING]} |" for key, label in (("small", "small run"), ("large", "large run"), ("golden", "golden state"), ("features", "feature suites"), ("outcomes", "outcome rows"), ("route", "hosted route"))]
    out = [
        f"# Norm status, {now:%d %B %Y, %H:%M}",
        "",
        f"Generated by `python3 -I -B norm-status.py` (this folder). Do not edit by hand; run it again. It reads run logs in `🗑️generated`, run records in `.cache/f/runs`, source files, the registry and the acceptance fixtures. It runs no test and no build, so run it before the generated folder is deleted.",
        "",
        "## States",
        "",
        f"- **{PROVEN}**: the latest finished run on record passed and started after the last change of what it reads.",
        f"- **{STALE}**: something it reads is newer than the run, or there is no finished run. A stopped run (exit 130, 137, 143) proves nothing and is not shown as the last run.",
        f"- **failing**: the latest finished run after the last change did not pass.",
        "",
        "## What \"last change\" means",
        "",
        f"- File modification times, so a file rewritten with the same content counts as changed. Run start is the creation time of its log.",
        f"- The column shows the newest file of the norm's own artifact folder (documents excluded). A README is compared with that time only.",
        "- Golden state is proven when the latest pack test passed after the last change of the pack, DSL and scene files and, where there are scene fixtures, the latest finished small run passed after their last change.",
        "- A hosted route is judged from `🗑️generated/hostedA-run*.log`. No such log exists yet, so the line format the script looks for is untested.",
        f"- Runs also depend on shared norm files. Newest shared Rust input: {clock(shared_rust[0])} `{shared_rust[1].parent.name}/{shared_rust[1].name}`. Newest shared file: {clock(shared_all[0])} `{shared_all[1].parent.name}/{shared_all[1].name}`. Small and large runs compare with the Rust inputs; feature suites, outcome rows and routes with all files.",
        f"- Changes in the framework are not counted: the norm runs build against the frozen tree.",
        "",
        "## Summary (number of norms)",
        "",
        f"| Column | {PROVEN} | {STALE} | failing |",
        "| --- | --- | --- | --- |",
        *summary,
        "",
        "## Per norm",
        "",
        "| Norm | Last code change | Small run | Large run | Golden state | Feature suites | Outcome rows against the oracle | README | Hosted route | Confirmations in the registry |",
        "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |",
        *lines,
        "",
        f"Registry rows that belong to no single norm folder: {unknown or 'none'}.",
        "",
    ]
    target = TICKET / f"norm-status-{now:%Y-%m-%d}.md"
    target.write_text("\n".join(out), encoding="utf-8")
    print(target.name, {k: dict(v) for k, v in states.items()}, "unassigned", unknown)


main()
