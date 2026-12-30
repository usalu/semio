"""🧵 For a machine whose sync stands (m12, m05): joins its held files with live, base = the fleet's head at the machine's own cursors. Where `nearest-base.py` found an older version nearer to the machine's text (read, but never written there), that one is the base. Clean results as texts in the unsealed folder, list `bring-<m>/joined.json` (path, state, sha256, conflicts, base, live). States: base-is-live (a plain edit), clean, contained, conflict, no base. Line ends are turned where live has none. Usage: join-by-cursor.py <m12>"""
import collections,glob,hashlib,json,os,subprocess,sys,tempfile,time
m=sys.argv[1];U=os.path.expanduser('~/.local/share/semio/unsealed-2026-12-29/');R='/Users/ueli/Documents/semio/';S='/Users/Shared/semio-store/v1/';H={e['path']:e for e in json.load(open(U+f'bring-{m}/c.json')) if '🎫️tickets' not in e['path']};cur=json.load(open(S+f'origins/g1-{m}/attest.json'))['cursors'];pre={};post={};T=tempfile.mkdtemp();h=lambda b:hashlib.sha256(b).hexdigest()
for f in glob.glob(S+'origins/*/segments/*.jsonl'):
    g=f.split('/')[-3];seg=int(os.path.basename(f)[:-6]);c=cur.get(g,{});k=(c.get('segment',-1),c.get('bytes',0));pos=0
    for l in open(f,'rb'):
        pos+=len(l);i=l.find(b'"path":"')
        if i<0: continue
        q=l[i+8:l.find(b'"',i+8)].decode(errors='replace')
        if q not in H: continue
        e=json.loads(l)
        if g=='g1-'+m or (seg,pos)<=k:
            if e['hlc']>pre.get(q,('',))[0]: pre[q]=(e['hlc'],e.get('sha256'))
        elif q not in post or e['hlc']<post[q][0]: post[q]=(e['hlc'],e.get('base'))
NB={o['path']:o['nearest'] for o in json.load(open(U+f'{m}-nearest.json'))} if os.path.isfile(U+f'{m}-nearest.json') else {};C=collections.Counter();out=[];A=collections.defaultdict(collections.Counter)
for p,e in H.items():
    own=open(e['text'],'rb').read();live=open(R+p,'rb').read() if os.path.isfile(R+p) else None;b=pre.get(p,(0,None))[1] or (post.get(p) or (0,None))[1] or (h(live) if live and p not in post else None);b=NB.get(p,b);n=0;sha=None
    if live is None: st='live has no such file'
    elif b==h(live): st='base-is-live'
    elif not b or not os.path.isfile(S+f'blobs/{b[:2]}/{b}'): st='no base'
    elif b'\0' in own[:8000]+live[:8000]: st='binary'
    else:
        base=open(S+f'blobs/{b[:2]}/{b}','rb').read()
        if b'\r\n' in own+base and b'\r\n' not in live: own=own.replace(b'\r\n',b'\n');base=base.replace(b'\r\n',b'\n')
        for k,v in(('l',live),('b',base),('o',own)): open(T+'/'+k,'wb').write(v)
        r=subprocess.run(['git','merge-file','-p','--diff3',T+'/l',T+'/b',T+'/o'],capture_output=True);n=r.returncode;st='conflict' if 0<n<128 else 'error' if n else 'contained' if r.stdout==live else 'clean'
        if st=='clean':
            sha=h(r.stdout);f=U+'texts/'+sha
            if not os.path.isfile(f): open(f+'.part','wb').write(r.stdout);os.replace(f+'.part',f)
    C[st]+=1;A['/'.join(p.split('/')[:3])][st]+=1;out.append({'path':p,'state':st,'sha256':sha or e['sha256'],'conflicts':n,'base':b,'live':h(live) if live else None,'reason':e.get('reason')})
json.dump(out,open(U+f'bring-{m}/joined.json','w'),ensure_ascii=False,indent=0);print(time.strftime('%T'),m,len(H),dict(C))
for a,c in sorted(A.items(),key=lambda x:-sum(x[1].values()))[:14]: print('  ',a,dict(c))
print(collections.Counter((o['state'],o['reason']) for o in out).most_common(12))
