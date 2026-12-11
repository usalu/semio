#!/usr/bin/env python3
"""FV: every put event since a cutoff has its blob in the store with the declared size (and, with --hash, the declared sha256)."""
import os,json,sys,time,hashlib,collections
cut=int(sys.argv[1]);full='--hash' in sys.argv
S='/Users/Shared/semio-store/v1/';c=collections.Counter();bad=[]
for o in sorted(os.listdir(S+'origins')):
    d=S+'origins/'+o+'/segments'
    if not os.path.isdir(d): continue
    for f in sorted(os.listdir(d)):
        if f.startswith('._') or os.path.getmtime(d+'/'+f)*1000<cut: continue
        for l in open(d+'/'+f,'rb'):
            try:e=json.loads(l)
            except: continue
            if int(e['hlc'][:13])<cut or e['operation']!='put': continue
            s=e['sha256'];p=S+'blobs/'+s[:2]+'/'+s
            c[o]+=1
            if not os.path.exists(p):
                alt=[x for x in (S+'blobs/'+s[:2]+'/'+s[2:],) if os.path.exists(x)]
                if not alt: bad.append((o,e['hlc'],e['path'],'missing'));continue
                p=alt[0]
            if os.path.getsize(p)!=e['bytes']: bad.append((o,e['hlc'],e['path'],'size %d!=%d'%(os.path.getsize(p),e['bytes'])))
            elif full and hashlib.sha256(open(p,'rb').read()).hexdigest()!=s: bad.append((o,e['hlc'],e['path'],'hash'))
print(sum(c.values()),'put events checked',dict(c));print(len(bad),'bad')
for b in bad[:60]: print(b)
