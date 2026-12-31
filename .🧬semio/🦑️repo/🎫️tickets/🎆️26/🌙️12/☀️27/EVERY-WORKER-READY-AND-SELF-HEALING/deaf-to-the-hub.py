"""🙉️ Rings when a machine whose sync still reports has not read on in the hub's journal for <minutes> although newer entries exist, and once more when it reads on. Reads only. Usage: deaf-to-the-hub.py <minutes> <hours>"""
import json,os,sys,time
S='/Users/Shared/semio-store/v1/origins/';D=S+'g1-server/segments/';lim=60*float(sys.argv[1]);end=time.time()+3600*float(sys.argv[2]);seen={};told=set()
while time.time()<end:
    seg=max(int(x[:-6]) for x in os.listdir(D) if x.endswith('.jsonl') and not x.startswith('._'));size=os.path.getsize(D+f'{seg:012}.jsonl');now=time.time()
    for m in os.listdir(S):
        try:a=json.load(open(S+m+'/attest.json'))
        except(OSError,ValueError):continue
        c=(a.get('cursors')or{}).get('g1-server')
        if m=='g1-server' or not c or now-a['wallMs']/1000>600:continue
        k=(c['segment'],c['bytes'])
        if seen.get(m,(None,))[0]!=k:
            if m in told:print(time.strftime('%T'),m,'reads on',flush=True);told.discard(m)
            seen[m]=(k,now)
        elif k<(seg,size) and now-seen[m][1]>lim and m not in told:print(time.strftime('%T'),'DEAF',m,f'at {k} for {(now-seen[m][1])/60:.0f} min, hub at {(seg,size)}',flush=True);told.add(m)
    time.sleep(20)
