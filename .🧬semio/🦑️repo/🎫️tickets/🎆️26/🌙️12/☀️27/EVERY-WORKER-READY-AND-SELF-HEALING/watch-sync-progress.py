"""⏱️ Ends with one line when a sync made no progress for the given minutes by the healers' own rule: the record of its activity stands, or its loop stands (the later of `sinceMs` and `progressMs` against `wallMs`). Two looks in a row; a record that is late while the own log of the sync is young rings only at 15 minutes. Reads the store once a minute, and the log of a machine only then. Usage: watch-sync-progress.py [minutes] [hours]"""
import json,os,subprocess,sys,time
os.environ["SEMIO_REPO_SELF_REINSTALL"]="off"
def own_log(m):
    """🔎️ Seconds since the sync last wrote its own log, asked of the machine; None when it does not answer."""
    try:o=subprocess.run(["repo","fleet","mesh","call","g1-m"+m,"log","--json","--language=en"],capture_output=True,text=True,errors="replace",timeout=90,cwd="/Users/ueli/Documents/semio").stdout;d=json.JSONDecoder().raw_decode(o[o.index('{"ok"'):])[0];return next(f["ageMs"]/1000 for f in d["result"]["files"] if f["name"]=="service")
    except Exception:return None
lim=float(sys.argv[1]) if len(sys.argv)>1 else 10;end=time.time()+3600*float(sys.argv[2] if len(sys.argv)>2 else 10);bad={}
while time.time()<end:
    n=time.time()*1000
    for m in('02','06','08','11','17','18','20','22','03'):
        try:a=json.load(open('/Users/Shared/semio-store/v1/origins/g1-m%s/activity.json'%m))
        except (OSError,ValueError):continue
        still=max(0,a['wallMs']-max(a['sinceMs'],a['progressMs']))/60000;age=(n-a['wallMs'])/60000
        if max(still,age)>=lim:
            log=own_log(m) if bad.get(m) else None
            if bad.get(m) and age>=lim and still<lim and log is not None and log<300:
                if age>=15:print(time.strftime('%H:%M:%S'),f'g1-m{m}: REPORTS {age:.1f} min late, the sync works (its log is {log:.0f} s old); a healer comes at 20 min');raise SystemExit
                continue
            if bad.get(m):print(time.strftime('%H:%M:%S'),f"g1-m{m}: loop stands {still:.1f} min in {a['stage']} {a['done']}/{a['total']}, its record is {age:.1f} min old, its log {'unknown' if log is None else round(log)} s");raise SystemExit
            bad[m]=True
        else:bad[m]=False
    time.sleep(60)
print('no sync stood that long')
