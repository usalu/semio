"""🧭️ How near a machine is to the end of its reset, from published records only: its queue, and per other machine whether it has read its journal to the head. Usage: reset-conditions.py <m08>"""
import json,os,sys,time
S='/Users/Shared/semio-store/v1/origins/';m='g1-'+sys.argv[1];a=json.load(open(S+m+'/attest.json'));c=a.get('cursors') or {};print(time.strftime('%T'),m,'attest',round((time.time()*1000-a['wallMs'])/1000),'s old; queue',(a.get('queue') or {}).get('incoming'),'; ground',a.get('publishGround'),'; sync complete',a.get('sync'))
for k in('driftAudit','expected','view','guards','failures','unappliable','manifestJudged','capabilities'):
    v=a.get(k);print('  ',k,json.dumps(v,ensure_ascii=False)[:330])
behind=[]
for o in sorted(os.listdir(S)):
    if o==m or not os.path.exists(S+o+'/head.json'):continue
    h=json.load(open(S+o+'/head.json'));x=c.get(o);age=(time.time()*1000-int(h['hlc'].split('-')[0]))/864e5
    if isinstance(x,dict):s,b=x.get('segment'),x.get('bytes')
    elif isinstance(x,(list,tuple)):s,b=x[0],x[1]
    else:s,b=None,None
    ok=s is not None and (s,b)>=(h['segment'],h['bytes'])
    if not ok:behind.append(o)
    print('  ',o,'read to the head' if ok else 'BEHIND',x if not isinstance(x,dict) else (s,b),'head',(h['segment'],h['bytes']),f'last sent {age:.1f} days ago')
print('not read to the head:',behind)
