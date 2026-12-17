"""🐍️ An independent oracle of the work classifier: the same laws in Python (shlex for words, a breadth-first walk for closures), so the TypeScript implementation is checked against another one."""
import json,re,shlex,sys
from pathlib import PureWindowsPath

POLICY={"compilers":{"go","cargo","rustc","rustup","rustdoc","wasm-pack","wasm-bindgen","cc","clang","gcc","g++","swiftc","xcodebuild","gradle","tsc","esbuild","vite","webpack","rollup"},"scripts":("journeys","journeys-"),"buckets":(1,4,16,64)}

def lines(execution):
    if execution["kind"]=="noop":return[]
    found=[]
    if "command" in execution:found.append(execution["command"])
    found+=[entry if isinstance(entry,str) else entry["command"] for entry in execution.get("commands",[])]
    if "program" in execution:found.append(" ".join([execution["program"],*execution.get("args",[])]))
    return found or None

def declared(target):
    work=(target.get("metadata") or {}).get("semio",{}).get("work")
    return isinstance(work,dict) and work=={"version":1,"class":"script"}

def start_no_compiler(command):
    for part in re.split(r"&&|\|\||[;|]",command):
        if any(PureWindowsPath(word.strip(chr(34)+chr(39))).name.casefold().removesuffix(".exe") in POLICY["compilers"] for word in shlex.split(part,posix=False)):return False
    return True

def kind(tasks):
    if not tasks:return"compile"
    for target in tasks.values():
        if target is None:return"compile"
        found=lines(target["execution"])
        if found is None:return"compile"
        if not found:continue
        if not (declared(target) and all(start_no_compiler(line) for line in found)):return"compile"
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

LIGHT={"metadata","tree","locate-project","generate-lockfile","update","fmt","pkgid","verify-project","read-manifest","search","version","help"}

def subcommand(arguments):
    if "--" not in arguments:return None
    for word in arguments[arguments.index("--")+1:]:
        if not word.startswith(("-","+")):return word
    return None

document=json.load(open(sys.argv[1],encoding="utf8"))
json.dump({"classes":[kind(row["tasks"]) for row in document["classes"]],"buckets":[bucket(row["closure"]) for row in document["buckets"]],"cargo":[closure(row) for row in document["cargo"]],"subcommands":[[subcommand(row["arguments"]),subcommand(row["arguments"]) in LIGHT] for row in document["subcommands"]]},sys.stdout)
