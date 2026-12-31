"""🕰️ The whole history of given paths over the journals of all machines (time, machine, operation, text, base), with live's text now. Reads only. Usage: who-changed.py <days> <part of a path>..."""
import collections,glob,hashlib,json,os,sys,time
D='/Users/ueli/Documents/semio/';cut=time.time()-86400*float(sys.argv[1]);W=sys.argv[2:];R=collections.defaultdict(list)
for g in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/[0-9]*.jsonl'):
    if os.path.getmtime(g)<cut:continue
    for l in open(g,encoding='utf8',errors='replace'):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        if any(w in p for w in W):
            e=json.loads(l);R[e['path']].append((e['hlc'],g.split('/')[-3],e['operation'],(e.get('sha256')or'')[:8],(e.get('base')or'-')[:8]))
for p,r in sorted(R.items()):
    q=D+p;print('\n'+p,'\n   live now',hashlib.sha256(open(q,'rb').read()).hexdigest()[:8] if os.path.isfile(q) else 'absent')
    for h,o,op,s,b in sorted(r):print('  ',time.strftime('%d.%m. %H:%M:%S',time.localtime(int(h.split('-')[0])/1000)),o,op,s,'on',b)
