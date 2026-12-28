import json
exec(open('/private/tmp/claude-501/s/246139639898/scratchpad/ca/scan.py').read())
P=D+"/🗿️artifacts/🖍️drawing/"; A=P+"🏅️standards/🔖️1/🪆️subsets/✳️any/"; H=P+"🔨️modules/🏠️host/🧰️owned/"
enum=open(R+A+"🧬️schema/🧬️mutations/🦀️.rs",encoding='utf-8').read()
body=enum[enum.index("pub enum DrawingMutation {"):]; body=body[:body.index("\n}")]
VARIANTS=re.findall(r"^\s+([A-Z]\w+)\(",body,re.M)
RET=A+"🧬️schema/🧬️mutations/🧳️retained/"
FILES=[A+"✏️editor/🔀️rebase/🦀️.rs",A+"✏️editor/🔀️rebase/🖼️images/🦀️.rs",P+"✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/🎯️tool-context/🦀️.rs",
 H+"🧩️mutation-candidate/🦀️.rs",H+"🔏️digest/🧾️mutation-digest/🦀️.rs",H+"🪜️candidate-step/🦀️.rs",RET+"↩️inverse/🦀️.rs",RET+"🔺️decision/🦀️.rs"]
PLAIN=re.compile(r"^(?:&)?DrawingMutation::(\w+)\s*(?:\(\s*(?:_|\w+)\s*\))?$")
def covered(pattern):
    got=set()
    for part in pattern.split("|"):
        m=PLAIN.match(part.strip())
        if m: got.add(m.group(1))
    return got
def rest(done): return [v for v in VARIANTS if v not in done]
def spell(names): return "|".join(f"DrawingMutation::{v}(_)" for v in names)
edits=[]; kept=[]; current={}; SPELLED=[]
def emit(f,i,j,new,note):
    s=current[f]; a,b=i,j
    while s.count(s[a:b])!=1:
        a=max(0,a-12)
        if a==0: b=min(len(s),b+12)
    edits.append({"id":str(len(edits)+1),"file":f,"find":s[a:b],"replace":s[a:i]+new+s[j:b],**({"note":note} if note else {})})
    current[f]=s[:i]+new+s[j:]
def wanted(f,src):
    out=[]
    for _,k,a,b,m in matches(src):
        all_arms=arms(m,a,b); pats=[src[x:y].strip() for x,y,_,_ in all_arms]
        direct=sum(1 for p in pats if p.lstrip("(& ").startswith("DrawingMutation::"))
        if not direct: continue
        for x,y,bs,be in all_arms:
            pattern=src[x:y].strip()
            if pattern!="_": continue
            text=src[bs:be].strip()
            if text.startswith("unreachable!") and direct<5: continue
            done=set()
            for p,(u,v,_,_) in zip(pats,all_arms):
                if " if " not in p: done|=covered(p)
            tuple_=src[k:a].replace("match","",1).strip().startswith("(")
            names=rest(done); out.append((x,y,names,tuple_,src[k:a].strip()))
    for k in re.finditer(r"matches!\s*\(",mask(src)):
        e=close(mask(src),k.end()-1); inner=src[k.end():e]
        if inner.count("DrawingMutation::")>=5:
            d=0
            for at,c in enumerate(inner):
                if c in OPEN: d+=1
                elif c in CLOSE: d-=1
                elif c=="," and d==0: break
            out.append(("matches",k.start(),e+1,inner[:at].strip(),inner[at+1:].strip()))
    return out
for f in FILES:
    current[f]=open(R+f,encoding='utf-8').read()
    total=len(wanted(f,current[f])); 
    for n in range(total):
        # one site at a time, recomputed on the changed text; sites already explicit drop out
        todo=wanted(f,current[f])
        if not todo: break
        site=todo[0]
        if site[0]=="matches":
            _,i,j,value,pattern=site
            done=set()
            for part in pattern.split("|"): done|=covered(part)
            pattern=pattern.rstrip(",").strip()
            done=set().union(*[covered(p) for p in pattern.split("|")])
            new=f"match {value} {{ {pattern} => true, {spell(rest(done))} => false }}"
            s=current[f]
            if not (s[:i].rstrip().endswith("if") and s[j:].lstrip().startswith("{")): new="("+new+")"
            SPELLED.append((f,new));emit(f,i,j,new,"was matches!: a new mutation has to say which side it is on")
        else:
            x,y,names,tuple_,head=site
            if not names: raise SystemExit(("dead catch-all",f,head))
            new=spell(names)
            if tuple_: new="("+new+",_)"
            SPELLED.append((f,new));emit(f,x,y,new,None)
def remaining():
    out=[]
    for f in files({}):
        if "🧪️tests" in f: continue
        s=current.get(f) or open(R+f,encoding='utf-8').read()
        if "DrawingMutation" not in s: continue
        for _,k,a,b,m in matches(s):
            all_arms=arms(m,a,b)
            if not any("DrawingMutation::" in s[x:y] for x,y,_,_ in all_arms): continue
            for x,y,bs,be in all_arms:
                if s[x:y].strip()=="_": out.append((f.split("drawing/")[-1].replace("🏅️standards/🔖️1/🪆️subsets/",""),s.count("\n",0,k)+1,re.sub(r"\s+"," ",s[bs:be])[:60]))
    return out
T=R+".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/COMPLETE-DRAW-VECTOR-EDITING-EXPERIENCE/"
json.dump({"plan":"🔤️fonts-plan.md","owner":"Draw: text","after":[],"complete":True,"edits":edits,"open":[]},open(T+"🧾️edits/explicit-mutation-arms.json","w",encoding="utf-8"),ensure_ascii=False,indent=1)
pickle.dump(VARIANTS,open("/private/tmp/claude-501/s/246139639898/scratchpad/ca/variants.pkl","wb"))
print(len(VARIANTS),"variants",len(edits),"edits")
left=remaining()
from collections import Counter
print(Counter((f,b) for f,_,b in left))

json.dump(SPELLED,open("/private/tmp/claude-501/s/246139639898/scratchpad/pb/spelled.json","w"),ensure_ascii=False)
