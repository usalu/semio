import json,time
S='/Users/Shared/semio-store/v1/origins/';old={};end=time.time()+3000
while time.time()<end:
    for w in('g1-m21','g1-m22','g1-m07','g1-m18'):
        try:a=json.load(open(S+w+'/attest.json',encoding='utf8'))
        except Exception:continue
        c={o:(v['segment'],v['bytes']) for o,v in a['cursors'].items()};p=old.get(w)
        if p and c!=p:print(w,time.strftime('%H:%M:%S',time.localtime(a['wallMs']/1000)),'moved:',[o[3:] for o in sorted(c) if c[o]!=p.get(o)],flush=True)
        old[w]=c
    time.sleep(15)
