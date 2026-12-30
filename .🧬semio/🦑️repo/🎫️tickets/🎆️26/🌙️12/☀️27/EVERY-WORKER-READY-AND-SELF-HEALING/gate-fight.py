"""🥊 How often the start program puts the sealed gate back over the installed one, per machine, from the logs in a folder. Usage: gate-fight.py <folder>"""
import glob,json,os,re,sys,time,datetime
for f in sorted(glob.glob(sys.argv[1]+'/m??.txt')):
    t=open(f,errors='replace').read()
    if '{"' not in t: print(os.path.basename(f)[:3],'no answer');continue
    r=json.JSONDecoder().raw_decode(t[t.index('{"'):])[0]['result'];T={}
    def w(o):
        if isinstance(o,dict):
            if o.get('name') and o.get('tail'): T[o['name']]=o['tail']
            [w(v) for v in o.values()]
        elif isinstance(o,list):[w(v) for v in o]
    w(r);N=[re.search(r'(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d)',l) for l in T.get('notes.txt',[]) if 'was put back' in l];N=sorted(datetime.datetime.fromisoformat(x.group(1)) for x in N if x);now=datetime.datetime.utcnow();h=[x for x in N if (now-x).total_seconds()<3600]
    print(os.path.basename(f)[:3],'put back',len(N),'in the notes',(N[0].strftime('%d. %H:%M')+'–'+N[-1].strftime('%d. %H:%M')) if N else '','| last hour',len(h),'| notes lines',len(T.get('notes.txt',[])),'| files',len(T))
