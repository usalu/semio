#!/usr/bin/env python3
"""🐍️ Independent reference model of the scenario fixture: a dictionary model of two worktrees and one manifest with the standard library only, sharing no code with the TypeScript daemon or the Rust engine. It replays every scenario of `🧫️fixtures/🌐️scenarios.json` and exits 0 when every expectation of the fixture holds in the model."""
import json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))


def ignored(path, rules):
    return any(path.startswith(rule) for rule in rules)


def play(scenario):
    if "unmodelled" in scenario:
        return
    disk, state, lost, dirty = {}, {}, {}, {}
    manifest, version, ignore_rules, history = {}, [0], [], {}
    for step in scenario["steps"]:
        who = step.get("who", "a")
        for table in (disk, state, lost, dirty):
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
        elif kind in ("die", "refresh"):
            continue
        elif kind in ("publish", "race"):
          for who in ([who, step["peer"]] if kind == "race" else [who]):
            for table in (disk, state, lost, dirty):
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
            for path, (text, executable, stamp) in sorted(manifest.items(), key=lambda row: row[1][2]):
                known = state[who].get(path)
                if known is not None and known[3] == stamp:
                    continue
                if budget is not None and taken >= budget:
                    break
                taken += 1
                local = disk[who].get(path)
                if local is not None and not (known is None and local[0] in history.get(path, [])) and (known is None or known[0] != local[0] or known[1] != local[1]) and (text is None or local[0] != text):
                    if text is not None and not (known is not None and known[0] == text):
                        lost[who][path] = True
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
    modelled = sum("unmodelled" not in scenario for scenario in scenarios)
    print(f"{modelled}/{len(scenarios)} scenarios agree ({len(scenarios) - modelled} are outside the model)")


if __name__ == "__main__":
    try:
        main()
    except AssertionError as error:
        print("FAIL", error)
        sys.exit(1)