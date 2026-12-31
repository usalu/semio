"""📤️ What one machine sent since a moment: by operation, whether each put replaced the newest text live had by the journals of all machines (its base says which text it knew), and what became of it. Reads only. Usage: what-went-out.py <g1-m01> <epoch seconds> <out.tsv>"""
import collections,glob,json,os,sys,time
m,cut,out=sys.argv[1],float(sys.argv[2]),sys.argv[3];S='/Users/Shared/semio-store/v1/origins/';L='/Users/ueli/Documents/semio/'
hl=lambda h:(int(h.split('-')[0]),int(h.split('-')[1]));f=lambda t:time.strftime('%d.%m. %H:%M:%S',time.localtime(t/1000))
mine=[]
for n in glob.glob(S+m+'/segments/[0-9]*.jsonl'):
    if os.path.getmtime(n)<cut:continue
    for l in open(n,'rb'):
        try:e=json.loads(l)
        except ValueError:continue
        if e.get('path') and hl(e['hlc'])[0]/1000>=cut:mine.append(e)
P={e['path'] for e in mine};H=collections.defaultdict(list)
for n in glob.glob(S+'*/segments/[0-9]*.jsonl'):
    o=n.split('/')[-3]
    for l in open(n,encoding='utf8',errors='replace'):
        i=l.find('"path":"')
        if l[i+8:l.find('"',i+8)] in P:
            try:e=json.loads(l)
            except ValueError:continue
            H[e['path']].append((hl(e['hlc']),o,e.get('operation'),e.get('sha256'),e.get('base')))
C=collections.Counter();rows=[]
for e in mine:
    k=hl(e['hlc']);old=[x for x in sorted(H[e['path']]) if x[0]<k];new=[x for x in sorted(H[e['path']]) if x[0]>k and x[1]!=m]
    b=old[-1] if old else None
    if e['operation']=='delete':c='delete: text of '+(b[1] if b else 'nobody')
    elif not b:c='new path'
    elif b[2]=='delete':c='path was deleted by '+b[1]+', back again'
    elif b[3]==e.get('sha256'):c='same text again'
    elif e.get('base')==b[3]:c='edit on the newest text'
    elif b[1]==m:c='its own next text'
    else:c='REPLACED a text it did not know'+(' (no base)' if not e.get('base') else '')
    C[c]+=1;rows.append((f(k[0]),e['operation'],c,b and b[1],b and f(b[0][0]),'later changed' if new else '',e['path'],e.get('sha256'),b and b[3]))
rows.sort();open(out,'w').write('\n'.join('\t'.join(map(str,r)) for r in rows)+'\n')
print(len(mine),'entries,',len(P),'paths,',rows[0][0],'to',rows[-1][0]);[print(n,c) for c,n in C.most_common()]
print('areas',collections.Counter('ticket' if p.startswith('.🧬semio/') else '.git' if p.startswith('.git/') else '/'.join(p.split('/')[:3]) for p in P).most_common(12))
print('by minute',sorted(collections.Counter(r[0][:12] for r in rows).items()))
