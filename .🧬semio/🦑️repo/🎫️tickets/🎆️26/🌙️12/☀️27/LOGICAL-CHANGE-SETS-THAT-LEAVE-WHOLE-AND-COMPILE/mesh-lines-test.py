"""🧪️ mesh_lines.py against a pretended `--lines` process: the five cases of mesh-ask-test.py over the pipe, then a process that dies in the middle (once: asked again on a new one; always: given up). No machine is asked and the real turn file is not touched. Usage: python3 -I mesh-lines-test.py"""
import os,sys,tempfile
FAKE=r'''
import json,os,sys
mode,folder=sys.argv[1],sys.argv[2];open(folder+"/starts","a").write("x");count=0
for text in sys.stdin:
    q=json.loads(text);part=q["input"]["paths"];count+=1;rows=lambda names:[{"path":p} for p in names]
    open(folder+"/asked","a").write("x");total=os.path.getsize(folder+"/asked")
    if mode=="dies-always" or mode=="dies-once" and total==3:sys.stdout.write('{"id":');sys.exit(9)
    if mode=="silent" or mode=="flaky" and total%2:print(json.dumps({"id":q["id"],"status":2,"refusal":"x","error":"x"}),flush=True);continue
    result={"rows":rows(part[:7]),"rest":part[7:]} if mode in("short","dies-once") else {"rows":[],"rest":part} if mode=="nothing" else {"rows":rows(p for p in part if mode!="lost" or p!="f3")}
    print(json.dumps({"id":q["id"],"status":0,"answer":{"ok":True,"result":result,"target":q["origin"]}}),flush=True)
'''
here=os.path.dirname(os.path.abspath(__file__));folder=tempfile.mkdtemp(prefix="mesh-lines-");open(folder+"/fake.py","w").write(FAKE)
ns={};exec(open(os.path.join(here,"mesh_lines.py"),encoding="utf8").read(),ns);ask,Incomplete=ns["ask"],ns["Incomplete"];ns.update(CHECKOUT=folder,LOCK=folder+"/lock",PAUSE=0);P=[f"f{i}" for i in range(500)]
def use(mode):
    ns["close"]()
    for f in("starts","asked"):open(folder+"/"+f,"w").close()
    ns["COMMAND"]=[sys.executable,"-I",folder+"/fake.py",mode,folder]
count=lambda f:os.path.getsize(folder+"/"+f)
use("short");assert [len(ask("m20","read",P)),count("asked"),count("starts")]==[500,72,1]
for mode in("silent","nothing"):
    use(mode)
    try:ask("m20","read",P);raise SystemExit("did not fail")
    except Incomplete as e:assert "500 of 500" in str(e)
    rows,left=ask("m20","read",P,partly=True);assert (rows,len(left),count("starts"))==([],500,1)
use("flaky");assert len(ask("m20","read",P))==500
use("lost")
try:ask("m20","read",P);raise SystemExit("did not fail")
except Incomplete as e:assert "1 of 500" in str(e)
use("dies-once");assert [len(ask("m20","read",P)),count("asked"),count("starts")]==[500,73,2]
use("dies-always")
try:ask("m20","read",P);raise SystemExit("did not fail")
except Incomplete as e:assert "died twice" in str(e) and count("starts")==2
rows,left=ask("m20","read",P,partly=True);assert (rows,len(left))==([],500)
ns["close"]();print("6 cases pass")
