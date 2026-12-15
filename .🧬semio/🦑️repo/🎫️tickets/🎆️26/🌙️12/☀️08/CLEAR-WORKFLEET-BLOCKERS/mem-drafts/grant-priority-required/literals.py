"""Gives every one-line grant literal of the host-capacity tests below `host-capacity` its explicit `priority` (`batch` for operation `command`, `interactive` for every other literal operation) before its `pid`; a literal that spreads another grant or names its operation by an expression is listed and left to the type check. `--dry` writes nothing."""
import os,re,sys
ARGS=[a for a in sys.argv[1:] if not a.startswith("--")]
ROOT=ARGS[0] if ARGS else "/Users/ueli/Documents/semio"
HC=ROOT.rstrip("/")+"/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity"
DRY="--dry" in sys.argv
total=0;left=[]
for base,dirs,files in os.walk(HC):
    dirs[:]=[d for d in dirs if d not in("node_modules",".cache")]
    if "/🧪️tests" not in base and "/tests" not in base and "🧪️tests" not in base:continue
    for name in files:
        if not name.endswith(".ts"):continue
        path=os.path.join(base,name);text=open(path,encoding="utf-8").read();lines=text.split("\n");changed=0
        for i,line in enumerate(lines):
            if "operation:string" not in line and "pid:number" not in line and "admittedAtMs:" in line and "reservedMegabytes:" in line and re.search(r"\bpid:",line) and "priority:" not in line and "HostRequestV1" not in line:
                op=re.search(r'\boperation:"([^"]+)"',line)
                if op is None:
                    at=line.find("operation:")
                    if at<0:left.append((path[len(HC)+1:],i+1));continue
                    depth=0;end=at+len("operation:")
                    while end<len(line) and not(depth==0 and line[end]==","):
                        depth+=line[end] in "([{";depth-=line[end] in ")]}";end+=1
                    expression=line[at+len("operation:"):end]
                    if expression=="request.operation":lines[i]=re.sub(r"\bpid:","priority:request.priority,pid:",line,count=1);changed+=1;continue
                    lines[i]=re.sub(r"\bpid:",'priority:(%s)==="command"?"batch":"interactive",pid:'%expression,line,count=1);changed+=1;continue
                lines[i]=re.sub(r"\bpid:",'priority:"%s",pid:'%("batch" if op.group(1)=="command" else "interactive"),line,count=1);changed+=1
        if changed:
            total+=changed
            if not DRY:open(path,"w",encoding="utf-8").write("\n".join(lines))
print(total,"literals")
for row in left:print("LEFT",*row)
