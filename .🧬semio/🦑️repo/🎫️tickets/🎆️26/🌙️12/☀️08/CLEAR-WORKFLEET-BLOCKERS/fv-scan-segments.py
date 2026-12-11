#!/usr/bin/env python3
"""FV: scan store journal segments newer than a cutoff for torn/corrupt lines; compare tail to head.json."""
import os,sys,json,time,glob
store='/Users/Shared/semio-store/v1/origins'
cut=float(sys.argv[1]) if len(sys.argv)>1 else time.time()-6*3600
for o in sorted(os.listdir(store)):
    seg=os.path.join(store,o,'segments')
    if not os.path.isdir(seg): continue
    try: head=json.load(open(os.path.join(store,o,'head.json')))
    except Exception as e: head=None
    files=sorted(f for f in os.listdir(seg) if f.endswith('.jsonl') and not f.startswith('._'))
    for f in files:
        p=os.path.join(seg,f)
        if os.path.getmtime(p)<cut: continue
        d=open(p,'rb').read()
        bad=[];off=0
        for l in d.split(b'\n')[:-1] if d.endswith(b'\n') else d.split(b'\n'):
            if l:
                try:
                    j=json.loads(l)
                    if not isinstance(j,dict) or 'hlc' not in j: bad.append((off,'shape'))
                except Exception: bad.append((off,'parse'))
            off+=len(l)+1
        tail='' if d.endswith(b'\n') or not d else 'NO-NEWLINE-TAIL'
        n=int(f.split('.')[0])
        hs='' 
        if head and head['segment']==n: hs=f"head={head['bytes']} size={len(d)}"+(' MISMATCH' if head['bytes']!=len(d) else '')
        if bad or tail or 'MISMATCH' in hs: print(o,f,time.strftime('%m-%d %H:%M',time.localtime(os.path.getmtime(p))),'bad',bad[:5],tail,hs)
