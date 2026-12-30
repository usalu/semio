"""🔬️ Reads a spread sample of set-aside texts from a machine and measures how much of each is found in the live file and in the committed versions around it. Read only. Usage: lost-sample.py <machine> <history.tsv> <count>"""
import base64,difflib,json,subprocess,sys,time
m,f,n=sys.argv[1:];n=int(n);R='/Users/ueli/Documents/semio'
rows=[l.rstrip('\n').split('\t') for l in open(f)][1:];rows=[x for x in rows if x[0].startswith('NOWHERE') and '27 Dec 02:0' in x[2]+'' or x[0].startswith('NOWHERE') and '27 Dec 02:1' in x[2]];rows=[x for x in rows if int(x[4])<60000 and x[7].endswith(('.ts','.json','.mjs','.rs','.tsx'))];pick=rows[::max(1,len(rows)//n)][:n]
def call(rounds):
    o=subprocess.run(['repo','fleet','mesh','call',m,'lost','--json','--language=en','--input=-'],input=json.dumps({'op':'read','rounds':rounds}),capture_output=True,text=True,errors='replace',cwd=R,timeout=100);i=o.stdout.find('{"ok"');return json.JSONDecoder().raw_decode(o.stdout[i:])[0] if i>=0 else {'ok':False,'e':o.stderr[-300:]}
first=True
for k in range(0,len(pick),5):
    d=call([x[6] for x in pick[k:k+5]])
    if not d.get('ok'):print(str(d)[:400]);break
    got=d['result'].get('rows') or d['result'].get('rounds') or d['result'].get('files')
    if got is None:print(str(d)[:400]);break
    for g in got:
        x=next((x for x in pick if x[6]==g.get('round')),None);b=g.get('base64') or g.get('content')
        if b is None:print({a:str(v)[:80] for a,v in g.items()});continue
        t=base64.b64decode(b).decode('utf-8','replace').splitlines()
        old=subprocess.run(['git','log','--format=%H %ct','-n','40','--',x[7]],capture_output=True,text=True,cwd=R).stdout.split('\n');best=(0,'')
        S=set(t)
        for l in [l for l in old if l]:
            h,ct=l.split();v=subprocess.run(['git','show',h+':'+x[7]],capture_output=True,cwd=R).stdout.decode('utf-8','replace').splitlines();s=len(S&set(v))/max(1,len(S|set(v)));best=max(best,(s,time.strftime('%d %b',time.localtime(int(ct)))))
        try:L=set(open(R+'/'+x[7],encoding='utf-8',errors='replace').read().splitlines())
        except OSError:L=set()
        print('lines',len(t),'| only in it, neither live nor nearest',len(S-L),'| like live %.2f'%(len(S&L)/max(1,len(S|L))),'| nearest commit %.2f %s'%best,'| winner',x[3],'|',x[7][-70:],flush=True)
