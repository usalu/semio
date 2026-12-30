"""🚨️ Watches the receive-only machines: says at once when one restarts its sync, when its ground becomes `ok` (it sends again) or when it falls silent. Reads published records only; ends at the first event that matters so that the caller hears it. Usage: unsealed-watch.py [hours] [origins already reported…]"""
import json,sys,time
S='/Users/Shared/semio-store/v1/origins/';M=[m for m in('m01','m02','m03','m06','m11','m12','m15','m17','m20') if m not in sys.argv[2:]];end=time.time()+3600*float(sys.argv[1] if len(sys.argv)>1 else 8);was={}
f=lambda t:time.strftime('%d %H:%M:%S',time.localtime(t/1000))
while time.time()<end:
    out=[]
    for m in M:
        try:a=json.load(open(S+f'g1-{m}/attest.json'));x=json.load(open(S+f'g1-{m}/activity.json'))
        except (OSError,ValueError): continue
        k=(a.get('publishGround'),x.get('startedMs'),x.get('pid'))
        if m not in was: was[m]=k;print(m,k[0],'started',f(k[1]) if k[1] else '-','pid',k[2],flush=True)
        elif k!=was[m]: out.append(f"{time.strftime('%H:%M:%S')} g1-{m}: ground {was[m][0]} -> {k[0]}, started {f(was[m][1]) if was[m][1] else '-'} -> {f(k[1]) if k[1] else '-'}, pid {was[m][2]} -> {k[2]}");was[m]=k
        if time.time()*1000-a['wallMs']>15*60000 and m not in was.setdefault('silent',set()): was['silent'].add(m);out.append(f"{time.strftime('%H:%M:%S')} g1-{m}: silent for 15 min")
    if out: print('EVENT',*out,sep='\n',flush=True);break
    time.sleep(15)
