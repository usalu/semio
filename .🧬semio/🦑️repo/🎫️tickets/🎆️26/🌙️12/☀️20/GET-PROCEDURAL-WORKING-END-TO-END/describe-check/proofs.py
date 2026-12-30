import re,collections
from common import *
from apps import *
rows=collections.defaultdict(list)
for p in files():
    s=open(p).read()
    for m in re.finditer(r'bounded_first_step_tool_proofs!\s*\{',s):
        i=m.end()-1;d=0;j=i
        while True:
            if s[j]=='{': d+=1
            elif s[j]=='}':
                d-=1
                if d==0: break
            j+=1
        b=s[i:j]
        g=lambda k:(re.search(k+r':\s*([^,\n]+(?:<[^\n]*>)?),\n',b) or [None,'?'])[1].strip()
        owner,ctl,sch,fac=g('owner'),g('controller'),g('artifact_schema'),g('factory')
        t=b[b.index('tools:')+6:]
        if t.strip().startswith('['): tools=re.findall(r'"([^"]+)"',t)
        else: tools=re.findall(r'"([^"]+)"\s*=>',t)
        rows[(owner,ctl,sch)].append((fac,tools,rel(p),line(s,m.start())))
for k,v in rows.items():
    print('##',k)
    for f,t,p,l in v: print('   ',f,len(t),p.split('✳️any/')[-1][-60:],l, '' )
M={'g2e':('EditorApp<Generation2dPlayApp>',),'g2v':('Owner',),'g3e':('EditorApp<Generation3dPlayApp>',),'g3v':('ViewerApp<Generation3dViewer>',),'flow':('EditorApp<FlowPlayApp>',),'pb':('EditorApp<PlaybookPlayApp>',)}
res={k:analyze(k,*v) for k,v in APPS.items() if k!='module'}
for k,(o,) in M.items():
    t=[x for key,v in rows.items() if key[0].split('::')[-1]==o or key[0]==o for r in v for x in r[1]]
    mig=res[k][2]|({'addGeneration','removeGeneration','renameGeneration','selectGeneration','updateGenerationValues'} if k=='flow' else set())
    exp=set(toolids(k))&mig
    print(k,'rows',len(t),'missing',sorted(exp-set(t)),'extra',sorted(set(t)-exp),'dup',[x for x,n in collections.Counter(t).items() if n>1])
