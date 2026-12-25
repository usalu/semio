"""🐍️ Independent oracle of the PATH rewrite that lets a long-lived process follow the installed repo."""
import json, ntpath, posixpath, re, sys

def follow(case):
    windows = case["platform"] == "win32"
    path, separator = (ntpath, ";") if windows else (posixpath, ":")
    root = path.join(case["environment"]["LOCALAPPDATA"], "Semio", "repo") if windows else path.join(case["home"], ".local", "share", "semio", "repo")
    pinned = re.compile("^" + re.escape(path.join(root, "g") + path.sep) + r"[0-9a-f]{64}[\\/]?$")
    entries = case["search"].split(separator)
    if not any(pinned.match(entry) for entry in entries):
        return case["search"]
    binary = "repo.exe" if windows else "repo"
    public = path.join(root, "bin") if windows else path.join(case["home"], ".local", "bin")
    generation = path.join(root, "g", case["current"])
    target = next((folder for folder in (public, generation) if path.join(folder, binary) in case["present"]), None)
    if target is None:
        return case["search"]
    return separator.join(dict.fromkeys(target if pinned.match(entry) else entry for entry in entries))

with open(sys.argv[1], encoding="utf-8") as source:
    print(json.dumps([follow(case) for case in json.load(source)]))
