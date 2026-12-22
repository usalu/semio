#!/usr/bin/env python3
"""🐍️ Independent reference model of the scenario fixture: a dictionary model of two worktrees and one manifest with the standard library only, sharing no code with the TypeScript daemon or the Rust engine. It replays every scenario of `🧫️fixtures/🌐️scenarios.json` and exits 0 when every expectation of the fixture holds in the model."""
import json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))


def ignored(path, rules):
    return any(path.startswith(rule) for rule in rules)


SOURCE_NAMES = {"Cargo.toml", "Cargo.lock", "package.json", "tsconfig.json", "pyproject.toml", "go.mod", "build.rs"}
SOURCE_EXTENSIONS = {"rs", "ts", "tsx", "mts", "cts", "mjs", "cjs", "js", "py", "toml", "json", "c", "h", "cpp", "go"}


def apply_class(path):
    if path.startswith(".git/objects/pack/"):
        return 0
    if path.startswith(".git/objects/"):
        return 3
    if path.startswith(".git/"):
        return 2
    name = path.rsplit("/", 1)[-1]
    dot = name.rfind(".")
    return 0 if name in SOURCE_NAMES or (dot > 0 and name[dot + 1:] in SOURCE_EXTENSIONS) else 1


def apply_tier(path):
    return 0 if path.startswith(".git/objects/pack/") else 1 + apply_class(path)


