import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
MIN_AGE_MS = 120_000


def norm(text, platform):
    if platform in ("darwin", "win32"):
        text = text.lower()
    return text.replace("\\", "/").rstrip("/")


def is_git(command):
    m = re.match(r'\s*(?:"([^"]+)"|(\S+))', command)
    first = (m.group(1) or m.group(2)) if m else ""
    name = re.split(r"[\\/]", first)[-1].lower()
    name = name[:-4] if name.endswith(".exe") else name
    return name == "git" or name.startswith("git-") or re.search(r"[\\/]git(\.exe)?(\s|$)", command[:400], re.I) is not None


def works_on(entry, root, platform):
    if entry["cwd"] is None:
        return True
    base, cwd = norm(root, platform), norm(entry["cwd"], platform)
    return cwd == base or cwd.startswith(base + "/") or base in norm(entry["command"], platform)


def judge(case, root):
    if case["ageMs"] <= MIN_AGE_MS:
        return {"remove": False, "reason": "young"}
    sight, previous = case["sight"], case["previous"]
    if sight["size"] > 0 and previous != sight:
        return {"remove": False, "reason": "growing"}
    if case["table"] is None:
        return {"remove": False, "reason": "table-unavailable"}
    if any(is_git(e["command"]) and works_on(e, case.get("root", root), case["platform"]) for e in case["table"]):
        return {"remove": False, "reason": "holder"}
    return {"remove": True, "reason": "stale"}


def main():
    with open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf8") as handle:
        fixture = json.load(handle)
    failed = [c["name"] for c in fixture["cases"] if judge(c, fixture["root"]) != c["expect"]]
    for name in failed:
        print("FAIL", name)
    print(f"{len(fixture['cases']) - len(failed)}/{len(fixture['cases'])} cases agree")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
