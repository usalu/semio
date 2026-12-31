"""🚑️ What the fleet's own repairs achieved in the last N hours, from the healers' public record: per action and machine, how often it was tried, done and failed, with the newest sentence of a failure. Reads only. Usage: healer-effect.py <hours>"""
import collections,glob,json,re,sys,time
since=time.time()*1000-36e5*float(sys.argv[1]);r=collections.defaultdict(collections.Counter);last={}
for f in glob.glob('/Users/Shared/semio-store/v1/fleet/heal/audit/*.jsonl'):
    for l in open(f,errors='replace'):
        try:d=json.loads(l)
        except ValueError:continue
        if d.get('atMs',0)<since:continue
        k=(d['action'],d.get('peer','-'));r[k][d['outcome']]+=1
        if d['outcome'] in('failed','held','refused') and d['atMs']>last.get(k,(0,))[0]:last[k]=(d['atMs'],d['outcome'],(d.get('notice') or {}).get('en',''))
for k in sorted(r,key=lambda k:(k[0],-sum(r[k].values()))):
    a=last.get(k);print(k[0],k[1],dict(r[k]),'' if a is None else time.strftime('%d.%m %H:%M ',time.localtime(a[0]/1000))+a[1]+': '+a[2][:330])
