import json,math,copy
F=1.0/48.0
def part(i,x,y,o,locked=False,orient=None,scale=None):
    d3={"origin":o,"meshUrl":"m"}
    if orient is not None:d3["orientation"]=orient
    if scale is not None:d3["scale"]=scale
    return {"id":i,"partKind":"a","2d":{"x":x,"y":y,"locked":locked},"3d":d3}
def vol(i,o,locked=False):
    return {"id":i,"origin":o,"orientation":[0,0,0,1],"scale":[1,1,1],"hidden":False,"locked":locked}
base=json.load(open("🧪️tests/🔣️.json",encoding="utf8"))["base"]
base["parts"]=[part("p1",1,2,[1,2,3],orient=[0,0,0,1],scale=2),part("p2",0,0,[0,0,0]),part("pl",5,6,[7,8,9],locked=True),part('q"x',3,4,[1,1,1]),part("ü:ö",10,20,[2,4,6],scale=[1,2,3])]
base["targetVolumes"]=[vol("v1",[1,2,3]),vol("vl",[4,5,6],True),vol('v"ü:1',[0,0,1])]
B={p["id"]:p for p in base["parts"]};V={v["id"]:v for v in base["targetVolumes"]}
def num(x):return int(x) if float(x).is_integer() else x
def n3(v):return [num(a) for a in v]
def partial(label,ids,total):return {"level":"warning","code":"mutation.partial","text":f"{len(ids)} of {total} target(s) skipped ({label}): "+", ".join(ids)}
def cls(ids,reach):
    s,miss,lock,unr=[],[],[],[]
    for t in ids:
        if t in B:(lock if B[t]["2d"]["locked"] else s).append(t)
        elif t in V:(lock if V[t]["locked"] else (s if reach else unr)).append(t)
        else:miss.append(t)
    return s,miss,lock,unr
def msgs(ids,s,miss,lock,unr,noop):
    m=[]
    if miss:m.append(partial("not in this puzzle",miss,len(ids)))
    if lock:m.append(partial("locked",lock,len(ids)))
    if unr:m.append(partial("target volumes live in the world, not on the board",unr,len(ids)))
    if noop:m.append({"level":"warning","code":"mutation.no-op","text":"no changes to apply"})
    return m
def case(id,kind,ids,payload,reach,fn,exact=True,unproven=False):
    s,miss,lock,unr=cls(ids,reach)
    mut={"mutation":kind,"targets":ids,**payload}
    c={"id":id,"mutation":mut}
    if not s and len(set(ids))==len(ids) and ids:
        c.update(verdict="refused",messages=1,expectedMessages=[{"level":"error","code":"mutation.target-missing","text":f"none of the {len(ids)} target(s) is an unlocked part or target volume this transform reaches"}]);return c
    post={"parts":{},"targetVolumes":{}};inv=[];changed=False
    for p in base["parts"]:
        if p["id"] in s:
            r=fn("part",p)
            if r:
                post["parts"][p["id"]]=r[0];inv+=r[1];changed=True
    if reach:
        for v in base["targetVolumes"]:
            if v["id"] in s:
                r=fn("vol",v)
                if r:post["targetVolumes"][v["id"]]=r[0];inv+=r[1];changed=True
    m=msgs(ids,s,miss,lock,unr,not changed)
    c.update(verdict="admitted",messages=len(m),expectedMessages=m,post=post if changed else {},inverse=inv[::-1] if True else inv)
    if unproven:
        q=[0.0,0.0,0.6816387600233341,0.7316888688738209]
        c["post"]=({"parts":{"p1":{"3d":{"orientation":q}},"p2":{"3d":{"orientation":q}}},"targetVolumes":{"v1":{"orientation":q}}} if "changes" in id else {"parts":{"ü:ö":{"3d":{"orientation":q}}},"targetVolumes":{}})
        c["postNote"]="orientation values taken from the cold run and checked: sin(0.75), cos(0.75)"
    return c
cases={}
def d2(dx,dy):
    def fn(k,r):
        if k!="part":return None
        x,y=r["2d"]["x"],r["2d"]["y"];nx,ny=x+dx,y+dy
        if (nx,ny)==(x,y):return None
        inv=[{"mutation":"movePart2d","id":r["id"],"newX":x,"newY":y}]
        return {"2d":{"x":num(nx),"y":num(ny)}},inv
    return fn
def d3(o):
    def fn(k,r):
        if k=="part":
            x,y=r["2d"]["x"],r["2d"]["y"];nx,ny=x+o[0]/F,y-o[1]/F;og=r["3d"]["origin"];no=[og[i]+o[i] for i in range(3)]
            inv=[];post={}
            if (nx,ny)!=(x,y):inv.append({"mutation":"movePart2d","id":r["id"],"newX":x,"newY":y});post["2d"]={"x":nx,"y":ny}
            if no!=og:inv.append({"mutation":"movePart3d","id":r["id"],"newOrigin":n3(og)});post["3d"]={"origin":n3(no)}
            return (post,inv) if inv else None
        og=r["origin"];no=[og[i]+o[i] for i in range(3)]
        if no==og:return None
        return {"origin":n3(no)},[{"mutation":"moveTargetVolume","id":r["id"],"newOrigin":n3(og)}]
    return fn
