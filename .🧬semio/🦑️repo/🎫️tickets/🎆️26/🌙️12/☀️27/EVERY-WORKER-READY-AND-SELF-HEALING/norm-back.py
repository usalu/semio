"""🔙 Who wrote in norm since a moment, by author: puts and deletes, and for each whether the text is the landed one, m08's own, an older one known in the journals, or a new one. Reads the journals from the given time. Usage: norm-back.py HH:MM"""
import collections,glob,json,os,sys,time
h,m=map(int,sys.argv[1].split(':'));t0=time.mktime((2026,12,29,h,m,0,0,0,-1))*1000;S='/Users/Shared/semio-store/v1/origins/';E=[]
for f in glob.glob(S+'*/segments/*.jsonl'):
    if os.path.getmtime(f)*1000<t0: continue
    for l in open(f,errors='replace'):
        if '📕️norm' in l:
            try:e=json.loads(l)
            except ValueError: continue
            if int(e['hlc'][:13])>=t0: E.append((e['hlc'],e['hlc'].split('-',2)[2],e['operation'],e['path'],e.get('sha256'),e.get('base')))
E.sort();land={};C=collections.Counter();odd=[]
for x in E:
    if x[1]=='g1-server' and x[2]=='put': land[x[3]]=x[4]
for x in E:
    k='landing' if x[1]=='g1-server' else 'puts another text over the landed one' if x[3] in land and x[4]!=land[x[3]] else 'same text' if x[3] in land else 'file the landing did not touch';C[(x[1],x[2],k)]+=1
    if x[1]!='g1-server' or x[2]!='put': odd.append(x)
print(time.strftime('%T'),len(E),'entries in norm since',sys.argv[1],'| landed paths',len(land));[print('  ',n,*k) for k,n in C.most_common()]
for x in odd[:12]: print('  ',time.strftime('%T',time.localtime(int(x[0][:13])/1000)),x[1:3],x[3][-110:],(x[4] or '')[:8],'base',(x[5] or '')[:8])
