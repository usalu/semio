"""🥇 Who leads in an area: for a machine's held files (c.json) below a path part (base: the head at the machine's own cursors), all journal entries after the machine's base by author and day, whether live's text is older than that base (put back by accident), and how much of live's added lines the machine's text has. Usage: lead-of-area.py <m12> <path part>"""
import collections,glob,json,os,sys,time
m,A=sys.argv[1:3];U=os.path.expanduser('~/.local/share/semio/unsealed-2026-12-29/');R='/Users/ueli/Documents/semio/';S='/Users/Shared/semio-store/v1/';H={e['path']:e for e in json.load(open(U+f'bring-{m}/c.json')) if A in e['path'] and '🎫️tickets' not in e['path']};E=collections.defaultdict(list);cur=json.load(open(S+f'origins/g1-{m}/attest.json'))['cursors'];IN={}
for f in glob.glob(S+'origins/*/segments/*.jsonl'):
    g=f.split('/')[-3];seg=int(os.path.basename(f)[:-6]);c=cur.get(g,{});k0=(c.get('segment',-1),c.get('bytes',0));pos=0
    for l in open(f,'rb'):
        pos+=len(l);l=l.decode(errors='replace')
        if A in l:
            q=l[l.find('"path":"')+8:];q=q[:q.find('"')]
            if q in H: e=json.loads(l);E[q].append((e['hlc'],e['hlc'].split('-',2)[2],e.get('sha256'),e.get('base')));IN[e['hlc'],q]=g=='g1-'+m or (seg,pos)<=k0
L=lambda t:collections.Counter(x for x in(y.strip() for y in t.split('\n')) if len(x)>3);C=collections.Counter();D=collections.Counter();T=collections.Counter()
for p,e in H.items():
    x=sorted(E[p]);pre=[v for v in x if IN[v[0],p]];post=[v for v in x if not IN[v[0],p]];b=pre[-1][2] if pre else post[0][3] if post else None;x=pre;i=len(pre)-1;l=open(R+p,errors='replace').read() if os.path.isfile(R+p) else '';import hashlib;lh=hashlib.sha256(l.encode(errors='surrogateescape')).hexdigest() if l else None;olds={v[2] for v in x[:i]}|{v[3] for v in x[:i+1]}
    C['live older than the base' if lh in olds else 'no base known' if not b else 'live newer']+=1
    for v in post: D[(v[1],time.strftime('%d.%m.',time.localtime(int(v[0][:13])/1000)))]+=1
    bf=S+f'blobs/{b[:2]}/{b}' if b else None
    if bf and os.path.isfile(bf):
        B,O,V=L(open(bf,errors='replace').read()),L(open(e['text'],errors='replace').read()),L(l);la=V-B;T['live added']+=sum(la.values());T['of them in the machine text']+=sum((la&O).values());T['machine added']+=sum((O-B).values())
print(time.strftime('%T'),m,A,len(H),'held files',dict(C),dict(T));print(D.most_common(12))
