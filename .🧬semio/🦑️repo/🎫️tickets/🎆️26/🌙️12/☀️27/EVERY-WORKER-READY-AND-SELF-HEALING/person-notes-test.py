"""🧪️ Tries person-notes.py in a scratch folder with rows in the form of healer-never-resets-stage and a stand-in board: one entry per Mac and cause, also from two healers and a day later; nothing for other rows, a half-written line waits, a refused entry is tried again. Usage: person-notes-test.py"""
import json,os,subprocess,sys,tempfile
H=os.path.dirname(os.path.abspath(__file__))
with tempfile.TemporaryDirectory() as d:
    a=d+"/audit";os.mkdir(a);open(d+"/board.py","w").write("import sys,os\nn=len(open(%r).read().split('\\0')) if os.path.exists(%r) else 0\nopen(%r,'a').write(sys.argv[3]+'\\0')\nif n==0:sys.exit('board down')\nprint('reported blocker g1-server-%%d'%%n)\n"%((d+"/calls",)*3))
    def row(healer,peer,key,at,**k):return json.dumps({"version":1,"atMs":at,"healer":healer,"peer":peer,"action":"rebaseline","outcome":"refused","notice":{"key":key,"params":{},"en":peer+": needs a person. "+key,"de":peer+": braucht einen Menschen. "+key},**k},separators=(",",":"))+"\n"
    def run():
        p=subprocess.run([sys.executable,H+"/person-notes.py","1",d+"/log","--audit="+a,"--state="+d+"/state.json","--board="+sys.executable+" "+d+"/board.py","--once"],capture_output=True,text=True);assert p.returncode==0,p.stderr;return [l.split(" ",2)[2] for l in p.stdout.splitlines()]
    P={"detail":{"needsPerson":True}};one=row("g1-m01","g1-m04","heal.reset-needed-stale",1e12,**P)
    open(a+"/g1-m01.jsonl","w").write(row("g1-m01","g1-m04","heal.held",1e12)+one+row("g1-m01","g1-m09","heal.held",1e12,detail={"needsPerson":False}));open(a+"/._g1-m01.jsonl","w").write(one);open(a+"/g1-m02.jsonl","w").write(row("g1-m02","g1-m04","heal.reset-needed-stale",1e12+5,**P)+row("g1-m02","g1-m09","heal.restart-needed",1e12,**P)[:-20])
    r=run();assert len([x for x in r if x.startswith("NOTE")])==1 and "BOARD DID NOT TAKE" in r[1],r
    r=run();assert r==["ENTRY g1-m04|heal.reset-needed-stale reported blocker g1-server-2"] or len(r)==1 and r[0].startswith("ENTRY g1-m04"),r
    half=row("g1-m02","g1-m09","heal.restart-needed",1e12,**P);open(a+"/g1-m02.jsonl","a").write(half[-20:]);open(a+"/g1-m01.jsonl","a").write(row("g1-m01","g1-m04","heal.reset-needed-stale",1e12+9e7,**P)+row("g1-m01","g1-m04","heal.reset-needed",1e12+9e7,**P))
    r=run();assert sorted(x.split(" ")[0] for x in r)==["ENTRY","ENTRY","NOTE","NOTE"] and sum("g1-m09" in x for x in r)==2,r
    assert run()==[];print("green: 4 runs,",len(open(d+"/calls").read().split("\0"))-1,"calls of the board")
