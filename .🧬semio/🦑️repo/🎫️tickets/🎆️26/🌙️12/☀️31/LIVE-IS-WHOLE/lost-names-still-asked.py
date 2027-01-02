"""📣️ Of the replaced texts that lost names: which lost function, type or constant does some other file on live still name, and does any file define it. One pass over the tracked sources for all names. Reads only. Usage, from the checkout root: python3 -I lost-names-still-asked.py <list.tsv> <measured.tsv>"""
import collections,glob,os,re,subprocess,sys
W='/Users/Shared/semio-store/v1/blobs/';M={(c[1],c[4]) for c in(l.rstrip('\n').split('\t') for l in open(sys.argv[2],encoding='utf8')) if c[5]=='names gone'};N=collections.defaultdict(set)
D=re.compile(r'^\s*(?:export\s+|pub(?:\([^)]*\))?\s+|async\s+|unsafe\s+|default\s+|readonly\s+)*(?:fn|function|const|type|interface|struct|enum|trait|class|mod)\s+(\w{5,})')
for l in open(sys.argv[1],encoding='utf8'):
    c=l.rstrip('\n').split('\t')
    if len(c)<8 or (c[0],c[7]) not in M or not os.path.isfile(c[7]):continue
    t=open(glob.glob(W+c[5][:2]+'/'+c[5]+'*')[0],encoding='utf8',errors='replace').read();v=open(c[7],encoding='utf8',errors='replace').read()
    for x in t.split('\n'):
        m=D.match(x)
        if m and len(x)-len(x.lstrip())<=4 and not re.search(r'\b'+m[1]+r'\b',v):N[m[1]].add((c[0],c[1],c[2],c[7]))
w=set(N);T=re.compile(r'\w{5,}');use=collections.defaultdict(list);own=collections.defaultdict(set)
F=subprocess.run(['git','-c','core.quotepath=off','ls-files','--cached','--others','--exclude-standard','--','🧰️framework','✏️s','🌎️hub'],capture_output=True,text=True).stdout.split('\n')
for f in F:
    if not f.endswith(('.rs','.ts','.tsx')) or not os.path.isfile(f):continue
    t=open(f,encoding='utf8',errors='replace').read();h=w&set(T.findall(t))
    if not h:continue
    for i,x in enumerate(t.split('\n'),1):
        m=D.match(x)
        for n in h&set(T.findall(x)):(own[n].add(f) if m and m[1]==n else use[n].append((f,i)))
for n in sorted(w):
    u=[x for x in use[n] if x[0] not in own[n]]
    if not u:continue
    o=sorted(N[n])[0];print('NOWHERE DEFINED' if not own[n] else f'defined in {len(own[n])}',n,len(u),' ; '.join(f'{a}:{b}' for a,b in u[:2]),'was in',o[3],*o[:3],sep='\t')
print(len(w),'lost definitions looked for')
