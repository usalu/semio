"""💽️ One row per worker from its published records: readiness, free disk, swap, and what our own trees hold (allocated GiB). A name with `>=` was not counted to its end: the figure is a lower bound. Reads only. Usage: disk-table.py [--json]"""
import json,os,sys,time
S='/Users/Shared/semio-store/v1/origins/';G=2**30
def j(m,n):
    try:return json.load(open(f'{S}{m}/{n}.json')),(time.time()-os.stat(f'{S}{m}/{n}.json').st_mtime)/60
    except(OSError,ValueError):return {},None
rows=[]
for m in sorted(os.listdir(S)):
    r,ra=j(m,'ready');h,ha=j(m,'host');p,pa=j(m,'partitions');M,_=j(m,'memory')
    t={x['name']+('>=' if x.get('partial') else ''):round((x.get('allocatedBytes')or 0)/G,2) for x in p.get('partitions',[])}
    q,_=j(m,'attest')
    rows.append({'m':m[3:],'ready':r.get('ready'),'readyAgeMin':ra and round(ra),'stage':r.get('stage'),'withheld':r.get('withheld') or r.get('withholds'),'free':round(h.get('disk',{}).get('freeBytes',0)/G,1),'swapMB':h.get('memory',{}).get('swapUsedMegabytes'),'hostAge':ha and round(ha),'partAge':pa and round(pa),'queue':(q.get('queue')or{}).get('checkout'),'parts':t,'sum':round(sum(t.values()),1)})
if '--json' in sys.argv:print(json.dumps(rows,ensure_ascii=False,indent=1))
else:
    for r in rows:print(*(str(r[k]) for k in('m','ready','readyAgeMin','free','swapMB','hostAge','queue','stage','withheld')),'|',r['sum'],r['parts'],r['partAge'])
