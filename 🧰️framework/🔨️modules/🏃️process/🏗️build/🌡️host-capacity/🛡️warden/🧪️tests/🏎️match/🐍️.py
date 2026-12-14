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

def runtime_kind(command):
    tokens = re.findall(r'''"[^"]*"|'[^']*'|[^\s]+''', command)
    tokens = [t[1:-1] if len(t) > 1 and t[0] == t[-1] and t[0] in "\"'" else t for t in tokens]
    if not tokens or not re.fullmatch(r"(?:bun|node|deno|python(?:3(?:\.\d+)?)?)(?:\.exe)?", tokens[0].replace("\\", "/").rsplit("/", 1)[-1]): return None
    index = 1
    valued = {"--conditions", "--require", "-r", "--import", "--loader", "--preload", "--config", "--cwd", "--env-file", "--max-old-space-size", "-X", "-W"}
    while index < len(tokens) and tokens[index].startswith("-"):
        flag = tokens[index]
        if flag == "--":
            index += 1
            break
        if flag in ("--eval", "-e", "--print"): return "bun-eval" if tokens[0].replace("\\", "/").rsplit("/", 1)[-1].lower().startswith("bun") else None
        if flag == "-c": return None
        if flag == "-m": return "script" if index + 1 < len(tokens) and re.fullmatch(r"[A-Za-z_][\w.]*", tokens[index + 1]) else None
        index += 2 if flag in valued else 1
    if index >= len(tokens): return None
    program = tokens[index].replace("\\", "/")
    if re.search(r"/[a-f0-9]{64}\.loader\.js$", program) and tokens[0].replace("\\", "/").rsplit("/", 1)[-1].lower().startswith("bun"): return "bun-eval"
    if re.search(r"/(?:vite/bin/vite\.js|\.bin/vite|storybook/(?:bin|dist)/[^\s]*|@storybook/[^/]+/(?:bin|dist)/[^\s]*)$", program): return "vite"
    if re.search(r"/(?:typescript/(?:lib|bin)/tsc(?:\.js)?|\.bin/tsc|tsgo)$", program): return "tsc"
    if re.search(r"/(?:vitest/vitest\.mjs|vitest/dist/cli|\.bin/vitest)$", program): return "vitest"
    if re.search(r"/vitest/dist/worke[^/]*(?:/[^/]*)?$", program): return "vitest-worker"
    if program == "run" and index + 1 < len(tokens): program = tokens[index + 1].replace("\\", "/")
    if program.rsplit("/", 1)[-1] == "script.ts" or "🛍️products/🦑️repo/🔨️modules/" in program or "🏃️process/🪓️termination/" in program: return None
    return "script" if re.search(r"\.(?:[cm]?[jt]sx?|py)$", program) else None

mode = sys.argv[1]
if mode == "runtime":
    print(json.dumps([runtime_kind(case["command"]) for case in doc["runtimeCases"]]))
elif mode == "kinds":
    print(json.dumps(kinds(sys.argv[2], doc["workspace"], doc["commands"])))
elif mode == "cuts":
    print(json.dumps([cut(t) for t in doc["cuts"]]))
else:
    print(json.dumps([label(l["command"], l["prefixes"]) for l in doc["labels"]]))
