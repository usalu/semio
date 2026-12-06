"""🐍️ An independent oracle of the work classifier: the same laws in Python (shlex for words, a breadth-first walk for closures), so the TypeScript implementation is checked against another one."""
import json,re,shlex,sys

POLICY={"compilers":{"cargo","rustc","rustup","rustdoc","wasm-pack","wasm-bindgen","cc","clang","gcc","g++","swiftc","xcodebuild","gradle","tsc","esbuild","vite","webpack","rollup"},"scripts":("journeys","journeys-"),"buckets":(1,4,16,64)}

def lines(execution):
    if execution["kind"]=="noop":return[]
    found=[]
    if "command" in execution:found.append(execution["command"])
    found+=[entry if isinstance(entry,str) else entry["command"] for entry in execution.get("commands",[])]
    if "program" in execution:found.append(" ".join([execution["program"],*execution.get("args",[])]))
    return found or None

def script(command):
    parts=[part for part in re.split(r"&&|\|\||[;|]",command) if part.strip()]
    def one(part):
        words=shlex.split(part)
        if any(word.rsplit("/",1)[-1] in POLICY["compilers"] for word in words):return False
        return len(words)>=3 and words[0]=="repo" and re.search(r"script\.(ts|mjs|js)$",words[1]) is not None and (words[2]=="journeys" or words[2].startswith("journeys-"))
    return bool(parts) and all(one(part) for part in parts)

def kind(tasks):
    if not tasks:return"compile"
    for execution in tasks.values():
        found=None if execution is None else lines(execution)
        if found is None or not all(script(line) for line in found):return"compile"
    return"script"

def bucket(closure):
    if closure is None:return None
    for limit in POLICY["buckets"]:
        if closure<=limit:return "phase:cargo:le%d"%limit
    return None

def closure(vector):
    arguments=vector["arguments"]
    if "--" not in arguments:return None
    rest=arguments[arguments.index("--")+1:]
    packages,excluded,workspace,at=[],[],False,0
    while at<len(rest):
        token=rest[at]
        if token in("--workspace","--all"):workspace=True
        elif token.startswith("--package="):packages.append(token[10:])
        elif token.startswith("--exclude="):excluded.append(token[10:])
        elif token.startswith("-p") and len(token)>2 and not token.startswith("--"):packages.append(token[2:])
        elif token in("-p","--package") and at+1<len(rest):packages.append(rest[at+1]);at+=1
        elif token=="--exclude" and at+1<len(rest):excluded.append(rest[at+1]);at+=1
        at+=1
    if workspace:return None
    seeds=packages or ([vector["owner"]] if vector["owner"] else [])
    if not seeds or any(seed not in vector["directories"] for seed in seeds):return None
    seen=[seed for seed in dict.fromkeys(seeds) if seed not in excluded]
    queue=list(seen)
    while queue:
        for need in vector["dependencies"].get(queue.pop(0),[]):
            if need not in seen:seen.append(need);queue.append(need)
    return len(seen) or None

document=json.load(open(sys.argv[1],encoding="utf8"))
json.dump({"classes":[kind(row["tasks"]) for row in document["classes"]],"buckets":[bucket(row["closure"]) for row in document["buckets"]],"cargo":[closure(row) for row in document["cargo"]]},sys.stdout)
