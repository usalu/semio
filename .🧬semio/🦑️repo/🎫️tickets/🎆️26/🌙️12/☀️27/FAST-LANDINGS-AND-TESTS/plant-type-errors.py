#!/usr/bin/env python3
"""🌱 Lays the check-only stage `types-planted-CHECK-ONLY-stage`: live's snapshot convergence module with two planted type errors, one in the file itself, one that only shows where the function is called (its parameter accepts a marked number only, its own body stays right). The light type check must report both, else it finds nothing. With `--judge <log>`: exit 0 when the log names both and nothing else."""
import hashlib,json,os,re,sys
L=os.path.expanduser("~/Documents/semio/");S=os.path.expanduser("~/.local/share/semio/types-planted-CHECK-ONLY-stage/");B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/";F=B+"🎚️convergence/🟦️.ts"
if sys.argv[1:2]==["--judge"]:
    new=re.findall(r"^NEW (.+?):(\d+):\d+ (TS\d+) (.*)$",open(sys.argv[2],encoding="utf8").read(),re.M);own=[n for n in new if n[0]==F and n[2]=="TS2322"];call={n[0] for n in new if n[2]=="TS2345" and "planted" in n[3]};other=[n for n in new if n not in own and not(n[2]=="TS2345" and "planted" in n[3])]
    print(len(own),"in the changed file; callers:",sorted(c[-60:] for c in call),"; others:",[(o[0][-60:],o[1],o[2],o[3][:90]) for o in other]);sys.exit(0 if len(own)==1 and B+"🟦️.ts" in call and not other else 1)
t=open(L+F,encoding="utf8").read();a="attempts:number):Readonly<";assert t.count(a)==1
os.makedirs(os.path.dirname(S+"tree/"+F),exist_ok=True);open(S+"tree/"+F,"w",encoding="utf8").write(t.replace(a,"attempts:number&{readonly planted:true}):Readonly<")+'\nexport const plantedInTheFile:number="text";\n')
d=json.load(open(os.path.expanduser("~/.local/share/semio/joint-types-3-CHECK-ONLY-stage/stage.json")));json.dump({**d,"id":"types-planted-CHECK-ONLY-stage","title":"CHECK ONLY, never landed: two planted type errors","bases":{F:hashlib.sha256(t.encode()).hexdigest()},"deletes":[]},open(S+"stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1);print("laid",S)
