"""🚧️ Independent model of the fence of a checkout test on a worker: from the fence table and the cases it states the rules and the profile text, the environment, which requests are fenced, when a machine refuses, what a finished run is told and which answers may be official, without any of the worker's code."""
import json, posixpath, sys

table = json.load(open(sys.argv[1], encoding="utf-8"))
schema = json.load(open(sys.argv[2], encoding="utf-8"))
policy = schema["definitions"]["Policy"]["const"]


def real(path):
    for link in sorted(table["links"], key=len, reverse=True):
        if path == link or path.startswith(link + "/"):
            return table["links"][link] + path[len(link):]
    return path


def known(paths):
    return list(dict.fromkeys(real(path) for path in paths if path is not None))


def rules(given):
    base = {"state": given["state"], "checkout": given["checkout"], "capacity": given["capacity"], "home": given["home"], "root": "/"}
    at = lambda row: posixpath.normpath(posixpath.join(base[row["at"]], row["path"])) if row["path"] else base[row["at"]]
    identity = policy["identity"]["folder"]
    return {
        "writable": known([given.get("copy"), given["temporary"], given.get("verdict")] + [at(row) for row in policy["writable"] if given["kind"] in row["kinds"]]),
        "secrets": known([at(row) for row in policy["secrets"]]),
        "identities": known([posixpath.join(given["state"], identity), posixpath.join(given["checkout"], ".cache", identity)]),
        "changed": known([posixpath.join(given["checkout"], path) for path in given["changed"]]),
    }


def profile(made):
    text = lambda path: json.dumps(path, ensure_ascii=False)
    group = lambda kind, paths: " ".join("(" + kind + " " + text(path) + ")" for path in paths)
    lines = ["(version 1)", "(allow default)", "(deny file-write*)"]
    lines.append("(allow file-write* " + group("subpath", made["writable"] + policy["devices"]) + " (literal " + text(policy["terminalRecord"]) + "))")
    lines.append("(deny file-read-data " + group("subpath", made["secrets"]) + ")")
    for folder in made["identities"]:
        lines.append("(deny file-read-data (require-all (subpath " + text(folder) + ") (require-not (regex #\"" + policy["identity"]["public"] + "\"))))")
    if made["changed"]:
        lines.append("(deny file-read-data " + group("literal", made["changed"]) + " (with send-signal SIGKILL))")
    lines.append("(deny process-exec* " + group("literal", policy["serviceManager"] + policy["refusedPrograms"]) + ")")
    lines.append("(allow process-exec* (with no-sandbox) " + group("literal", policy["freePrograms"]) + ")")
    return "\n".join(lines)


def environment(given, temporary):
    rule = policy["environment"]
    kept = {name: value for name, value in given.items() if (name in rule["names"] or any(name.startswith(prefix) for prefix in rule["prefixes"])) and not any(word in name.lower() for word in rule["banned"])}
    kept.update(rule["set"])
    kept.update({name: temporary for name in rule["temporary"]})
    return kept


def kind(request):
    if not isinstance(request, dict) or request.get("kind") == "operation" or "file" not in request:
        return None
    if "overlay" not in request:
        return "file"
    gate = request["overlay"]["gate"]["kind"]
    return gate if gate in ("tests", "typecheck") else None


def refusal(case):
    if case["platform"] != "darwin":
        return "platform"
    return None if case["answer"] == "confines" else "probe"


def strings(value):
    if isinstance(value, str):
        yield value
    elif isinstance(value, dict):
        for child in value.values():
            yield from strings(child)
    elif isinstance(value, list):
        for child in value:
            yield from strings(child)


def named(line):
    low, said = line.lower(), "operation not permitted"
    if said + ", " in low:
        return line[low.index(said + ", "):].split("'")[1::2]
    if ": Operation not permitted" in line:
        path = line.split(": Operation not permitted")[0].split(":")[-1].strip()
        return [path] if "/" in path else []
    if said + ": /" in low:
        return [line[low.index(said + ": /") + len(said) + 2:]]
    return []


def judge(case, cwd="/Users/ada/.l/w-abc"):
    made = rules({"kind": "tests", "checkout": "/Users/ada/checkout", "state": "/Users/ada/checkout/.cache", "home": "/Users/ada", "capacity": "/Users/ada/Library/Caches/semio/host-capacity", "temporary": "/private/tmp/semio-fence-1", "copy": cwd, "changed": case["changed"]})
    try:
        printed = json.loads(case["stdout"])
    except ValueError:
        printed = case["stdout"]
    text = "\n".join(list(strings(printed)) + [case["stderr"]])
    failed = case["exitCode"] != 0
    if failed and any(marker in text for marker in policy["markers"]["ownSandbox"]):
        return {"violations": [], "unjudged": "own-sandbox"}
    under = lambda path, folders: any(path == folder or path.startswith(folder.rstrip("/") + "/") for folder in folders)
    found = {}
    for line in text.split("\n") if failed else []:
        for path in named(line):
            path = real(posixpath.normpath(posixpath.join(cwd, path)))
            if path in made["changed"]:
                rule = "live-text"
            elif under(path, made["secrets"] + made["identities"]):
                rule = "secret"
            elif path in policy["serviceManager"]:
                rule = "service-manager"
            elif any(path.startswith(prefix) for prefix in policy["systemPrograms"]):
                rule = "program"
            elif under(path, made["writable"] + policy["devices"]):
                continue
            else:
                rule = "write"
            found.setdefault(rule, dict.fromkeys([]))[path] = None
    violations = [{"rule": rule, "paths": list(paths)} for rule, paths in found.items()]
    if made["changed"] and "live-text" not in found and (case["exitCode"] == 137 or any(marker in text for marker in policy["markers"]["killed"])):
        violations.append({"rule": "live-text", "paths": made["changed"], "ended": True})
    return {"violations": violations, "unjudged": None}


def answer(case):
    try:
        entry = json.loads(case["entry"]) if case["entry"] is not None else None
    except ValueError:
        entry = None
    read = entry is not None and entry.get("fenced") is True
    return {"read": read, "official": read and not entry["violations"] and "unjudged" not in entry}


print(json.dumps({
    "rules": {case["id"]: {"rules": rules(case["input"]), "profile": profile(rules(case["input"]))} for case in table["rules"]},
    "environment": {case["id"]: environment(case["environment"], "/private/tmp/run") for case in table["environment"]},
    "kinds": {case["id"]: kind(case["request"]) for case in table["kinds"]},
    "refusals": {case["id"]: refusal(case) for case in table["refusals"]},
    "judgements": {case["id"]: judge(case) for case in table["judgements"]},
    "answers": {case["id"]: answer(case) for case in table["answers"]},
}))

