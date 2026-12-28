"""🪤️ Independent model of how a grant row of another format is isolated. argv[1] is a JSON document {current, fallbackMegabytes, machineMegabytes, maximumJobs, rows: [{row, format, stats}], commands: [{command, repository, home}]}: format is what the sidecar of the row says; the stand-in each row gets, the megabytes the ledger holds for them and how the command line of each holder is shown."""
import json
import posixpath
import re
import sys


def whole(value):
    return isinstance(value, int) and not isinstance(value, bool) and value >= 0


def stand_in(item, current, fallback, machine, maximum_jobs):
    row, fmt = item["row"], item["format"]
    get = (lambda key: row.get(key)) if isinstance(row, dict) else (lambda key: None)
    known = fmt if whole(fmt) and fmt > 0 else None
    relation = "unversioned" if known is None else "older" if known < current else "newer" if known > current else "invalid"
    charge = get("reservedMegabytes")
    declared = whole(charge) and charge <= machine
    cores = get("cpu")
    stats = item.get("stats")
    tree = stats.get("observedTree") if isinstance(stats, dict) else None
    held = [value for value in (tree.get("megabytes") if isinstance(tree, dict) else None, get("observedMegabytes")) if whole(value) and value <= machine]
    return {"relation": relation, "megabytes": charge if declared else fallback, "declared": declared, "cpu": cores if whole(cores) and 1 <= cores <= maximum_jobs else 1, "observed": held[0] if held else None}


def shown(case):
    tokens = [token.strip('"').replace("\\", "/") for token in re.findall(r'"[^"]*"|\S+', case["command"])]
    if not tokens:
        return "?"
    program = posixpath.basename(tokens[0])
    launcher = re.sub(r"\.exe$", "", program.lower())
    if not re.fullmatch(r"(?:bun|node|nodejs|python(?:[0-9.]+)?|sh|bash|zsh|powershell|pwsh)", launcher):
        return program
    prefix_allowed = True
    for token in tokens[1:]:
        if prefix_allowed and ((token == "-I" and launcher.startswith("python")) or (token == "run" and launcher == "bun")):
            prefix_allowed = False
            continue
        if token.startswith("-") or "=" in token or "://" in token or not re.search(r"\.([cm]?[jt]sx?|py|sh|ps1)$", token, re.IGNORECASE):
            break
        for root, mark in ((case["repository"], ""), (case["home"], "~/")):
            root = root.replace("\\", "/")
            if token.startswith(root + "/"):
                return program + " " + mark + posixpath.relpath(token, root)
        absolute = token.startswith("/") or re.match(r"[A-Za-z]:/", token)
        return program + " " + (posixpath.basename(token) if absolute else token)
    return program


def main():
    case = json.loads(sys.argv[1])
    rows = [stand_in(item, case["current"], case["fallbackMegabytes"], case["machineMegabytes"], case["maximumJobs"]) for item in case["rows"]]
    print(json.dumps({"rows": rows, "held": sum(row["megabytes"] for row in rows), "commands": [shown(item) for item in case["commands"]]}))


main()
