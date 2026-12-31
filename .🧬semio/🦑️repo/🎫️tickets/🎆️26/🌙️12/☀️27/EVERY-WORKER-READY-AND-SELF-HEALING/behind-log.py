"""📈️ Writes every five minutes how far each fresh machine is behind live (median and 95 % in minutes, files waiting, round in seconds, age of the first entry of the hub it has not read) as one line per machine into a table, so that slow hours can be laid beside other lists. Reads the published records only. Usage: behind-log.py <hours> <out.tsv>"""
import json,os,sys,time
S='/Users/Shared/semio-store/v1/origins/';end=time.time()+3600*float(sys.argv[1])
D=S+'g1-server/segments/'
def unread(a):
    c=(a.get('cursors')or{}).get('g1-server')
    if not c:return None
    for n in sorted(x for x in os.listdir(D) if x.endswith('.jsonl') and not x.startswith('._')):
        if int(n[:-6])<c['segment']:continue
        with open(D+n,'rb') as f:
            f.seek(c['bytes'] if int(n[:-6])==c['segment'] else 0)
            for l in f:
                try:e=json.loads(l)
                except ValueError:continue
                if e.get('path'):return round(max(0,(a['wallMs']-int(e['hlc'].split('-')[0]))/6e4),1)
    return 0
def j(m,n):
    try:return json.load(open(f'{S}{m}/{n}.json'))
    except(OSError,ValueError):return {}
new=not os.path.exists(sys.argv[2])
with open(sys.argv[2],'a') as f:
    if new:f.write('time\tmachine\tmedian\tp95\tsamples\twaiting\tround\tunread_minutes\n')
    while time.time()<end:
        for m in sorted(os.listdir(S)):
            t=j(m,'attest')
            if m=='g1-server' or not t or time.time()-t.get('wallMs',0)/1000>1800:continue
            l=t.get('latency')or{};a=l.get('applyMs')or{};f.write('\t'.join(str(x) for x in(time.strftime('%d. %H:%M'),m[3:],a.get('p50') and round(a['p50']/6e4,2),a.get('p95') and round(a['p95']/6e4,2),(l.get('samples')or{}).get('apply'),(t.get('queue')or{}).get('incoming'),round(j(m,'activity').get('turnMs',0)/1000,1),unread(t)))+'\n')
        f.flush();time.sleep(300)
