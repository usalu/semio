#!/usr/bin/env python3
"""🩺️ The cases of the guard on text files in `apply-stage.py`: still-refused-cases.py <apply-stage.py>. Lays small check-only stages, asks the program without `--write`, removes them again."""
import hashlib,json,os,re,shutil,subprocess,sys
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");W="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/";P=W+"🧩️change-group/📖️texts/🔣️.json";R=W+"🛡️resilience/🟦️.ts";H=W+"🔁️replica/🩹️pending-restores/🧬️schema/🔣️.json"
read=lambda p:open(p,encoding="utf8").read();sha=lambda t:hashlib.sha256(t.encode()).hexdigest()
live=json.loads(read(L+P));text=lambda d:json.dumps(d,ensure_ascii=False,indent=1)+"\n"
flat={k:v for k,v in live.items() if isinstance(v,dict) and {"en","de"}<=set(v)}
whole={"languages":["en","de"],"messages":{"one":{"en":"a word","de":"ein Wort"}}}
cases=[("today's text with a blank line more",{P:read(L+P)+"\n"},True),("the text of step 2 of the gate",{P:read(S+"gate-mended-landing-2-stage/tree/"+P)},True),("a repaired text",{P:text(whole)},False),("a text that is no JSON",{P:"{"},False),("a stage that changes the rule too",{P:read(L+P)+"\n",R:read(L+R)+"\n"},False),("another guarded file, a schema",{H:read(L+H)+"\n"},False)]
bad=0
for i,(name,files,goes) in enumerate(cases):
    n=f"still-refused-case-{os.getpid()}-{i}-CHECK-ONLY-stage"
    try:
        for p,t in files.items():os.makedirs(os.path.dirname(S+n+"/tree/"+p),exist_ok=True);open(S+n+"/tree/"+p,"w",encoding="utf8").write(t)
        json.dump(dict(version=1,id=n,lane="agent",title="CHECK ONLY, a case of the guard",bases={p:sha(read(L+p)) for p in files},deletes=[]),open(S+n+"/stage.json","w"))
        out=subprocess.run([sys.executable,"-I",sys.argv[1],n],capture_output=True,text=True,cwd=L,timeout=150).stdout
        stopped="STOP: protected files" in out;ok=stopped is not goes;bad+=not ok
        print("right" if ok else "WRONG","|",name,"|","stopped by the guard" if stopped else "passes the guard","|",next((l.split("| ",1)[1] for l in out.split("\n") if l.startswith("GUARDED TEXT")),"not asked"))
        if not ok:print(out[-600:])
    finally:shutil.rmtree(S+n,ignore_errors=True)
sys.exit(bad)
