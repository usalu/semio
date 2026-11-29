import os, sys
SP = "/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H238/stage/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🧪️tests/🐍️.py"
s = open(SP, encoding="utf8").read()
def once(old, new):
    global s
    if s.count(old) != 1: sys.exit("anchor %d: %s" % (s.count(old), old[:60]))
    s = s.replace(old, new)
once('def short(resource):', '''def disk_bytes(n):
    value, unit = n, 0
    while value >= 1024 and unit < 4: value, unit = value / 1024, unit + 1
    shown = n if unit == 0 else int(value * 100 + 0.5) / 100
    return "%s %s" % ("%d" % shown if shown == int(shown) else repr(shown), ("B", "KiB", "MiB", "GiB", "TiB")[unit])
def disk_level(d):
    if not d: return "unknown"
    if d["ageSeconds"] > POLICY["findings"]["workerDiskStaleSeconds"]: return "stale"
    if d["freeBytes"] < POLICY["findings"]["workerDiskCriticalBytes"]: return "critical"
    return "low" if d["freeBytes"] < POLICY["findings"]["workerDiskLowBytes"] else "ok"
def short(resource):''')
once('''        h=w.get("hostName")
''', '''        d=w.get("disk");dl=disk_level(d)
        if dl in ("low","critical"): say("worker-disk-low","alert" if dl=="critical" else "warn",w["origin"],{"origin":w["origin"],"free":disk_bytes(d["freeBytes"]),"total":disk_bytes(d["totalBytes"]),"threshold":disk_bytes(POLICY["findings"]["workerDiskCriticalBytes"] if dl=="critical" else POLICY["findings"]["workerDiskLowBytes"]),"images":disk_bytes(d["imagesBytes"]),"tickets":disk_bytes(d["ticketOutputBytes"]),"largest":"-" if d["largest"] is None else "%s %s"%(d["largest"]["name"],disk_bytes(d["largest"]["bytes"]))})
        h=w.get("hostName")
''')
once('''        mr=random.Random(seed*32452843+index)
''', '''            dr=random.Random(seed*49979687+index)
            for row in facts["workers"]["rows"]:
                kind=dr.choice(["none","none","ok","low","critical","stale"]);quarter=2**28
                if kind=="none": continue
                free={"ok":dr.randint(100,800),"low":dr.randint(33,95),"critical":dr.randint(1,31),"stale":dr.randint(1,95)}[kind]*quarter
                row["disk"]={"ageSeconds":POLICY["findings"]["workerDiskStaleSeconds"]+dr.randint(1,600) if kind=="stale" else dr.randint(0,60),"freeBytes":free,"totalBytes":dr.choice([228,465,784])*2**30,"imagesBytes":dr.randint(0,800)*quarter,"ticketOutputBytes":dr.randint(0,200)*quarter,"largest":None if dr.random()<0.2 else {"name":dr.choice(["r","d","p","root/.🧬semio"]),"bytes":dr.randint(1,400)*quarter}}
        mr=random.Random(seed*32452843+index)
''')
open(SP, "w", encoding="utf8").write(s)
