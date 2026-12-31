"""⚖️ Second pass over the blocker list, 31 December, 21:50: writes the decisions below, one repo call each, and adds them to the evening page. Usage, from the checkout root: python3 -I decide-more-blockers.py <open list as json> [--write]"""
import json,os,subprocess,sys,time
D=os.path.dirname(os.path.abspath(__file__));T={b["id"]:b for b in json.load(open(sys.argv[1]))["blockers"]}
LEAN,READY,FAST,SETS,REMOTE,MINE="26/12/27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS","26/12/27/EVERY-WORKER-READY-AND-SELF-HEALING","26/12/27/FAST-LANDINGS-AND-TESTS","26/12/27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE","26/12/27/RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE","26/12/31/LIVE-IS-WHOLE";A={}
def dup(of,why,ids):
    for i in ids.split():A[i]=("duplicate","",of,why)
def acc(i,p,t,why):A[i]=("accepted",p,t or T[i].get("ticket"),why)
def res(i,why):A[i]=("resolved","",MINE,why)
dup("g1-m18-1334","Judged by the report's text: a light or focused job waits for memory on a busy machine.","g1-m18-1353 g1-m15-706 g1-m18-1354 g1-m15-710 g1-m21-800 g1-m15-712 g1-m15-713 g1-m18-1358 g1-m21-804 g1-m18-1359")
dup("g1-m21-777","Judged by the report's text: a call waits and shows no reason to the caller.","g1-m15-705 g1-m15-709 g1-m21-802")
dup("g1-m01-41","Same cause: no sealed project graph is there, so no project query answers.","g1-m18-1357")
dup("g1-m18-1352","Same kind: a panel worker stalls when it is opened again; the cause is not known.","g1-m18-1355")
acc("g1-m15-707","p2",None,"Owner: energy ticket. The test build of the model editor is over the source limit; its black-box tests need crates of their own.")
acc("g1-m15-714","p1",None,"Owner: energy ticket. A design task: the check of a stored archive can be fooled by a marker inside the payload; it needs the typed reading of the whole archive.")
acc("g1-m21-803","p2",None,"Owner: acoustic ticket. A design task: the STL import must take the file in pieces.")
acc("g1-m21-801","p2",LEAN,"Owner lean-builds. The proof of the compiler volume starts hdiutil and mount again and again; counted, its share of the time not measured.")
acc("g1-m18-1356","p2",READY,"Owner worker-readiness. A frozen source lacks a module it names (peaks), so a free Mac takes no native work.")
acc("g1-m10-1113","p2",SETS,"Owner change-sets. A test was built from two different states of the shared source; the gate of change sets is the lasting answer.")
acc("g1-server-4033","p2",REMOTE,"Owner remote-exec. The installed native command knows an older schema than the server; it needs the next native release, whose publishing is the user's decision.")
acc("g1-server-4118","p2",LEAN,"Owner lean-builds. An unchanged save rewrites the date of every file, so its own test is red on live; measured by the reporter.")
acc("g1-server-4137","p2",REMOTE,"Owner remote-exec. After a healed root list ten Macs withheld cargo until their next round; the probe should run again when a root Cargo.toml changes.")
acc("g1-server-4140","p1",REMOTE,"Owner remote-exec. A restored test program carries the folder of another lane; one test failed by it, found by the reporter, the matching code not read.")
for i in("g1-server-4130","g1-server-4131","g1-server-4134","g1-server-4136"):acc(i,"p2",SETS,"Owner change-sets, who wrote it for the authors named; it is settled when they have answered.")
for i in("g1-server-4138","g1-server-4139"):acc(i,"p3",MINE,"Owner live-is-whole. A note to the author; settled when the list tool's mend has landed.")
acc("g1-server-4123","p3",MINE,"Owner live-is-whole. A question to the owner of the architect plugin; nothing is broken by it.")
res("g1-m21-805","The missing crate came to live on 31 December at 19:52 (raster, 📂️file/🥞️editable). Cargo accepted the hub over live at 21:14:01 with the list and lock that landed at 21:14:30.")
A["g1-server-4127"]=("resolved","",SETS,"Our mistake: the author's workspace line with nine levels is right. Withdrawn by change-sets; g1-server-4134 stands in its place.")
wrong=[i for i in A if i not in T and i!="g1-server-4127"];left=[i for i in T if i not in A];no=[i for i,a in A.items() if a[0]=="accepted" and not a[2]];print(len(A),"not open any more:",wrong,"| without a decision:",left,"| no ticket:",no)
if no or "--write" not in sys.argv:sys.exit(0)
for i in wrong:A.pop(i)
open(D+"/blocker-decisions-evening-2026-12-31.md","a").write("\n## Second pass, 21:50\n\n| Blocker | Decision | Priority | Ticket or duplicate of | Why, owner |\n|---|---|---|---|---|\n"+"".join(f"| {i} | {d} | {p} | {t} | {w} |\n" for i,(d,p,t,w) in A.items()))
for i,(d,p,t,w) in A.items():
    c=["repo","--language=en","blocker"]+(["resolve",i,"--resolution="+w,"--ticket="+t] if d=="resolved" else ["triage",i,"--decision="+d,"--note="+w]+(["--priority="+p] if p else [])+(["--duplicate-of="+t] if d=="duplicate" else ["--ticket="+t]))+["--agent=live-is-whole"]
    r=subprocess.run(c,capture_output=True,text=True,timeout=300);print(time.strftime("%T"),i,d,r.returncode,"" if not r.returncode else (r.stdout+r.stderr)[-200:],flush=True)