def play(scenario):
    if "unmodelled" in scenario:
        return
    disk, state, lost, dirty, stale, blind = {}, {}, {}, {}, {}, {}
    manifest, version, ignore_rules, history, queued = {}, [0], [], {}, {}
    for step in scenario["steps"]:
        who = step.get("who", "a")
        for table in (disk, state, lost, dirty, queued, stale, blind):
            table.setdefault(who, {} if table is not dirty else [])
        kind = step["do"]
        if kind == "write":
            disk[who][step["path"]] = (step["text"], step["mtime"], bool(step.get("executable")))
            dirty[who].append(step["path"])
        elif kind == "link":
            disk[who][step["path"]] = ("->" + step["text"], 0, False)
            dirty[who].append(step["path"])
        elif kind == "readonly":
            continue
        elif kind == "delete":
            del disk[who][step["path"]]
            dirty[who].append(step["path"])
        elif kind == "refresh":
            for path, (text, executable, stamp) in manifest.items():
                known = state[who].get(path)
                if known is None or known[3] != stamp:
                    queued[who][path] = stamp
        elif kind == "rebaseline":
            stale[who] = {path: True for path in disk[who]}
        elif kind == "die":
            continue
        elif kind in ("publish", "race"):
          for who in (sorted([who, step["peer"]], key=lambda name: -max([disk[name][path][1] for path in dirty.get(name, []) if path in disk.get(name, {})] or [0])) if kind == "race" and all(path in disk.get(name, {}) for name in (who, step["peer"]) for path in dirty.get(name, [])) else [who, step["peer"]] if kind == "race" else [who]):
            for table in (disk, state, lost, dirty, queued, blind):
                table.setdefault(who, {} if table is not dirty else [])
            counts = {"published": 0, "deleted": 0, "touched": 0}
            paths, dirty[who] = sorted(set(dirty[who])), []
            published_ignore = manifest.get(".gitignore")
            rules = [line for line in (published_ignore[0].splitlines() if published_ignore else [])]
            for path in paths:
                known = state[who].get(path)
                if path not in disk[who]:
                    if known is not None and known[0] is not None:
                        version[0] += 1
                        manifest[path] = (None, False, version[0])
                        state[who][path] = (None, 0, False, version[0])
                        counts["deleted"] += 0 if any(name.startswith(path + "/") for name in disk[who]) else 1
                    continue
                text, mtime, executable = disk[who][path]
                if path in queued[who] and (known is None or known[3] != queued[who][path]):
                    dirty[who].append(path)
                    continue
                if path == ".gitignore":
                    rules = text.splitlines()
                if ignored(path, rules):
                    continue
                if known is not None and known[0] == text and known[2] == executable:
                    if known[1] == mtime:
                        continue
                    state[who][path] = (text, mtime, executable, known[3])
                    counts["touched"] += 1
                    continue
                if known is not None and known[0] is not None and known[2] and known[0] != text and not executable and not text.startswith("->"):
                    executable = True
                    disk[who][path] = (text, mtime, True)
                head = manifest.get(path)
                if head is not None and head[0] is not None and head[0] != text and (known is None or blind[who].pop(path, None)) and not (known is not None and known[0] is None):
                    lost[who][path] = True
                    disk[who][path] = (head[0], 0, head[1])
                    state[who][path] = (head[0], 0, head[1], head[2])
                    continue
                if (known is None or known[0] is None) and head is not None and head[0] is not None and head[0] != text and text in history.get(path, []):
                    continue
                if head is not None and head[0] is not None and head[0] != text:
                    history.setdefault(path, []).append(head[0])
                version[0] += 1
                manifest[path] = (text, executable, version[0])
                state[who][path] = (text, mtime, executable, version[0])
                counts["published"] += 1
            for key, value in (step.get("expect", {}).items() if kind == "publish" else []):
                assert counts[key] == value, (scenario["name"], key, counts[key], value)
        elif kind == "follow":
            budget, taken = step.get("paths", 0) * step.get("rounds", 1) if "paths" in step else None, 0
            for path, (text, executable, stamp) in sorted(manifest.items(), key=lambda row: (apply_tier(row[0]), -row[1][2])):
                known = state[who].get(path)
                if known is not None and known[3] == stamp:
                    continue
                if budget is not None and taken >= budget:
                    break
                taken += 1
                queued[who].pop(path, None)
                local = disk[who].get(path)
                if local is not None and stale[who].pop(path, None) and local[0] != text:
                    lost[who][path] = True
                    local = None
                    disk[who].pop(path)
                if local is not None and not (known is None and local[0] in history.get(path, [])) and (known is None or known[0] != local[0] or known[1] != local[1]) and (text is None or local[0] != text):
                    if text is not None and not (known is not None and known[0] == text):
                        lost[who][path] = True
                    if known is None and text is not None:
                        blind[who][path] = True
                    state[who][path] = (text, 0, executable, stamp)
                    continue
                if text is None:
                    disk[who].pop(path, None)
                    state[who][path] = (None, 0, False, stamp)
                else:
                    disk[who][path] = (text, 0, executable)
                    state[who][path] = (text, 0, executable, stamp)
        elif kind == "expect":
            if "tree" in step:
                assert {path: row[0] for path, row in disk[who].items()} == step["tree"], (scenario["name"], who)
            for path in step.get("absent", []):
                assert not any(name == path or name.startswith(path + "/") for name in disk[who]), (scenario["name"], path)
            for path, bit in (step.get("executable") or {}).items():
                assert disk[who][path][2] == bit, (scenario["name"], path)
            if "lost" in step:
                assert sorted(lost[who]) == step["lost"], (scenario["name"], who)


def main():
    scenarios = []
    for name in ("🌐️scenarios.json", "🌪️traces.json", "⏱️follow-budget.json", "🧬️lineage.json"):
        with open(os.path.join(HERE, "🧫️fixtures", name), encoding="utf8") as handle:
            scenarios += json.load(handle)["scenarios"]
    for scenario in scenarios:
        play(scenario)
    with open(os.path.join(HERE, "🧫️fixtures", "🏷️apply-class.json"), encoding="utf8") as handle:
        vectors = json.load(handle)
    for case in vectors["cases"]:
        assert apply_class(case["path"]) == case["class"], case["path"]
    for order in vectors["orders"]:
        taken = [row["path"] for row in sorted(order["entries"], key=lambda row: (apply_tier(row["path"]), -row["ms"], -row.get("counter", 0), row["path"]))]
        assert taken == order["expected"], order["name"]
    modelled = sum("unmodelled" not in scenario for scenario in scenarios)
    print(f"{modelled}/{len(scenarios)} scenarios agree ({len(scenarios) - modelled} are outside the model)")


if __name__ == "__main__":
    try:
        main()
    except AssertionError as error:
        print("FAIL", error)
        sys.exit(1)