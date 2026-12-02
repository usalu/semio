import json, os, re, sys

doc = json.load(sys.stdin)

def tables(path):
    d = json.load(open(path, encoding="utf8"))["definitions"]
    return d["Roots"]["const"], d["Identities"]["const"], d["Never"]["const"], d["Kinds"]["const"], d["Anchors"]["const"]

def kinds(path, workspace, commands):
    roots, identities, never, kinds, anchors = tables(path)
    group = "(?:" + re.escape(workspace) + ")"
    browsers = "(?:" + "|".join(re.escape(t.replace("<workspace>", workspace)) for t in anchors["browsers"]) + ")"
    def expand(source):
        return source.replace("<workspace>", group).replace("<browsers>", browsers)
    roots = [re.compile(expand(s)) for s in roots]
    identities = [re.compile(expand(s)) for s in identities]
    never = [re.compile(expand(s)) for s in never]
    kinds = [(k["name"], re.compile(expand(k["pattern"]))) for k in kinds]
    found = []
    for command in commands:
        subject = (any(r.search(command) for r in roots) or any(r.search(command) for r in identities)) and not any(n.search(command) for n in never)
        kind = next((name for name, r in kinds if r.search(command)), None) if subject else None
        found.append(kind)
    return found

def cut(text):
    return re.sub(r"\S*/runtimes/bun/[0-9a-f]+/bun ", "bun ", text)

def label(command, prefixes):
    space = command.find(" ")
    executable = command if space < 0 else command[:space]
    rest = "" if space < 0 else command[space:]
    text = executable[executable.rfind("/") + 1:] + rest
    for prefix in sorted([p for p in prefixes if p], key=len, reverse=True):
        text = text.replace(prefix, "")
    return "".join(list(text)[:96])

mode = sys.argv[1]
if mode == "kinds":
    print(json.dumps(kinds(sys.argv[2], doc["workspace"], doc["commands"])))
elif mode == "cuts":
    print(json.dumps([cut(t) for t in doc["cuts"]]))
else:
    print(json.dumps([label(l["command"], l["prefixes"]) for l in doc["labels"]]))
