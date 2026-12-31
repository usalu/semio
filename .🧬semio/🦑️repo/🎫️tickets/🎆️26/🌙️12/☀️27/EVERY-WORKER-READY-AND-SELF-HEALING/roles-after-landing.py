"""👀️ Watches until <HH:MM> whether the readiness role of every fresh worker except g1-m08 comes back ready after a landing: ends at once when one is not ready or silent for 180 s, else says at the end which roles started anew. Reads only. Usage: roles-after-landing.py <HH:MM>"""
import json,os,sys,time
S='/Users/Shared/semio-store/v1/origins/';h,m=map(int,sys.argv[1].split(':'));n=time.localtime();end=time.mktime((n.tm_year,n.tm_mon,n.tm_mday,h,m,0,0,0,-1));bad={}
def look():
    r={}
    for o in sorted(os.listdir(S)):
        try:d=json.load(open(S+o+'/ready.json'))
        except(OSError,ValueError):continue
        if o!='g1-m08' and time.time()-d['updatedMs']/1000<1800:r[o]=d
    return r
first={o:d['startedMs'] for o,d in look().items()}
while time.time()<end:
    now=look()
    for o in first:
        d=now.get(o);ok=d and d['ready'] and time.time()-d['updatedMs']/1000<420
        if ok:bad.pop(o,None);continue
        bad.setdefault(o,time.time())
        if time.time()-bad[o]>180:print(time.strftime('%T'),'NOT BACK',o,json.dumps({k:d.get(k) for k in('state','stage','reason','refusal','fault')},ensure_ascii=False)[:700] if d else 'no record');sys.exit(1)
    time.sleep(10)
now=look();print(time.strftime('%T'),'all ready:',len(first),'| started anew:',[o[3:]+' '+time.strftime('%T',time.localtime(now[o]['startedMs']/1000)) for o in first if o in now and now[o]['startedMs']!=first[o]],'| still the old role:',[o[3:] for o in first if o in now and now[o]['startedMs']==first[o]])
