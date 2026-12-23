import os,time,json
T=os.path.expanduser('~/.cache/semio/cas/v1/t'); seen={}
end=time.time()+420
while time.time()<end:
    now=time.time()
    try:
        for e in os.scandir(T):
            try: s=e.stat()
            except FileNotFoundError: continue
            r=seen.setdefault(e.name,{'first':now,'born':getattr(s,'st_birthtime',s.st_ctime),'sizes':[]})
            r['last']=now
            if not r['sizes'] or r['sizes'][-1][1]!=s.st_size: r['sizes'].append((now,s.st_size))
    except FileNotFoundError: pass
    time.sleep(0.25)
json.dump(seen,open('/private/tmp/claude-501/s/160113350997/scratchpad/tmpwatch.json','w'))
live=[(r['last']-min(r['first'],r['born']),r) for r in seen.values()]
slow=sorted([x for x in live if x[0]>5],key=lambda x:-x[0])
print('temp files seen',len(seen),'older than 5 s',len(slow))
for age,r in slow[:25]:
    sz=r['sizes']; final=sz[-1][1]; reach=next(t for t,s in sz if s==final)
    print(f"age {age:6.1f}s size {final/1e6:8.2f}MB  grew for {reach-r['first']:6.1f}s  then sat {r['last']-reach:6.1f}s  steps {len(sz)}  empty-until {next((t for t,s in sz if s>0),r['last'])-r['born']:5.1f}s  pid {[n for n in seen if seen[n] is r][0].split('-')[0]}")
