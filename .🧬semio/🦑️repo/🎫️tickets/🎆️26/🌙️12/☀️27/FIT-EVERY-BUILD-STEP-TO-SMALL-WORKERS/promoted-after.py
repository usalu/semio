#!/usr/bin/env python3
"""🔔️ Rings after a landing: waits until this hub has promoted its tools anew after the given time, or says loudly why not. Reads the published records of every machine only. Exit 0: the hub promoted after the landing; 1: the hub published a refusal newer than the landing (its own words are printed); 2: neither within the time given, tools still behind; 3: the records cannot be read.
Usage: promoted-after.py <HH:MM[:SS] of the landing, today> [minutes, default 20] | --test
@see ../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🍽️serving/🟦️.ts"""
import glob,json,os,sys,tempfile,time
def record(base,origin,name):
    try: return json.load(open(f"{base}/{origin}/{name}.json"))
    except FileNotFoundError: return None
def look(base,hub,landed):
    good=record(base,hub,"promoted");bad=record(base,hub,"promotion-failure")
    if good is None: raise OSError("no promoted.json of "+hub)
    if good["promotedAtMs"]/1000>landed: return 0,"promoted "+time.strftime("%H:%M:%S",time.localtime(good["promotedAtMs"]/1000))
    if bad and bad["updatedMs"]/1000>landed: return 1,"REFUSED "+time.strftime("%H:%M:%S",time.localtime(bad["updatedMs"]/1000))+"\n  "+"\n  ".join(l[:400] for l in bad.get("lines",[])[-6:])
    return 2,"still on the tools of "+time.strftime("%H:%M:%S",time.localtime(good["promotedAtMs"]/1000))
def others(base,hub,landed):
    out=[]
    for p in sorted(glob.glob(base+"/*/promotion-failure.json")):
        o=p.split("/")[-2]
        try: d=json.load(open(p))
        except (OSError,ValueError): continue
        if o!=hub and d["updatedMs"]/1000>landed: out.append(o)
    return out
def test():
    with tempfile.TemporaryDirectory() as d:
        os.makedirs(d+"/h");os.makedirs(d+"/w");put=lambda o,n,x:json.dump(x,open(f"{d}/{o}/{n}.json","w"))
        put("h","promoted",{"promotedAtMs":100_000});assert look(d,"h",200)[0]==2
        put("h","promotion-failure",{"updatedMs":150_000,"lines":["old"]});assert look(d,"h",200)[0]==2,"an old refusal does not ring"
        put("h","promotion-failure",{"updatedMs":250_000,"lines":["site not declared"]});c,t=look(d,"h",200);assert c==1 and "site not declared" in t
        put("h","promoted",{"promotedAtMs":300_000});assert look(d,"h",200)[0]==0,"a later promotion ends the alarm"
        put("w","promotion-failure",{"updatedMs":250_000,"lines":[]});assert others(d,"h",200)==["w"]
    print("passes")
if sys.argv[1:]==["--test"]: test();sys.exit()
base="/Users/Shared/semio-store/v1/origins";hub="g1-server";clock=sys.argv[1] if sys.argv[1].count(":")==2 else sys.argv[1]+":00";landed=time.mktime(time.strptime(time.strftime("%Y-%m-%d ")+clock,"%Y-%m-%d %H:%M:%S"));end=time.time()+60*float(sys.argv[2] if len(sys.argv)>2 else 20)
while True:
    try: code,text=look(base,hub,landed)
    except (OSError,ValueError,KeyError) as error:
        if time.time()>end: print("the records cannot be read:",error);sys.exit(3)
        time.sleep(2);continue
    if code!=2 or time.time()>end: break
    time.sleep(5)
print(f"{hub}: {text}");also=others(base,hub,landed)
if also: print("refusals newer than the landing on:",", ".join(also))
sys.exit(code)
