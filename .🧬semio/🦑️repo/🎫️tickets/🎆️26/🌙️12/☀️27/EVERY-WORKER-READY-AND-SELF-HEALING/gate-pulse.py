"""🚪️ Whether the memory gate of one Mac still gives memory: follows its published bookings for <minutes> and counts the ones that began, the ones that ended, the most at once and how old the record gets; new bookings of real work are the sign, permanent helpers do not count. Reads only. Usage: gate-pulse.py <g1-m08> <minutes>"""
import json,sys,time
m,mins=sys.argv[1],float(sys.argv[2]);O=f'/Users/Shared/semio-store/v1/origins/{m}/';J=lambda n:json.load(open(O+n));seen={};last=None;oldest=0;ended=0;most=0;lv={};t0=time.time();n=0
while time.time()-t0<mins*60:
    try:g,h=J('grants.json'),J('memory.json')
    except (OSError,ValueError):time.sleep(2);continue
    oldest=max(oldest,time.time()-g['atMs']/1000);lv[h.get('level')]=lv.get(h.get('level'),0)+1
    if g['atMs']!=last:
        last=g['atMs'];n+=1;now={(t['operation'],round((g['atMs']/1000-t['ageSeconds'])/3)) for t in g['top'] if t['operation'] not in('unadmitted-run','interactive-service')};most=max(most,len(now))
        near=lambda k,s:any(k[0]==x[0] and abs(k[1]-x[1])<=1 for x in s)
        for k in now:
            if not near(k,seen):seen[k]=time.time()>t0+20
        ended+=sum(1 for k in (prev if n>1 else ()) if not near(k,now));prev=now
    time.sleep(3)
print(time.strftime('%T'),m,f'{mins:.0f} min: records {n}, new bookings of work {sum(seen.values())}, ended {ended}, most at once {most}, oldest record {oldest:.0f} s, memory levels {lv}, kinds {sorted({k[0] for k in seen})}')
