"""⏸️ Keeps all healers off named machines until a fixed time, with the lease every healer reads before every action (`<store>/v1/fleet/heal/leases/<machine>.json`). Nothing on a worker changes, nothing restarts; it ends by itself at the time it names.
ONLY WITH THE USER'S YES. `apply` shows what it would write; it writes only with `--write`.
Usage: healer-pause.py [--store <root>] apply <hours, at most 12> <g1-m01>… [--write] | show | release [<g1-m01>…]
@see healAcquireLeaseV1 healLeaseVerdictV1 of the healer (`🚑️healer/🟨️.mjs`)"""
import json,os,re,secrets,sys,time
HOLDER,ACTION="paused-by-the-user","pause";a=sys.argv[1:];root="/Users/Shared/semio-store"
if a[:1]==["--store"]: root=a[1];a=a[2:]
D=os.path.join(root,"v1","fleet","heal","leases");write="--write" in a;a=[x for x in a if x!="--write"];f=lambda ms:time.strftime("%d %B %H:%M",time.localtime(ms/1000));now=lambda:int(time.time()*1000)
def read(p):
    try:
        with open(p,encoding="utf-8") as h: return json.load(h)
    except FileNotFoundError: return None
    except ValueError: return {"holder":"unreadable","untilMs":float("inf")}
def ours(l): return bool(l) and l.get("holder")==HOLDER and l.get("action")==ACTION
def rows(): return sorted(n[:-5] for n in os.listdir(D) if n.endswith(".json") and not n.startswith("._")) if os.path.isdir(D) else []
if a[:1]==["show"]:
    for m in rows():
        l=read(f"{D}/{m}.json")
        if l is None: continue
        end=l["untilMs"];print(m,l["holder"],l.get("action"),"until",f(end) if end!=float("inf") else "?","runs" if end>now() else "ended")
    print(len(rows()),"leases in",D)
elif a[:1]==["apply"] and len(a)>2:
    hours=float(a[1]);names=a[2:]
    if not 0<hours<=12 or any(not re.fullmatch(r"g1-m\d\d",m) for m in names): sys.exit("hours above 0 and at most 12; machines like g1-m01")
    until=now()+int(hours*3600000);bad=0
    for m in names:
        p=f"{D}/{m}.json";l=read(p)
        if l is not None and not ours(l) and l["untilMs"]>now(): print(m,"LEFT ALONE:",l["holder"],"acts there until",f(l["untilMs"]) if l["untilMs"]!=float("inf") else "?");bad=1;continue
        if not write: print(m,"would be paused until",f(until));continue
        os.makedirs(D,exist_ok=True);text=json.dumps({"version":1,"holder":HOLDER,"token":secrets.token_hex(16),"action":ACTION,"untilMs":until});part=f"{D}/.{m}.{os.getpid()}.part"
        with open(part,"w",encoding="utf-8") as h: h.write(text)
        try:
            if l is None: os.link(part,p)
            else: os.replace(part,p)
        except FileExistsError: print(m,"LEFT ALONE: a healer took the lease at this moment, try again");bad=1
        finally:
            if os.path.exists(part): os.unlink(part)
        print(m,"paused until",f(until)) if ours(read(p)) else print(m,"NOT paused")
    if not write: print("dry run, nothing written; add --write only with the user's yes")
    sys.exit(bad)
elif a[:1]==["release"]:
    for m in a[1:] or rows():
        p=f"{D}/{m}.json"
        if ours(read(p)): os.unlink(p);print(m,"released")
        elif os.path.exists(p): print(m,"left alone, not ours")
else: sys.exit(__doc__)
