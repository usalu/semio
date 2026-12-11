"""🐍️ Independent oracle of the language gate of `repo capacity`: the first of --language (before `--`), SEMIO_LANGUAGE, LANGUAGE, LC_ALL/LC_MESSAGES/LANG, the operating system list that names an offered language; a flag or SEMIO_LANGUAGE that names none is final. Prints one JSON array with the chosen language or null per case.
@see ../../../../../../../../../🔨️modules/⚙️runtime/🗣️language/🐍️.py"""
import json
import re
import sys

NEUTRAL = {"c", "posix"}


def subtag(value):
    tag = re.split(r"[_\-.@]", (value or "").strip().lower())[0]
    return None if tag == "" or tag in NEUTRAL else tag


def choose(case, offered):
    args = case["args"]
    head = args[: args.index("--")] if "--" in args else args
    flag = None
    index = 0
    while index < len(head):
        if head[index] == "--language":
            index += 1
            flag = head[index] if index < len(head) else ""
        elif head[index].startswith("--language="):
            flag = head[index][len("--language="):]
        index += 1
    if flag is not None:
        return flag if flag in offered else None
    env = case["environment"]
    if env.get("SEMIO_LANGUAGE"):
        tag = subtag(env["SEMIO_LANGUAGE"])
        return tag if tag in offered else None
    for entry in (env.get("LANGUAGE") or "").split(":"):
        if subtag(entry) in offered:
            return subtag(entry)
    for name in ("LC_ALL", "LC_MESSAGES", "LANG"):
        if env.get(name):
            tag = subtag(env[name])
            if tag in offered:
                return tag
            break
    for entry in case["os"]:
        if subtag(entry) in offered:
            return subtag(entry)
    return None


corpus = json.load(open(sys.argv[1], encoding="utf8"))
print(json.dumps([choose(case, corpus["offered"]) for case in corpus["cases"]]))
