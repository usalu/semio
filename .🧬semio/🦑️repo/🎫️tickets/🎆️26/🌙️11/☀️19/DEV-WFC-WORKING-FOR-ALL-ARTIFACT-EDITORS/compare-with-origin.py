"""compare.py <origin> <out>: reads every changed-looking wfc file (size or mtime differs) from <origin> and lists real content differences"""
import base64,concurrent.futures,difflib,hashlib,json,os,subprocess,sys
o,out=sys.argv[1:3]; B='✏️s/🔌️plugins/🀄️wfc'
def call(verb,arg):
    r=subprocess.run(["repo","fleet","mesh","call",o,verb,"--input=-","--json"],input=json.dumps(arg),capture_output=True,text=True,timeout=110)
    return json.loads(r.stdout.strip().splitlines()[0])["result"]["rows"]
dirs=[r for r,d,f in os.walk(B) if not any(x in r for x in('node_modules','/target'))]
parts=[dirs[i:i+150] for i in range(0,len(dirs),150)]; remote={}
with concurrent.futures.ThreadPoolExecutor(3) as ex:
    for rows in ex.map(lambda p:call("listing",{"dirs":p}),parts):
        for row in rows:
            for n,k,s,m in row.get("entries",[]): remote[row['dir']+'/'+n]=(k,s)
new_dirs=[p for p,(k,s) in remote.items() if str(k).startswith('d') and not os.path.isdir(p)]
cand=[p for p,(k,s) in remote.items() if not str(k).startswith('d') and (not os.path.exists(p) or os.path.getsize(p)!=s)]
gone=[os.path.join(r,n) for r in dirs for n in os.listdir(r) if os.path.isfile(os.path.join(r,n)) and os.path.join(r,n) not in remote]
print('dirs',len(dirs),'remote entries',len(remote),'size differs or absent here',len(cand),'dirs absent here',len(new_dirs),'only here',len(gone))
for p in new_dirs: print('DIR ',p[-140:])
for p in gone: print('ONLY HERE',p[-150:])
for i in range(0,len(cand),8):
    for row in call("read",{"paths":cand[i:i+8]}):
        if 'base64' not in row: print('unreadable',row.get('path')); continue
        d=base64.b64decode(row['base64']); q=os.path.join(out,row['path']); os.makedirs(os.path.dirname(q),exist_ok=True); open(q,'wb').write(d)
        a=open(row['path'],errors='replace').read().splitlines() if os.path.exists(row['path']) else []
        c=[l for l in difflib.unified_diff(a,d.decode('utf-8','replace').splitlines(),lineterm='',n=0) if l[:1] in '+-' and l[:3] not in('+++','---')]
        print('+%d -%d'%(sum(l[0]=='+' for l in c),sum(l[0]=='-' for l in c)),row['path'][-150:])
