"""🧾️ What a worker's real tool store shows of publications: name, size and time of every file beside every pointer, and what each pointer names. A publication appends a record, writes a snapshot and replaces the pointer, so each of them leaves a trace even when the digest stays the same. Read only, over the mesh (two calls).
Usage: python3 -I publication-proof.py read <origin> <out.json> | compare <before.json> <after.json> | explain <reading.json>
explain recomputes every pointer the hub does not have: a fingerprint is the SHA-256 of the record (entry, root folder, files with checksum and size). From the hub's own records with files exchanged for texts live has or had it must come out exactly; then the machine only renewed itself before the hub did. Exit 0 every pointer known or recomputed, 1 not.
A renewal of the machine from live is a publication too. It is told apart by the hub: a fingerprint contains the text AND the folder, so a digest the hub has published itself comes from the checkout, never from a copy.
Exit: 0 read whole / nothing published; 1 something was published that the hub does not know (repeat after the hub has renewed); 2 published, but every new pointer is one the hub has too; 3 something could not be read, so nothing is proved."""
import os as _os;_os.environ['SEMIO_REPO_SELF_REINSTALL']='off'  # a direct call of repo may start its own reinstall on the hub (29 December)
import base64,json,os,re,subprocess,sys,time
R='/Users/ueli/Documents/semio/';B='.🧬semio/🦑️repo/⚡️cache/implementation';PUBLISHED=re.compile(r'^(current\.json|promotions\.jsonl|[0-9a-f]{64}(\.seal|)\.json|[0-9a-f]{64}\.loader\.js)$')
def call(origin,verb,value):
    run=subprocess.run(['repo','fleet','mesh','call',origin,verb,'--input='+json.dumps(value,ensure_ascii=False),'--json','--language=en'],capture_output=True,text=True,errors='replace',cwd=R,timeout=300)
    at=run.stdout.find('{"ok"')
    if at<0:return {}
    value=json.JSONDecoder().raw_decode(run.stdout[at:])[0]
    return value.get('result') or {}
def listing(origin,dirs):return {row['dir']:row for row in call(origin,'listing',{'dirs':dirs}).get('rows') or []}
def take(origin):
    top=listing(origin,[B]).get(B) or {};names=sorted(e[0] for e in top.get('entries') or [] if re.fullmatch('[0-9a-f]{16}',e[0]))
    rows=listing(origin,[B+'/'+n for n in names]);held=call(origin,'read',{'paths':[B+'/'+n+'/current.json' for n in names]});held={row['path']:row for row in held.get('files') or held.get('rows') or []}
    out={'origin':origin,'at':time.strftime('%F %T'),'entries':{}}
    for n in names:
        row=rows.get(B+'/'+n) or {};files={e[0]:[e[2],e[3]] for e in row.get('entries') or [] if e[1]=='f'};raw=(held.get(B+'/'+n+'/current.json') or {}).get('base64')
        extra={k:v for k,v in row.items() if k not in('dir','entries')}
        out['entries'][n]={'files':files,'digest':json.loads(base64.b64decode(raw))['digest'] if raw else None,'note':extra}
    return out
def gap(value):
    if not value['entries']:return 'no entry could be listed'
    for n,r in value['entries'].items():
        if r['note']:return n+' listed with a remark: '+str(r['note'])[:120]
        if 'current.json' in r['files'] and r['digest'] is None:return n+': pointer listed but not read'
        if not r['files']:return n+': no files listed'
