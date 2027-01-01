"""🧪️ The rules of copy-still-live.py in small folders of its own, HOME pointing there: usage: python3 -I copy-still-live-test.py <the program to try>"""
import os,subprocess,sys,tempfile,time
def case(changed,sure=True):
    with tempfile.TemporaryDirectory() as h:
        C=h+"/copy";L=h+"/Documents/semio";S=h+"/stage";files={"a/b/c/m/🧪️tests/run.ts":1,"a/b/c/m/🧪️tests/fixture.json":1,"a/b/c/used.ts":1,"x/y/z/n/🧪️tests/named.ts":0,"x/y/z/n/🧪️tests/beside-named.json":None,"x/y/z/late.ts":0,"p/q/r/s/mine.ts":1,"p/q/r/s/in-my-module.ts":0}
        for root in(C,L):
            for f in files:os.makedirs(os.path.dirname(root+"/"+f),exist_ok=True);open(root+"/"+f,"w").write("old")
        os.makedirs(S+"/tree/p/q/r/s");open(S+"/tree/p/q/r/s/mine.ts","w").write("new")
        began=time.time()-1
        if changed:open(L+"/"+changed,"w").write("changed")
        open(h+"/l","w").writelines(f+"\n" for f,v in files.items() if v is not None)
        if sure:open(h+"/l.sure","w").writelines(f+"\n" for f,v in files.items() if v==1)
        r=subprocess.run([sys.executable,"-I",sys.argv[1],S,C,str(began),h+"/l"],capture_output=True,text=True,env={**os.environ,"HOME":h});return r.returncode,r.stdout
want=[(None,True,0),("a/b/c/m/🧪️tests/run.ts",True,1),("a/b/c/m/🧪️tests/fixture.json",True,1),("a/b/c/used.ts",True,1),("p/q/r/s/in-my-module.ts",True,1),("x/y/z/late.ts",True,0),("x/y/z/n/🧪️tests/named.ts",True,0),("x/y/z/n/🧪️tests/beside-named.json",True,0),("x/y/z/n/🧪️tests/named.ts",False,1),("x/y/z/n/🧪️tests/beside-named.json",False,1)]
bad=0
for f,s,w in want:
    c,o=case(f,s);ok=c==w and (w or not f or os.path.basename(f) in o);bad+=not ok;print("ok " if ok else "NO ",f or "nothing changed","| with the sure list" if s else "| without it","| exit",c,"wanted",w)
sys.exit(1 if bad else 0)
