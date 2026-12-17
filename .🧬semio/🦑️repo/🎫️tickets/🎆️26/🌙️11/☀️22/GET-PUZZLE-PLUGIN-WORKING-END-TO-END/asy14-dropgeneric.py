#!/usr/bin/env python3
"""🧹️ Removes every `fn decode_pack_from_source<S: ...ByteReadSource...>` override (and a dangling `_owned` caller) so the framework default (`&dyn ByteReadSource`) applies. Usage: asy14-dropgeneric.py ROOT... ; prints changed files"""
import sys,os,re,json
PAT=re.compile(r'^[ \t]*fn decode_pack_from_source<S\b',re.M)
def strip(s):
    out=s;n=0
    while True:
        m=PAT.search(out)
        if not m:break
        i=out.index('{',out.index('->',m.start()))
        d=0;j=i
        while True:
            c=out[j]
            if c=='{':d+=1
            elif c=='}':
                d-=1
                if d==0:break
            j+=1
        e=j+1
        if out[e:e+1]=='\n':e+=1
        out=out[:m.start()]+out[e:];n+=1
    return out,n
ch=[]
for r in sys.argv[1:]:
    for dp,dn,fn in os.walk(r):
        dn[:]=[x for x in dn if x not in('target','node_modules','.cache')]
        for f in fn:
            if not f.endswith('.rs'):continue
            p=os.path.join(dp,f)
            try:s=open(p,encoding='utf-8').read()
            except Exception:continue
            if 'decode_pack_from_source<S' not in s:continue
            t,n=strip(s)
            if n:
                open(p+'.asy14.tmp','w',encoding='utf-8').write(t);os.replace(p+'.asy14.tmp',p);ch.append(p)
print(json.dumps(ch,ensure_ascii=False))
