#!/usr/bin/env python3
"""📋 Lists which folders below ~/.local/share/semio/bounded-mirrors nobody uses any more; reads only. A folder is free to clear when all hold: older than two hours (its own birth and its last change), no process stands in it, holds a file of it open or names it in its command, no waiting light or slot run names its stage, it is no lasting copy (`turn-<digit>`), no tool (`types7-tool`), and it is known as a test copy: links into the checkout lie in it and its name is a stage's or begins with `.gone-`. Everything else is named with the reason. Usage: copies-unused.py <list to write>"""
import os,re,subprocess,sys,time
H=os.path.expanduser("~/.local/share/semio/");B=os.path.realpath(H+"bounded-mirrors");L=os.path.realpath(os.path.expanduser("~/Documents/semio"));now=time.time()
sh=lambda *a:subprocess.run(a,capture_output=True).stdout.decode("utf8","replace")
commands=[l for l in sh("ps","-axww","-o","command=").split("\n") if "copies-unused.py" not in l and "copies-clear" not in l]
held=set()
for l in sh("lsof","-n","-P","-w","-F","n","-u",str(os.getuid())).split("\n"):
    if l.startswith("n"+B+"/"):held.add(l[1+len(B)+1:].split("/")[0])
queue="".join(open(H+"hub-slots/queue/"+n,encoding="utf8",errors="replace").read() for n in os.listdir(H+"hub-slots/queue") if not n.startswith("."))
free=[];kept={}
def why(n):
    p=B+"/"+n
    if os.path.islink(p) or not os.path.isdir(p):return "no folder"
    if re.fullmatch(r"turn-\d",n):return "lasting copy"
    if n.startswith("types7-tool"):return "tool of the type check"
    s=os.lstat(p)
    if now-max(s.st_birthtime,s.st_mtime)<7200:return "younger than two hours"
    if n in held:return "a process holds it"
    base=re.sub(r"^\.gone-","",n);base=re.sub(r"-\d{4,}$","",base);base=re.sub(r"^types7-before-","",base)
    if any(B+"/"+n in c or "bounded-mirrors/"+n in c for c in commands):return "named by a running command"
    if any(re.search(r"(?:^|[ /])"+re.escape(x)+r"(?:$|[ /])",c) for c in commands for x in {base,base+"-stage"}) and not n.startswith(".gone-"):return "its stage is running or waiting"
    if base in queue:return "named in the slot's queue"
    links=sum(1 for e in os.scandir(p) if e.is_symlink() and os.readlink(e.path).startswith(L+"/"));own=os.path.isfile(p+"/package.json")
    known=n.startswith(".gone-") or os.path.isfile(H+base+"/stage.json") or os.path.isfile(H+base+"-stage/stage.json")
    if not links:return "no link into the checkout: not known as a test copy"
    if not known:return "no stage of this name"
    return None
for n in sorted(os.listdir(B)):
    r=why(n)
    if r is None:free.append(n)
    else:kept.setdefault(r,[]).append(n)
open(sys.argv[1],"w",encoding="utf8").write("".join(B+"/"+n+"\n" for n in free))
print(len(free),"free to clear, written to",sys.argv[1])
for r,a in kept.items():print(len(a),"kept:",r,"|",", ".join(a[:7])[:300])
