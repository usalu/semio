"""🐍️ An independent reading of `🧫️fixtures/🔣️.json`: git does the merge, its own checks say whether lines were lost, the text still parses and a name is defined twice."""
import collections, json, pathlib, re, subprocess, sys, tempfile

fixture = json.loads((pathlib.Path(__file__).parent / "🧫️fixtures" / "🔣️.json").read_text(encoding="utf-8"))


def merge(base, live, save):
    """🔀️ `git merge-file` over three temporary files."""
    with tempfile.TemporaryDirectory() as folder:
        names = []
        for index, text in enumerate((live, base, save)):
            names.append(f"{folder}/{index}")
            pathlib.Path(names[-1]).write_bytes(text.encode())
        done = subprocess.run(["git", "merge-file", "-p", *names], stdout=subprocess.PIPE)
        return done.returncode, done.stdout.decode()


def definitions(path, text):
    """🏷️ The defined names with their scope, `None` when the text does not parse; `False` for a type nothing checks."""
    if path.endswith(".json"):
        found = []
        try:
            json.loads(text, object_pairs_hook=lambda pairs: found.extend(key for key, _ in pairs) or dict(pairs))
        except ValueError:
            return None
        return found
    if not path.endswith((".ts", ".tsx", ".rs")):
        return False
    if "(;" in text or any(text.count(left) != text.count(right) for left, right in ("()", "{}", "[]")):
        return None
    found = []
    for line in text.split("\n"):
        scope = (re.match(r"impl (\w+)", line) or [""])[0]
        found += [f"{scope}/{name}" for name in re.findall(r"(?:function|const|class|fn) +(\w+)", line)]
    return found


def entries(text):
    """📦️ The packages of a fixture lock: name, version and dependency names."""
    for block in text.split("[[package]]")[1:]:
        name, version = re.search(r'name = "([^"]+)"', block).group(1), re.search(r'version = "([^"]+)"', block).group(1)
        deps = re.search(r"dependencies = \[([^\]]*)\]", block)
        yield name, version, [entry.split()[0] for entry in re.findall(r'"([^"]+)"', deps.group(1))] if deps else []


def lock(case, merged):
    """🔒️ Why a merged lock is not to be written."""
    base = case["path"].rpartition("/")[0]
    root = case.get("tree", {}).get(f"{base}/Cargo.toml")
    if root is None:
        return "no workspace manifest"
    packages = list(entries(merged))
    seen = collections.Counter((name, version) for name, version, _ in packages)
    for (name, _), count in seen.items():
        if count > 1:
            return f"package {name} twice"
    renamed = dict(re.findall(r'^(\w+) = \{ package = "([^"]+)"', root, re.M))
    manifests = {}
    for member in re.findall(r'"([^"]+)"', re.search(r"members = \[([^\]]*)\]", root).group(1)):
        text = case["tree"][f"{base}/{member}/Cargo.toml"]
        manifests[re.search(r'name = "([^"]+)"', text).group(1)] = {renamed.get(key, key) for key in re.findall(r"^(\w+) = \{", text, re.M)}
    live = {name: set(deps) for name, _, deps in entries(case["live"])}
    for name, _, deps in packages:
        for added in [dep for dep in deps if dep not in live.get(name, set())]:
            if name not in manifests:
                return f"no manifest of {name}"
            if added not in manifests[name]:
                return f"{added} not in the manifest of {name}"
            if added not in {found for found, _, _ in packages}:
                return f"{added} is no package of the lock"
    return None


def judge(case):
    """⚖️ Skip, wait, contained, merge or park with its reason."""
    path, base, live, save = case["path"], case["base"], case["live"], case["save"]
    if path.startswith(".git/") or "🤖️generated" in path.split("/") or path.endswith(".tmp"):
        return "skip", "not-shared"
    if any(path == entry or entry.endswith("/") and path.startswith(entry) for entry in fixture["reserved"]):
        return "reserved", "reserved"
    if case["ageMs"] < 1200000:
        return "wait", "young"
    if live is None:
        return "park", "live-gone"
    if save is None:
        return "park", "content-gone"
    if live == save:
        return "contained", "live-holds-it"
    if base is None:
        return "park", "no-base"
    if "\0" in base + live + save:
        return "park", "binary"
    conflicts, merged = merge(base, live, save)
    if conflicts:
        return "park", "conflict"
    if merged == live:
        return "contained", "live-holds-it-and-replaces-the-authors-file"
    have, old = collections.Counter(merged.split("\n")), collections.Counter(base.split("\n"))
    for side in (live, save):
        if any(count > old[line] and have[line] == 0 for line, count in collections.Counter(side.split("\n")).items()):
            return "park", "lines-lost"
    if path.endswith("Cargo.lock"):
        why = lock(case, merged)
        return ("park", why) if why else ("merge", "clean")
    after = definitions(path, merged)
    if after is False:
        return "park", "unverifiable"
    if after is None:
        return "park", "does-not-parse"
    limit = collections.Counter(definitions(path, live) or []) | collections.Counter(definitions(path, save) or [])
    if any(count > 1 and count > limit[name] for name, count in collections.Counter(after).items()):
        return "park", "defined-twice"
    if "merged" in case and case["merged"] != merged:
        return "park", "other-text"
    return "merge", "clean"