def rot(k,r):
    if k=="part":
        og=r["3d"].get("orientation");return {"3d":{}},[{"mutation":"rotatePart3d","id":r["id"],"newOrientation":og}]
    return {},[{"mutation":"rotateTargetVolume","id":r["id"],"newOrientation":r["orientation"]}]
def sc(f):
    def fn(k,r):
        if k=="part":
            s=r["3d"].get("scale");cur=[s]*3 if isinstance(s,(int,float)) else (s if s else [1,1,1])
            if f==[1,1,1]:return None
            nv=[cur[i]*f[i] for i in range(3)]
            return {"3d":{"scale":n3(nv)}},[{"mutation":"scalePart3d","id":r["id"],"newScale":s}]
        if f==[1,1,1]:return None
        cur=r["scale"];nv=[cur[i]*f[i] for i in range(3)]
        return {"scale":n3(nv)},[{"mutation":"scaleTargetVolume","id":r["id"],"newScale":cur}]
    return fn
out=[]
for kind,mk,reach in [("dragSelection2d",lambda:({"dx":10,"dy":-5},d2(10,-5)),False),("dragSelection3d",lambda:({"offset":[1,0,-2]},d3([1,0,-2])),True)]:
    payload,fn=mk()
    out+=[case(kind+"-changes",kind,["p1","q\"x"]+(["v1"] if reach else []),payload,reach,fn),
          case(kind+"-mixed-unknown",kind,["p2","nope"],payload,reach,fn),
          case(kind+"-locked-skipped",kind,["p1","pl","vl"],payload,reach,fn),
          case(kind+"-escaped-ids",kind,["ü:ö",'v"ü:1'],payload,reach,fn),
          case(kind+"-all-unknown",kind,["x","y"],payload,reach,fn)]
out.append(case("dragSelection2d-volume-unreached","dragSelection2d",["p1","v1"],{"dx":1,"dy":1},False,d2(1,1)))
out.append(case("dragSelection2d-noop","dragSelection2d",["p1"],{"dx":0,"dy":0},False,d2(0,0)))
out.append(case("dragSelection3d-noop","dragSelection3d",["p1","v1"],{"offset":[0,0,0]},True,d3([0,0,0])))
for kind,payload,fn,reach,up in [("rotateSelection3d",{"axis":[0,0,1],"angle":1.5},rot,True,True),("scaleSelection3d",{"factors":[2,3,0.5]},sc([2,3,.5]),True,False)]:
    ids=["p1","p2","v1"]
    out+=[case(kind+"-changes",kind,ids,payload,reach,fn,unproven=up),
          case(kind+"-mixed-unknown",kind,["ü:ö","nope","pl"],payload,reach,fn,unproven=up),
          case(kind+"-all-locked",kind,["pl","vl"],payload,reach,fn,unproven=up)]
out.append(case("rotateSelection3d-noop-angle0","rotateSelection3d",["p1","v1"],{"axis":[0,0,1],"angle":0},True,rot,unproven=False))
out[-1]["post"]={};out[-1]["inverse"]=[];out[-1]["messages"]=1;out[-1]["expectedMessages"]=[{"level":"warning","code":"mutation.no-op","text":"no changes to apply"}]
out.append(case("scaleSelection3d-noop","scaleSelection3d",["p1","v1"],{"factors":[1,1,1]},True,sc([1,1,1])))
def refused(id,kind,ids,payload,code,text,level="error"):
    return {"id":id,"mutation":{"mutation":kind,"targets":ids,**payload},"verdict":"refused","messages":1,"expectedMessages":[{"level":level,"code":code,"text":text}]}
for kind,p,t in [("dragSelection2d",{"dx":1,"dy":1},"a drag offset must be finite"),("dragSelection3d",{"offset":[1,0,0]},"a drag offset must be finite"),("rotateSelection3d",{"axis":[0,0,1],"angle":1},"a rotation axis and angle must be finite"),("scaleSelection3d",{"factors":[1,1,1]},"every scale factor must be a finite number greater than 0")]:
    out.append(refused(kind+"-empty",kind,[],p,"mutation.invariant","targets must name at least one id","fatal"))
    out.append(refused(kind+"-duplicate",kind,["p1","p2","p1"],p,"mutation.invariant",'targets must not repeat "p1"',"fatal"))
bad={"dragSelection2d":{"dx":1,"dy":1},"dragSelection3d":{"offset":[1,0,0]},"rotateSelection3d":{"axis":[0,0,1],"angle":1},"scaleSelection3d":{"factors":[1,1,1]}}
texts={"dragSelection2d":"a drag offset must be finite","dragSelection3d":"a drag offset must be finite","rotateSelection3d":"a rotation axis and angle must be finite","scaleSelection3d":"every scale factor must be a finite number greater than 0"}
for kind in bad:
    c=refused(kind+"-not-finite",kind,["p1"],bad[kind],"mutation.invariant",texts[kind],"fatal")
    c["nan"]=True
    out.append(c)
out.append(refused("scaleSelection3d-factor-zero","scaleSelection3d",["p1"],{"factors":[1,0,1]},"mutation.invariant",texts["scaleSelection3d"],"fatal"))
out.append(refused("scaleSelection3d-factor-negative","scaleSelection3d",["p1"],{"factors":[1,1,-2]},"mutation.invariant",texts["scaleSelection3d"],"fatal"))
for c in out:c["exactMessages"]=True
json.dump({"base":base,"cases":out},open("selection-cases.json","w",encoding="utf8"),ensure_ascii=False,indent=1)
print(len(out))
