"""🚪️ Do new files leave a machine in bursts, as they must when one question to git decides over all of them? Counts first sendings of paths per ten minutes for one machine, with their waiting time where the hub knows the time of writing (not known: only counted). Usage: python3 -I leaving-in-batches.py <g1-m21> <days>"""
import collections,glob,json,os,sys,time
machine,days=sys.argv[1],float(sys.argv[2]);since=time.time()-86400*days;first={};put=collections.Counter();new=collections.Counter()
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    o=f.split("/")[6]
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"hlc":"');t=l[i+7:i+20];j=l.find('"path":"');p=l[j+8:l.find('"',j+8)]
        if '"operation":"put"' not in l:continue
        if p not in first or t<first[p][0]:first[p]=(t,o)
        if o==machine and int(t)/1000>since:put[int(t)//600000]+=1
for p,(t,o) in first.items():
    if o==machine and int(t)/1000>since:new[int(t)//600000]+=1
total=sum(new.values());rows=sorted(new.items(),key=lambda x:-x[1]);slots=len(put)
print(machine,"new files",total,"in",len(new),"of",slots,"active ten-minute slots; edits",sum(put.values())-total,"in",sum(1 for s in put if put[s]>new[s]),"slots")
half=0
for n,(s,c) in enumerate(rows,1):
    half+=c
    if half*2>=total:print("half of all new files left in",n,"slots");break
gaps=sorted(new);longest=max(((b-a)*10,a) for a,b in zip(gaps,gaps[1:]));print("longest time without any new file:",longest[0],"min from",time.strftime("%d %H:%M",time.localtime(longest[1]*600)))
print([(time.strftime("%d %H:%M",time.localtime(s*600)),c) for s,c in rows[:8]])
