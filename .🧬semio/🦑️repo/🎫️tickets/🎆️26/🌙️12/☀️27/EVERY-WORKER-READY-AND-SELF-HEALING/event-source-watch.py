"""🐤️ Every 5 s: the self-test of the event source in each machine's attestation (`eventSource`: state, misses, since). Counts samples with a miss and every change of state. Store files only. Usage: event-source-watch.py <minutes>"""
import collections,glob,json,os,sys,time
end=time.time()+float(sys.argv[1])*60;N=collections.Counter();M=collections.Counter();E={};A={};last={}
f=lambda t:time.strftime('%d. %H:%M:%S',time.localtime(t/1000))
while time.time()<end:
    for g in glob.glob('/Users/Shared/semio-store/v1/origins/g1-*/attest.json'):
        m=g.split('/')[-2][3:]
        try:a=json.load(open(g))
        except (OSError,ValueError): continue
        if time.time()*1000-a.get('wallMs',0)>900000 or last.get(m)==a['wallMs'] or not a.get('eventSource'): continue
        last[m]=a['wallMs'];e=a['eventSource'];N[m]+=1;M[m]+=e['misses']>0;k=(e['state'],e['sinceMs'])
        if m in E and E[m]!=k: A.setdefault(m,[]).append(e['state']+' since '+f(e['sinceMs']));print(time.strftime('%H:%M:%S'),m,'was',E[m][0],'now',e['state'],'since',f(e['sinceMs']),flush=True)
        E[m]=k
    time.sleep(5)
for m in sorted(N): print(m,'attestations',N[m],'with a miss',M[m],'|',E[m][0],'since',f(E[m][1]),'| changes',A.get(m,[]))
