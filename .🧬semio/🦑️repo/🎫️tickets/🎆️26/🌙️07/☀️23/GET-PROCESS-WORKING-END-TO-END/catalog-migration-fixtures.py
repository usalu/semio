import json,sys,os
DE={"Saw":"Säge","Bench Saw":"Tischsäge","Panel Saw":"Plattensäge","Drill Press":"Ständerbohrmaschine","Cut":"Schnitt","Bore":"Bohrung","Pocket":"Tasche","Kerf":"Schnittfuge","Length":"Länge","Depth":"Tiefe","Diameter":"Durchmesser","Radius":"Radius"}
MDESC={"saw":("A saw for straight cuts.","Eine Säge für gerade Schnitte."),"drill-press":("A drill press for round bores.","Eine Ständerbohrmaschine für runde Bohrungen.")}
CDESC={"cut":("Cuts a straight kerf through the stock.","Schneidet eine gerade Fuge durch das Werkstück."),"bore":("Drills a round bore into the stock.","Bohrt eine runde Bohrung in das Werkstück."),"pocket":("Plunges a round pocket into the stock.","Fräst eine runde Tasche in das Werkstück.")}
DUR={"cut":(2.0,120.0),"bore":(3.0,300.0),"pocket":(4.0,300.0)}
def txt(s):
    return {"en":s,"de":DE[s]}
def machine(m):
    if not isinstance(m.get("label"),str): return m
    out={"id":m["id"],"label":txt(m["label"])}
    d=m.get("description")
    mid=m["id"]
    out["description"]=({"en":d,"de":d} if isinstance(d,str) else None) or (dict(zip(("en","de"),MDESC[mid])) if mid in MDESC else {"en":"A machine for "+m["label"].lower()+" work.","de":"Eine Maschine für "+DE[m["label"]]+"-Arbeiten."})
    out["iconId"]=m["iconId"]
    if "catalogId" in m: out["catalogId"]=m["catalogId"]
    out["capabilities"]=[cap(c) for c in m["capabilities"]]
    return out
def cap(c):
    if isinstance(c.get("label"),dict): return c
    cid=c["id"]
    out={"id":cid,"label":txt(c["label"]),"description":dict(zip(("en","de"),CDESC[cid])),"iconId":c["iconId"],"recipe":c["recipe"],
         "parameters":[{"id":p["id"],"label":txt(p["label"]),"value":p["value"],"unit":"length","min":0.001,"max":5.0,"step":0.001} for p in c["parameters"]],
         "rules":[rule(r,c) for r in c["rules"]],
         "duration":{"setupSeconds":DUR[cid][0],"secondsPerCubicMeter":DUR[cid][1]}}
    return out
def rule(r,c):
    if "kind" not in r: return r
    assert r["kind"]=="min"
    q=r["quantity"];p=r["parameter"]
    return {"id":f"stock-{q}-at-least-{p}","left":{"operand":"stock","quantity":q},"comparison":"atLeast","right":{"operand":"parameter","id":p},"factor":1.0,"margin":r["margin"],"severity":"error","message":{"en":f"The stock {q} must exceed the cutter {p}.","de":f"Die Werkstück-{ {'width':'Breite','depth':'Tiefe','height':'Höhe'}[q] } muss den Fräser-{DE.get(p.capitalize(),p)} überschreiten."}}
def walk(o):
    if isinstance(o,dict):
        if "recipe" in o and "parameters" in o and isinstance(o.get("label"),str):
            o=cap(o)
        if "capabilities" in o and "iconId" in o and "id" in o and "label" in o and "recipe" not in o:
            o=machine(o)
        elif "capabilities" in o and "label" in o and "iconId" in o and isinstance(o["label"],(str,type(None))) and "id" not in o:
            if isinstance(o["label"],str): o["label"]=txt(o["label"])
        if o.get("mutation")=="renameMachine" and isinstance(o.get("newLabel"),str): o["newLabel"]=txt(o["newLabel"])
        if "machine" in o and isinstance(o["machine"],dict): o["machine"]=machine(o["machine"])
        return {k:walk(v) for k,v in o.items()}
    if isinstance(o,list): return [walk(v) for v in o]
    return o
for f in sys.argv[1:]:
    raw=open(f).read()
    d=json.loads(raw)
    c=json.loads(raw)
    n=walk(d)
    if n!=c:
        open(f,"w").write(json.dumps(n,indent=2,ensure_ascii=False)+("\n" if raw.endswith("\n") else ""))
        print("migrated",f[-90:])
