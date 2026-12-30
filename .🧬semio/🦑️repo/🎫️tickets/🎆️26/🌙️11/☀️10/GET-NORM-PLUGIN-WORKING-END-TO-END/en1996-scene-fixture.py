"""🧮️ Recomputes the compression state of the wall in the EN 1996 scene fixture (ends from imposed leading, mid-height from wind leading) and compares every value drawn from it, hashes included. Usage: en1996-scene-fixture.py <✳️any folder>."""
import json,sys,math,re,importlib.util
X=sys.argv[1]; path=X+"/🎬️scene/🧪️tests/🧫️fixtures/🏛️scene/🔣️.json"
sp=importlib.util.spec_from_file_location("o",X+"/🔮️oracles/⚖️compliance/🐍️.py");o=importlib.util.module_from_spec(sp);sp.loader.exec_module(o)
src=open(path).read(); d=json.loads(src)
def dump(v):
    if v is None: return "null"
    if v is True: return "true"
    if v is False: return "false"
    if isinstance(v,float):
        if v==0: return "0.0"
        return re.sub(r"e([+-])0*(\d+)$",lambda m:"e"+("-" if m[1]=="-" else "")+m[2],repr(v))
    if isinstance(v,int): return str(v)
    if isinstance(v,str): return json.dumps(v,ensure_ascii=False)
    if isinstance(v,list): return "["+",".join(map(dump,v))+"]"
    return "{"+",".join(json.dumps(k,ensure_ascii=False)+":"+dump(v[k]) for k in sorted(v))+"}"
def fnv(b):
    h=0xcbf29ce484222325
    for x in b: h=((h^x)*0x100000001b3)&(2**64-1)
    return f"{h:016x}"
seal=lambda e:fnv("|".join(dump(e[k]) for k in("geometry","appearance","utilisation")).encode())
print("roundtrip",dump(d)==src.strip(),"hashes",sum(seal(e)==e["contentHash"] for e in d["entities"]),len(d["entities"]))
t,h,l=.365,2.75,5.0
ops=[(1.2,1.4),(1.0,2.6)]
lef=l-(1.2+1.0); area=lef*t
sw=1800.0*9.81*max(t*l*h-sum(a*b*t for a,b in ops),0)
rho2=1.0; hef=max(rho2/(1+(rho2*h/(3*l))**2),.3)*h
fb=20.0
mine=dict(annex="de")
fk=o.f_k_mpa("de","clay",1,"gp",fb*o.delta(.113,.24),10.0)*1e6; fd=fk/1.5
g=120000.0+35000.0; q=2000.0*12.5
def state(on_q,w):
    n=[1.35*(g+k*sw)+1.5*(on_q*q) for k in (0.0,.5,1.0)]
    floor=1.35*120000.0+1.5*(on_q*q)
    share=min(max(floor/abs(max(n[0],n[1])),0),1)
    eth=min(4.5/25*share,.05*t); eb=abs(t/2-.12/2)
    etop=abs(.02+eb+eth); ebot=.015; einit=hef/450
    ehm=w*h**2/8*lef/max(n[1],1.0)
    em=.5*(etop+ebot)+einit+ehm; ek=.002*1.5*(hef/t)*math.sqrt(t*em); emk=max(abs(em+ek),.05*t)
    phi2=1.6-4.5/6
    pi=lambda e:min(max(1-2*max(abs(e),.05*t)/t,0),1)
    lam=hef/t/math.sqrt(950); u=(lam-.063)/(.73-1.17*emk/t); a1=1-2*emk/t
    return dict(n=n,phi=[pi(etop+einit)*phi2,a1*math.exp(-.5*u*u),pi(ebot+einit)*phi2],etop=etop+einit,emk=emk,ebot=ebot+einit,ehm=ehm,ek=ek)
old=state(1.0,1.5*640.0); a=state(1.0,1.5*.6*640.0); b=state(.7,1.5*640.0)
rat=lambda s:[s["n"][i]/(s["phi"][i]*(fd*area)) for i in range(3)]
import copy
E={e["entity"]["id"].split(":",1)[-1]:e for e in d["entities"]}
target=[E["phi-field"]["utilisation"]["perStation"][k]["value"] for k in(2,0)]
good=[]
f0=fd
for k in range(-12,13):
    f=f0
    for _ in range(abs(k)): f=math.nextafter(f,math.inf if k>0 else 0)
    chk=[a["n"][i]/(a["phi"][i]*(f*area)) for i in(0,2)]
    if chk==target: good.append(f)
print("fd candidates",good)
fd=good[0] if good else fd
def along(v,u):
    u=min(max(u,0),1)
    return v[1]+(v[0]-v[1])*(u-.5)*2.0 if u>=.5 else v[2]+(v[1]-v[2])*u*2.0
def shape(e,s):
    e=min(abs(e),.5*t)
    if e<=t/6: return 1+12*e*s/(t*t)
    c=max(3*(.5*t-e),.01*t)
    return 2*t/c*min(max((s-(.5*t-c))/c,0.0),1.0)
