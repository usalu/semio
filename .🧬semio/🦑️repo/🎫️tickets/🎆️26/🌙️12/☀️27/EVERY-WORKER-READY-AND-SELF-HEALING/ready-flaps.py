"""🎢️ Writes one line whenever a worker's readiness changes (ready, state, process, stage, attempts), read from the store every 5 s; reads only. Usage: ready-flaps.py <minutes> <out>"""
import glob,json,sys,time
end=time.time()+60*float(sys.argv[1]);was={}
with open(sys.argv[2],'a',buffering=1) as o:
    while time.time()<end:
        for f in glob.glob('/Users/Shared/semio-store/v1/origins/g1-m*/ready.json'):
            try:d=json.load(open(f))
            except (OSError,ValueError):continue
            m=f.split('/')[-2];k=[d.get(x) for x in('ready','state','pid','stage','attempts')]
            if was.get(m)!=k:o.write(json.dumps([round(time.time()),m]+k+[(d.get('generation') or '')[:8]])+'\n');was[m]=k
        time.sleep(5)