def timing(case):
    """⏱️ When a verdict is acted on, counted from the save's clock."""
    first = 21600000 - 2700000 if case["verdict"] == "park" else 1200000
    return {"now": case["ageMs"] >= first, "plannedAgeMs": max(first, case["ageMs"])}


def scenario(case):
    """🎬️ Parked holds over time: A was saved at 0, B (the author's next save) an hour later."""
    asked_at, told, unreachable, reported_second, results = {}, set(), {}, set(), []
    waiting = []
    for step in case["steps"]:
        out = {"asked": [], "told": [], "reports": []}
        for name in step["holds"]:
            age = step["ageMs"] - (3600000 if name == "B" else 0)
            if age < 1200000:
                continue
            if not step["writable"]:
                if name not in reported_second:
                    reported_second.add(name)
                    out["reports"].append("second")
                continue
            if name not in told and name not in waiting:
                waiting.append(name)
            if age >= 18900000 and step["ageMs"] - asked_at.get(name, -10**9) >= 300000:
                asked_at[name] = step["ageMs"]
                out["asked"].append(name)
        for name in list(waiting):
            if step["reach"]:
                waiting.remove(name)
                told.add(name)
                out["told"].append(name)
                continue
            first = unreachable.setdefault(name, [step["ageMs"], False])
            if not first[1] and step["ageMs"] - first[0] >= 1800000:
                first[1] = True
                out["reports"].append("unreachable")
        results.append(out)
    return results


def lacking(path, text, files):
    """🧩️ The relative names a fixture source imports or declares that the files do not offer."""
    base, missing = path.rpartition("/")[0], set()
    for names, target in re.findall(r'import \{([^}]*)\} from "\./([^"]+)"', text):
        source = files.get(f"{base}/{target}")
        offered = set(re.findall(r"export (?:const|type|function|class) (\w+)", source or ""))
        missing |= {(f"{base}/{target}", name) for name in names.split(",") if source is None or name not in offered}
    missing |= {(f"{base}/{name}.rs", "") for name in re.findall(r"^mod (\w+);", text, re.M) if f"{base}/{name}.rs" not in files}
    return missing


def needs(case):
    """🤝️ Each step: the clean merges whose new needs are met together are written, dependencies first; others wait, late ones are parked."""
    files, open_holds, results = dict(case["live"]), list(case["holds"]), []
    verdicts = {}
    for step in case["steps"]:
        files.update(step.get("arrive", {}))
        merged = {hold["path"]: merge(hold["base"], files[hold["path"]], hold["save"])[1] for hold in open_holds}
        fit = set(merged)
        while True:
            seen = {**files, **{path: merged[path] for path in fit}}
            unmet = {path for path in fit if lacking(path, merged[path], seen) - lacking(path, files[path], files)}
            if not unmet:
                break
            fit -= unmet
        written = sorted(fit, key=lambda path: (len(lacking(path, merged[path], files) - lacking(path, files[path], files)), path))
        for path in merged:
            verdicts[path] = "merge" if path in fit else "park" if step["ageMs"] >= 18900000 else "needs-other"
        for path in written:
            files[path] = merged[path]
        open_holds = [hold for hold in open_holds if hold["path"] not in fit]
        results.append({"verdicts": dict(verdicts), "written": written})
    return results


wrong = [[c["name"], judge(c)] for c in fixture["cases"] if list(judge(c)) != [c["expected"]["verdict"], c["expected"]["reason"]]]
wrong += [[c["name"], timing(c)] for c in fixture["timing"] if timing(c) != c["expected"]]
wrong += [[c["name"], scenario(c)] for c in fixture["scenarios"] if scenario(c) != [step["expected"] for step in c["steps"]]]
wrong += [[c["name"], needs(c)] for c in fixture["needs"] if needs(c) != [{"verdicts": step["verdicts"], "written": step["written"]} for step in c["steps"]]]
if wrong:
    print(json.dumps(wrong, ensure_ascii=False), file=sys.stderr)
    sys.exit(1)
print(json.dumps({"cases": sum(len(fixture[key]) for key in ("cases", "timing", "scenarios", "needs"))}))
