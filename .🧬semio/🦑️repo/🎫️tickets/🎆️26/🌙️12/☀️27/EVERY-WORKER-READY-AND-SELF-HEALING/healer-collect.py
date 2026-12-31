"""🧹️ What the healers' disk collections of the last hours gained per machine, from their public record. Reads only. Usage: healer-collect.py <hours>"""
import collections,glob,json,os,sys,time
since=(time.time()-3600*float(sys.argv[1]))*1000;n=collections.defaultdict(lambda:collections.Counter());last={}
for f in glob.glob('/Users/Shared/semio-store/v1/fleet/heal/audit/*.jsonl'):
    if os.path.getmtime(f)*1000<since:continue
    for l in open(f,errors='replace'):
        if 'collect' not in l:continue
        try:d=json.loads(l)
        except ValueError:continue
        if d.get('atMs',0)>since and 'collect' in str(d.get('action')):n[d.get('peer')][d.get('outcome')]+=1;last[d.get('peer')]=max(last.get(d.get('peer'),{'atMs':0}),d,key=lambda x:x['atMs'])
for m in sorted(n,key=str):print(m,dict(n[m]),time.strftime('%T',time.localtime(last[m]['atMs']/1000)),json.dumps({k:v for k,v in last[m].items() if k not in('atMs','peer','action')},ensure_ascii=False)[:260])
