import json,glob,sys,re
root='/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation'
d_=sys.argv[1]; idx=json.load(open(d_+'/index.json'))
pat=re.compile(r'hardiness|hardy (?:to|down)|\bUSDA\b|\bzones? \d|°\s?C|frost (?:to|down|resist|toler)|Winterhärte|Frost(?:härte|fest)|Klimazone|WHZ',re.I)
for p in sorted(glob.glob(root+'/*/🌱️habitat/🔣️.json')):
    n=p.split('/')[-3]
    if len(sys.argv)>2 and n not in sys.argv[2].split(','): continue
    d=json.load(open(p))['habitat']
    print('##',n,d['climate']['hardinessC'],d['species'])
    seen=set()
    for r in d['references']:
        u=r.get('url')
        if u in seen or u not in idx: continue
        seen.add(u); L=open(d_+'/'+idx[u]+'.txt').read().split('\n')
        hits=[]
        for i,l in enumerate(L):
            if 'ncsu.edu' in u and re.search(r'USDA Plant Hardiness Zone',l):
                z=' '.join(L[i:i+14]); hits.append(' '.join(re.findall(r'\b\d{1,2}[ab]\b',z)))
                break
            if 'pfaf.org' in u:
                m=re.search(r'USDA hardiness[: ]*[\d]+ ?- ?\d+|USDA hardiness[: ]*\d+',l)
                if m: hits.append(m.group()); break
                continue
            if 'ncsu' not in u and pat.search(l) and not l.startswith('URL'):
                m=pat.search(l); hits.append(l[max(0,m.start()-100):m.end()+130])
        if hits: print('  ',u.replace('https://','')[:90],' || '.join(hits[:3])[:600])
