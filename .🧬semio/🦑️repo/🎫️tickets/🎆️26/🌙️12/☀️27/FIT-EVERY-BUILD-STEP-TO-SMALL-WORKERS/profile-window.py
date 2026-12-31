"""🔬️ The functions (their own time, and with everything they call) of a CPU profile within the last seconds that belong to the compile step, read from the run's own text beside it. usage: profile-window.py <file.cpuprofile> <run.txt>"""
import json,re,sys,collections
p=json.load(open(sys.argv[1]));t=open(sys.argv[2]).read();n=lambda k:float(re.search(k+r' ([\d.]+) s',t)[1]);a,b=n('loaded')+n('command-sources'),n('compile-closure')
N={x['id']:x for x in p['nodes']};up={c:x['id'] for x in p['nodes'] for c in x.get('children',[])};lab=lambda x:(x['callFrame']['functionName'] or '(anonymous)')+' '+x['callFrame']['url'].split('/')[-3:][0][-24:]+'/'+x['callFrame']['url'].split('/')[-2:][0][-24:]+':'+str(x['callFrame']['lineNumber'])
now=0;own=collections.Counter();whole=collections.Counter();tot=idle=0
for s,d in zip(p['samples'],p['timeDeltas']):
    now+=d/1e6
    if not a<=now<=a+b: continue
    x=N[s];f=x['callFrame']['functionName']
    if f in('(idle)','(program)'): idle+=d;continue
    tot+=d;own[lab(x)]+=d;seen=set();q=s
    while q is not None:
        l=lab(N[q]);
        if l not in seen: seen.add(l);whole[l]+=d
        q=up.get(q)
print(f'window {a:.0f} to {a+b:.0f} s of {now:.0f} s, sampled {tot/1e6:.1f} s, idle {idle/1e6:.1f} s');print('own');[print(f'  {v/1e6:5.2f}',k) for k,v in own.most_common(14)];print('with what it calls');[print(f'  {v/1e6:5.2f}',k) for k,v in whole.most_common(34)]
