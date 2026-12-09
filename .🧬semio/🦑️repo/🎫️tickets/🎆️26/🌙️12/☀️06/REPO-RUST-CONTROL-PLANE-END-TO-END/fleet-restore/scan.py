import json,os,glob,collections,time
seg=sorted(glob.glob('/Volumes/semio-store/v1/origins/g1-m06/segments/*.jsonl'))[-30:]
per=collections.Counter();ev={}
for f in seg:
    for line in open(f,encoding='utf-8',errors='replace'):
        try:e=json.loads(line)
        except:continue
        t=int(e['hlc'].split('-')[0]);m=time.strftime('%H:%M',time.localtime(t/1000))
        per[(m,e['operation'])]+=1
        ev[e['path']]=e
for k in sorted(per):print(k,per[k])
json.dump(ev,open('/private/tmp/claude-501/s/488466868768/scratchpad/restore/last-events.json','w'))
print('paths',len(ev),'last-op delete',sum(1 for e in ev.values() if e['operation']=='delete'))