def explain(value):
    import glob,hashlib,itertools
    sha=lambda b:hashlib.sha256(b).hexdigest();bad=0;stats={};lives={}
    def changed(path):
        if path not in stats:
            try:stats[path]=os.stat(R+path).st_ctime
            except OSError:stats[path]=0
        return stats[path]
    def live(path):
        if path not in lives:
            with open(R+path,'rb') as f:b=f.read()
            lives[path]=(sha(b),len(b))
        return lives[path]
    def recompute(goal,records,times):
        look=[{f['path']:(f['sha256'],f.get('size')) for f in r['files']} for r in records];most=0
        for k in range(len(records)-1,-1,-1):
            base=records[k];own=look[k];texts={}
            for m in (k-1,k+1):
                if 0<=m<len(records):
                    other={q:v for q,v in look[m].items() if q in own and v!=own[q]}
                    if len(other)<=8:
                        for q,v in other.items():texts.setdefault(q,set()).add(v)
            for q in own:
                if changed(q)>times[k]-600 and own[q][1] is not None and live(q)!=own[q]:texts.setdefault(q,set()).add(live(q))
            most=max(most,len(texts));ways=[];count=1
            for v in texts.values():count*=len(v)+1
            if count>1024:continue
            for combo in itertools.product(*[[own[q],*sorted(v)] for q,v in texts.items()]):ways.append({q:v for q,v in zip(texts,combo) if v!=own[q]})
            for pick in sorted(ways,key=len):
                files=[{**f,'sha256':pick[f['path']][0],**({'size':pick[f['path']][1]} if 'size' in f else {})} if f['path'] in pick else f for f in base['files']]
                if sha(json.dumps({**base,'files':files},ensure_ascii=False,separators=(',',':')).encode())==goal:return base,times[k],pick,most
        return None,None,None,most
    for n,r in sorted(value['entries'].items()):
        g=r['digest'];d=R+B+'/'+n+'/'
        if g is None:continue
        if os.path.isfile(d+g+'.seal.json'):print(n[:8],g[:12],'known to the hub',flush=True);continue
        held=sorted((f for f in glob.glob(d+'*.json') if re.fullmatch('[0-9a-f]{64}\\.json',os.path.basename(f))),key=os.path.getmtime)[-4:]
        base,at,pick,most=recompute(g,[json.load(open(f,encoding='utf8')) for f in held],[os.path.getmtime(f) for f in held])
        if base is None:bad+=1;print(n[:8],g[:12],f'NOT EXPLAINED ({len(held)} records of the hub, up to {most} moved files)',flush=True)
        else:print(n[:8],g[:12],'recomputed, unlike the hub at '+time.strftime('%T',time.localtime(at))+' only in: '+', '.join(q[-60:] for q in pick),flush=True)
    print(value['origin'],value['at'],'EXPLAINED' if not bad else f'{bad} NOT EXPLAINED');return 1 if bad else 0
def main(a):
    if a[0]=='explain':
        value=json.load(open(a[1]));why=gap(value)
        if why:print('proves nothing: '+why);return 3
        return explain(value)
    if a[0]=='read':
        value=take(a[1]);json.dump(value,open(a[2],'w'),indent=1);clock=lambda f:time.strftime('%d %T',time.localtime(f[1]/1000))+f' {f[0]} B' if f else 'none'
        for n,r in value['entries'].items():print(n[:8],'pointer',str(r['digest'])[:12],clock(r['files'].get('current.json')),'| records',clock(r['files'].get('promotions.jsonl')),'|',len(r['files']),'files')
        why=gap(value);print(a[1],value['at'],'NOT WHOLE, proves nothing: '+why if why else 'WHOLE');return 3 if why else 0
    x,y=(json.load(open(f)) for f in a[1:3]);why=gap(x) or gap(y) or (None if x['origin']==y['origin'] else 'two machines')
    if why:print('proves nothing: '+why);return 3
    found,other,foreign=[],[],[]
    known=lambda n,digest:digest is not None and os.path.isfile(R+B+"/"+n+"/"+digest+".seal.json")
    for n in sorted(set(x['entries'])|set(y['entries'])):
        p,q=(v['entries'].get(n,{'files':{},'digest':None}) for v in(x,y))
        if p['digest']!=q['digest'] and not known(n,q['digest']):foreign.append(n)
        if p['digest']!=q['digest']:found.append(f"{n[:8]} pointer {str(p['digest'])[:12]} -> {str(q['digest'])[:12]}")
        for f in sorted(set(q['files'])-set(p['files'])):
            if re.fullmatch('[0-9a-f]{64}[.]json',f) and not known(n,f[:64]) and n not in foreign:foreign.append(n)
        for f in sorted(set(p['files'])|set(q['files'])):
            if p['files'].get(f)!=q['files'].get(f):(found if PUBLISHED.match(f) else other).append(f"{n[:8]} {f[:24]}: {p['files'].get(f)} -> {q['files'].get(f)}")
    if found:print('\n'.join(found))
    print(f"{x['origin']} {x['at']} to {y['at']}: "+(f'{len(found)} traces of a publication' if found else 'no trace of a publication')+f'; {len(other)} other files changed'+(' ('+', '.join(sorted({o.split(' ',1)[1].split(':')[0] for o in other}))+')' if other else ''))
    moved=[n for n in y['entries'] if x['entries'].get(n,{}).get('digest')!=y['entries'][n]['digest']]
    if found:print('RENEWED FROM LIVE: every new pointer is known to the hub' if moved and not foreign else 'NOT EXPLAINED by the hub: '+(', '.join(n[:8] for n in foreign) or 'the same digest was published again'))
    return 0 if not found else 2 if moved and not foreign else 1
if __name__=='__main__':sys.exit(main(sys.argv[1:]))
