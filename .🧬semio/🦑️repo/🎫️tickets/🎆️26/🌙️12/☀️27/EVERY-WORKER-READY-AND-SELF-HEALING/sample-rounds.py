"""🔁️ Writes down every finished round of every sync with the time of its stages, beside the load of the hub at that moment. Reads only the store and the own load. Usage: sample-rounds.py <minutes> <out.jsonl>"""
import glob,json,os,sys,time
end=time.time()+60*float(sys.argv[1]);out=open(sys.argv[2],'a');seen={}
while time.time()<end:
    load=os.getloadavg()[0]
    for f in glob.glob('/Users/Shared/semio-store/v1/origins/g1-*/activity.json'):
        o=f.split('/')[-2]
        try:a=json.load(open(f))
        except (OSError,ValueError):continue
        k=(a.get('turnMs'),json.dumps(a.get('stages'),sort_keys=True))
        if a.get('turnMs') and seen.get(o)!=k and time.time()*1000-a['wallMs']<300000:
            seen[o]=k;out.write(json.dumps({'atMs':a['wallMs'],'origin':o,'turnMs':a['turnMs'],'stages':a.get('stages'),'load':round(load,1)})+'\n');out.flush()
    time.sleep(5)