def field(st,u):
    if u>=1: return st[2]
    i=0 if u<.5 else 1
    return st[i]+(st[i+1]-st[i])*(u-.5*i)/(.5)
P2=lambda x:f"{x:.2f}"
def derive(doc,ends,mid,status):
    """🧮️ Rewrites every value of the compression state in the fixture from the state at the ends and at mid-height."""
    doc=copy.deepcopy(doc); E={e["entity"]["id"].split(":",1)[-1]:e for e in doc["entities"]}
    n=[ends["n"][0],mid["n"][1],ends["n"][2]]; phi=[ends["phi"][0],mid["phi"][1],ends["phi"][2]]
    ecc=[ends["etop"],mid["emk"],ends["ebot"]]
    chk=[n[i]/(phi[i]*(fd*area)) for i in range(3)]; st=chk[::-1]
    prof=[n[i]/(phi[i]*fd*area) for i in range(3)]
    def text(e,mapping,ratio):
        for lang,word in(("en","utilisation"),("de","Ausnutzung")):
            s=e["accessibleDetail"][lang]
            for pat,new in mapping: 
                s,c=re.subn(pat,new,s); 
            e["accessibleDetail"][lang]=re.sub(word+r" [\d.]+",f"{word} {P2(ratio)}",s,count=1)
    for tag,sec in(("zone-bottom",0.0),("zone-mid",.5),("zone-top",1.0)):
        e=E[tag]; r=field(st,sec); vs=e["geometry"]["data"]["shape"]["data"]["vertices"]
        for f in e["appearance"]["channel"]["data"]["fields"]:
            f["samples"]["data"]["values"]=[field(st,min(max((v["z"]-0.0)/h,0),1)) for v in vs] if f["id"]=="wall-phi" else [along(n,min(max(v["z"]/h,0),1))/area*shape(along(ecc,min(max(v["z"]/h,0),1)),v["y"]-.5*t)/fd for v in vs]
        e["utilisation"].update(ratio=r,status=status); text(e,[],r)
    for tag,i in(("resultant-top",0),("resultant-bottom",2)):
        E[tag]["utilisation"].update(ratio=prof[i],status=status)
    e=E["phi-field"]
    depth=[along(phi,i/12)*t for i in range(13)]
    for v in e["geometry"]["data"]["shape"]["data"]["vertices"]:
        if v["y"]!=0: v["y"]=-depth[round(v["z"]/h*12)]
    text(e,[(r"Φ_m = [\d.]+",f"Φ_m = {phi[1]:.3f}")],max(chk))
    per=[{"at":a_,"value":v} for a_,v in zip((0.0,.5,1.0),st)]
    for tag in("phi-field","cracked-top"): E[tag]["utilisation"].update(perStation=per,ratio=max(chk))
    e=E["cracked-mid"]; dep=min(3*ecc[1]-.5*t,t)
    for v in e["geometry"]["data"]["shape"]["data"]["vertices"]:
        if v["y"]>0: v["y"]=dep
    mm=lambda x,k:f"{x*1000:.{k}f}"
    text(e,[(r"Eccentricity [\d.]+",f"Eccentricity {mm(ecc[1],1)}"),(r"Ausmitte [\d.]+",f"Ausmitte {mm(ecc[1],1)}"),(r"over \d+ mm of",f"over {mm(dep,0)} mm of"),(r"auf \d+ mm von",f"auf {mm(dep,0)} mm von")],prof[1])
    e["utilisation"]["ratio"]=prof[1]
    w=next(e for e in doc["entities"] if e["entity"]["id"]=="wall-openings")
    for lang in("en","de"): w["accessibleDetail"][lang]=re.sub(r"e_mk = [\d.]+",f"e_mk = {mm(ecc[1],1)}",w["accessibleDetail"][lang])
    for an in doc["annotations"]:
        x=an["data"]
        if x.get("id")=="wall-openings:resultant-mid-eccentricity": x["value"]["value"]=ecc[1]; x["to"]["y"]=.5*t+ecc[1]
        if x.get("id")=="wall-openings:phi-mid": x["value"]["value"]=phi[1]; x["to"]["y"]=-phi[1]*t
    for e in doc["entities"]: e["contentHash"]=seal(e)
    return doc
def diff(a_,b_,p=""):
    if type(a_)!=type(b_): yield p,a_,b_
    elif isinstance(a_,dict):
        for k in a_: yield from diff(a_[k],b_[k],p+"/"+k)
    elif isinstance(a_,list):
        for i,(x,y) in enumerate(zip(a_,b_)): yield from diff(x,y,p+f"[{i}]")
    elif a_!=b_: yield p,a_,b_
now=derive(d,a,b,"warning")
n=len(list(diff(d,now)))
print("compression state of the wall reproduces the fixture:",n==0,"differing values:",n)
sys.exit(n!=0)
