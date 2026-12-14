import json,sys,math

G=2**30
P=dict(unit=G,floor=8*G,free=8*G,pct=25,keep=20*G,initial=64*2**20,slack=G//2,top=128*G)

def down(x):return (x//P["unit"])*P["unit"]
def up(x):return -((-x)//P["unit"])*P["unit"]

def decide(f):
    keep=max(f.get("hostKeepBytes",0),P["keep"])
    give=down(max(0,f["hostFreeBytes"]-keep-P["initial"]))
    top=down(min(f.get("maximumBytes",10**30),P["top"]))
    used=f["usedBytes"];cap=f["capacityBytes"];need=f.get("needFreeBytes",0)
    room=max(need,P["free"],-((-used*P["pct"])//100))
    target=min(min(top,max(P["floor"],up(used+room))),down(used+give))
    clamped=max(0,max(0,cap-used)-f["availableBytes"])>P["slack"]
    if not clamped and f["availableBytes"]>=max(need,P["free"]):
        return ["none","enough",cap,False,give]
    spare=target-up(used)
    if clamped:
        if cap-target>=P["unit"] and spare>=P["unit"]:return ["shrink","clamped",target,True,give]
        return ["refused","host-short",cap,True,give]
    if target-cap>=P["unit"]:return ["grow","ok",target,False,give]
    return ["refused","at-cap" if cap>=top else "host-short",cap,False,give]

print(json.dumps({"answers":[decide(f) for f in json.load(open(sys.argv[1]))["facts"]]}))
