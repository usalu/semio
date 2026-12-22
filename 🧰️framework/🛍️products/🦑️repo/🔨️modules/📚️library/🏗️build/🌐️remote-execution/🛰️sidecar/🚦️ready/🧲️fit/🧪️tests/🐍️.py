"""🐍️ Independent Python model of the CLI fit: the verdict, the install rule, the refused verb and the native verbs live TypeScript calls, from the vectors and the declared policy."""
import json, os, pathlib, re, sys

vectors = json.loads(pathlib.Path(sys.argv[1]).read_text())
policy = json.loads(pathlib.Path(sys.argv[2]).read_text())["definitions"]["Policy"]["const"]
door = json.loads(pathlib.Path(sys.argv[3]).read_text())

def differs(case, contracts):
    return sorted(path for path, digest in case["live"].items() if contracts is None or (contracts.get(path) != digest and contracts.get(path) not in case["accepts"].get(path, [])))

def verdict(case):
    installed = case["installed"]
    if installed is None:
        return {"verdict": "first-install", "release": None, "differs": []}
    gap = differs(case, installed["contracts"])
    if not gap:
        return {"verdict": "fits", "release": None, "differs": []}
    usable = [r for r in case["releases"] if r["publisher"] == case["server"] and r["verified"] and r["smoke"] and not r["withdrawn"] and case["nowMs"] - r["publishedAtMs"] <= policy["maximumReleaseAgeMilliseconds"] and not differs(case, r["contracts"])]
    if usable and case["attempts"] < policy["maximumAdoptionAttempts"]:
        return {"verdict": "adopt", "release": min(usable, key=lambda r: (-r["publishedAtMs"], r["binary"]))["binary"], "differs": gap}
    return {"verdict": "wait", "release": None, "differs": gap}

def rule(row):
    if not row["worker"] or row["verdict"] in (None, "first-install") or row["source"] not in policy["automaticSources"]:
        return {"source": row["source"], "keeps": False, "holds": False}
    source = policy["refusingSource"] if row["source"] in policy["downgradedSources"] else row["source"]
    return {"source": source, "keeps": row["verdict"] in ("fits", "wait"), "holds": True}

def failure(row):
    adoption = row["installing"] and row["verdict"] == "adopt"
    return "wait" if row["holds"] and (adoption or row["stale"] or row["unknownVerb"] is not None) else "record"

def background(row):
    return row["environment"].get("SEMIO_REPO_SELF_REINSTALL_ATTEMPTED") == "2" and row["environment"].get("SEMIO_REPO_INSTALL_SOURCE") == "heal"

def fresh(row):
    output, installed = row["output"], row["installed"]
    return output is not None and output["binary"] != installed["binary"] and output["changedMs"] > installed["activatedMs"]

def refused(lines):
    for line in lines:
        for key in ("unknownCommand", "unknownSubcommand"):
            for template in door["texts"][key].values():
                head = template.split("{known}")[0]
                parts, names, pattern = re.split(r"\{(command|subcommand)\}", head), [], ""
                for index, part in enumerate(parts):
                    if index % 2 == 0:
                        pattern += re.escape(part)
                    elif part in names:
                        pattern += f"(?P={part})"
                    else:
                        names.append(part)
                        pattern += f'(?P<{part}>[^"\\s]+)'
                found = re.search(pattern, line)
                if found:
                    groups = found.groupdict()
                    return " ".join(groups[name] for name in ("command", "subcommand") if groups.get(name))
    return None

closed = set(door["closedSubcommands"])
word = r"""\s*["']([a-z][a-z0-9-]*)["']"""
calls = re.compile(rf"""(?:\[\s*["']repo["']\s*,|\b(?:spawn|spawnSync|execFile|execFileSync|runOwnedCommand)\(\s*["']repo["']\s*,\s*\[(?:\s*`[^`]*`\s*,)?){word}(?:\s*,{word})?""")

def verbs(root):
    found = set()
    for directory, names, files in os.walk(root):
        names[:] = [name for name in names if name not in ("node_modules", "target", "dist") and "🧪️" not in name and "🧫️" not in name and "🔮️" not in name]
        for name in files:
            if name.endswith((".ts", ".mjs")) and not name.endswith((".test.ts", ".d.ts")):
                for match in calls.finditer((pathlib.Path(directory) / name).read_text(errors="replace")):
                    verb, sub = match.group(1), match.group(2)
                    found.add(f"{verb} {sub}" if sub and verb in closed else verb)
    return found

print(json.dumps({
    "verdicts": [verdict(row["input"]) for row in vectors["cases"]],
    "rules": [rule(row) for row in vectors["rules"]],
    "verbs": [refused(row["lines"]) for row in vectors["verbs"]],
    "failures": [failure(row) for row in vectors["failures"]],
    "background": [background(row) for row in vectors["background"]],
    "fresh": [fresh(row) for row in vectors["fresh"]],
    "undeclared": sorted(verbs(sys.argv[4]) - set(policy["verbs"])) if len(sys.argv) > 4 else [],
}, ensure_ascii=False))
