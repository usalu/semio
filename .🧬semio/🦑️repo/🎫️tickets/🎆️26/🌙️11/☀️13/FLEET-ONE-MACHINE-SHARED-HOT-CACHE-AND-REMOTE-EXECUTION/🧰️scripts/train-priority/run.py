"""🚦️ Keeps the landing train ahead of agent work on this host: every 60 s, compute leaves (tsc, bun test, cargo, rustc, clang, ld; never plain `repo` CLIs, whose niceness every spawned sidecar inherits) that do not descend from the train runner or a land script are reniced to 15; train descendants and fleet infrastructure (cache server, pool, remote-execution sidecars and their children) are left at their own niceness. usage: python3 run.py [interval]"""
import os,re,subprocess,sys,time
HEAVY=("bun","tsc","node","cargo","rustc","cp","git","Python","python3","clang","ld")
TRAIN=("runq2.sh","runq3.sh","land-batch","land1","repo land")
LEAF=re.compile(r"tsc\.js|/tsc( |$)|bun test|/(cargo|rustc|clang|ld|cc1plus)( |$)|^cargo |^rustc ")
INFRA=re.compile(r"/semio/ (cache|pool)( |$)|remote-execution|sidecar|/semio/ [a-z-]*serve")
def snap():
    out=subprocess.run(["ps","-axwwo","pid=,ppid=,nice=,args="],capture_output=True,text=True).stdout.splitlines()
    rows={}
    for l in out:
        p=l.split(None,3)
        if len(p)<4:continue
        rows[int(p[0])]=(int(p[1]),int(p[2]),os.path.basename(p[3].split(" ")[0]),p[3])
    return rows
def train(pid,rows,memo):
    seen=[]
    while pid in rows and pid>1:
        if pid in memo:break
        seen.append(pid)
        if any(t in rows[pid][3] for t in TRAIN):memo.update({s:True for s in seen});return True
        pid=rows[pid][0]
    v=memo.get(pid,False);memo.update({s:v for s in seen});return v
while True:
    rows=snap();memo={};n=0
    for pid,(pp,ni,comm,args) in rows.items():
        if ni>=15 or not LEAF.search(args) or pid==os.getpid():continue
        if INFRA.search(args) or INFRA.search(rows.get(pp,(0,0,'',''))[3]):continue
        if not train(pid,rows,memo):
            try:os.setpriority(os.PRIO_PROCESS,pid,15);n+=1
            except OSError:pass
    if n:print(time.strftime("%H:%M:%S"),"reniced",n,flush=True)
    time.sleep(int(sys.argv[1]) if len(sys.argv)>1 else 60)
