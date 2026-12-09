#!/usr/bin/env python3
"""🩻️ Independent oracle of the Windows host posture law. It shares no code with `../../⌨️command/🟦️.ts`: it parses the host probe output with the standard library `json`, measures ages with `datetime` and judges every host check of every case of `🔣️.json`.
usage: 🐍️oracle.py cases    print {case name: [[check, status, key, values], ...]} for every case of `🔣️.json`
Python 3.9 compatible."""
import json,os,re,sys
from datetime import datetime,timezone
HERE=os.path.dirname(os.path.abspath(__file__))
LAW=json.load(open(os.path.join(HERE,"🔣️.json"),encoding="utf8"))
UPDATES_DAYS,BUGCHECK_DAYS,FIRMWARE_DAYS=60,30,730

def instant(text): return datetime.strptime(text,"%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=timezone.utc)
def day(text): return datetime.strptime(text,"%Y-%m-%d").replace(tzinfo=timezone.utc)
def is_date(value): return isinstance(value,str) and re.fullmatch(r"\d{4}-\d{2}-\d{2}",value) is not None
def is_count(value): return type(value) is int and value>=0

def facts(stdout):
    try: raw=json.loads(stdout.strip())
    except ValueError: raw={}
    if not isinstance(raw,dict): raw={}
    firmware=raw.get("firmware")
    bugchecks=raw.get("bugchecks")
    good=isinstance(bugchecks,list) and all(isinstance(item,dict) and isinstance(item.get("at"),str) and re.fullmatch(r"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z",item["at"]) and isinstance(item.get("code"),str) and re.fullmatch(r"0x[0-9a-fA-F]{1,8}",item["code"]) for item in bugchecks)
    return {
        "updated":raw.get("updated") if is_date(raw.get("updated")) else None,
        "crashDump":raw.get("crashDump") if is_count(raw.get("crashDump")) else None,
        "standby":raw.get("standbyAcSeconds") if is_count(raw.get("standbyAcSeconds")) else None,
        "hibernate":raw.get("hibernateAcSeconds") if is_count(raw.get("hibernateAcSeconds")) else None,
        "firmware":firmware if isinstance(firmware,dict) and isinstance(firmware.get("version"),str) and is_date(firmware.get("date")) else None,
        "isolation":raw.get("isolation") if isinstance(raw.get("isolation"),bool) else None,
        "bugchecks":bugchecks if good else None,
    }

def judge(stdout,now_text):
    f=facts(stdout);now=instant(now_text)
    age=lambda text:(now-day(text)).days
    out=[]
    if f["updated"] is None: out.append(["updates","warn","updates.unknown",{}])
    else:
        days=age(f["updated"]);out.append(["updates","warn" if days>UPDATES_DAYS else "ok","updates.stale" if days>UPDATES_DAYS else "updates.ok",{"date":f["updated"],"days":days,"limit":UPDATES_DAYS}])
    c=f["crashDump"]
    out.append(["crashdump","warn","crashdump.unknown",{}] if c is None else ["crashdump","ok","crashdump.ok",{"value":c}] if c in (1,2,7) else ["crashdump","warn","crashdump.small" if c==3 else "crashdump.off",{"value":c}])
    if f["standby"] is None or f["hibernate"] is None: out.append(["sleep","warn","sleep.unknown",{}])
    elif f["standby"]==0 and f["hibernate"]==0: out.append(["sleep","ok","sleep.ok",{}])
    else: out.append(["sleep","warn","sleep.on",{"standby":int(f["standby"]/60+0.5),"hibernate":int(f["hibernate"]/60+0.5)}])
    if f["bugchecks"] is None: out.append(["bugchecks","warn","bugchecks.unknown",{}])
    else:
        recent=sorted((item for item in f["bugchecks"] if (now-instant(item["at"])).total_seconds()<=BUGCHECK_DAYS*86400),key=lambda item:item["at"],reverse=True)
        if not recent: out.append(["bugchecks","ok","bugchecks.ok",{"days":BUGCHECK_DAYS}])
        else: out.append(["bugchecks","warn","bugchecks.found",{"count":len(recent),"days":BUGCHECK_DAYS,"list":", ".join("%s 0x%08X"%(item["at"][:10],int(item["code"],16)) for item in recent[:5])}])
    w=f["firmware"]
    if w is None: out.append(["firmware","warn","firmware.unknown",{}])
    else:
        days=age(w["date"]);out.append(["firmware","warn" if days>FIRMWARE_DAYS else "ok","firmware.stale" if days>FIRMWARE_DAYS else "firmware.ok",{"version":w["version"] or "?","date":w["date"],"days":days,"limit":FIRMWARE_DAYS}])
    i=f["isolation"]
    out.append(["isolation","warn","isolation.unknown",{}] if i is None else ["isolation","ok","isolation.ok",{}] if i else ["isolation","warn","isolation.off",{}])
    return out

if __name__=="__main__":
    if len(sys.argv)==2 and sys.argv[1]=="cases": print(json.dumps({case["name"]:judge(case["stdout"],case["now"]) for case in LAW["cases"]},ensure_ascii=False))
    else: sys.exit(__doc__)
