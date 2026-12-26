import re,collections,sys
F=sys.argv[1]+'/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📢️fault-notices/🦀️.rs'
t=open(F,encoding='utf-8').read()
r=re.findall(r'\(\s*"((?:\\.|[^"\\])*)",\s*LocalizedLabel::\w+\(\s*"((?:\\.|[^"\\])*)",\s*"((?:\\.|[^"\\])*)"',t)
def norm(i):
    n=0;o=''
    for c in i:
        if c in '.-': n+=1;o+='.' if n<=2 else c
        else:o+=c
    return o
def seg(s): return all(p and all(c.islower() or c.isdigit() for c in p) and (i>0 or p[0].islower()) for i,p in enumerate(s.split('-')))
ph=lambda x:sorted(re.findall(r'\{([^}]*)\}',x))
print('rows',len(r),'labels',t.count('LocalizedLabel::'),'dup',[c for c,n in collections.Counter(x[0] for x in r).items() if n>1],'collide',[c for c,n in collections.Counter(norm(x[0]) for x in r).items() if n>1],'blank',[x[0] for x in r if not x[1].strip() or not x[2].strip()],'drift',[x[0] for x in r if ph(x[1])!=ph(x[2])],'grammar',[x[0] for x in r if not(len(x[0].split('.'))>=3 and all(seg(s) for s in x[0].split('.')))])
