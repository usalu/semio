import json,os,collections,re,time,subprocess
os.chdir('/Users/ueli/Documents/semio')
ext=json.load(open('/private/tmp/claude-501/s/649124046925/scratchpad/ext.json'));names=[l.split('\t') for l in open('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/hub-component-projects-2026-12-31.txt',encoding='utf8').read().splitlines() if '\t' in l]
rel=json.load(open('🏢️semio-tech/🎡️play/📋️project.json'))['targets']['build']['metadata']['semio']['release']['passes']
own={}
for n,r in names:own[n]=os.path.dirname(os.path.dirname(r))
for p in rel:
    d=os.path.dirname(p['workspace'])+'/🧩️component'
    if len(p['components'])==1 and os.path.isdir(d):own.setdefault(p['components'][0],d)
def chan(o,path=''):
    if isinstance(o,dict):
        for k,v in o.items():
            if re.search('channel',k,re.I) and isinstance(v,(int,str)):yield path+'/'+k,v
            yield from chan(v,path+'/'+k)
    elif isinstance(o,list):
        for v in o[:3]:yield from chan(v,path+'[]')
c=collections.Counter();ages=[];missing=[]
for n,d in sorted(own.items()):
    p=d+'/🔣️.json'
    if not os.path.exists(p):missing.append(n);continue
    j=json.load(open(p,encoding='utf8'));v=sorted({(k,str(x)) for k,x in chan(j)});c[str(v)[:160]]+=1;ages.append((time.strftime('%m-%d',time.localtime(os.path.getmtime(p)))))
print(len(own),'components; missing',missing);[print(k,n) for k,n in c.most_common(8)];cur=[n for n,d in sorted(own.items()) if os.path.exists(d+"/🔣️.json") and any(str(x)=="29" for k,x in chan(json.load(open(d+"/🔣️.json",encoding="utf8"))))];print("current",cur);print(collections.Counter(ages).most_common(8))
