import re,sys,collections,os
D=sys.argv[1]+'/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
t=open(D+'/🖥️app/🦀️.rs',encoding='utf8').read()
rows=[]
for m in re.finditer(r'bounded_first_step_tool_proofs!\s*\{',t):
    i=m.end();d=1;j=i
    while d:
        c=t[j];d+=(c=='{')-(c=='}');j+=1
    b=t[i:j]
    ids=re.findall(r'"([a-z][A-Za-z0-9]*)"\s*(?==>|,|\]|\s)',b)
    rows+= [(x,t.count('\n',0,m.start())+1) for x in ids]
c=collections.Counter(x for x,_ in rows)
print('rows',len(rows),'unique',len(c))
for x,n in c.items():
    if n>1:print('DUPLICATE',x,[l for y,l in rows if y==x])
src=''
for r,_,fs in os.walk(D):
    if '🧪' in r:continue
    for f in fs:
        if f.endswith('.rs'):src+=open(os.path.join(r,f),encoding='utf8',errors='replace').read()+'\n'
mig=set(re.findall(r'action_interactive_job\(\s*"([A-Za-z0-9]+)"\s*,\s*InteractiveJobClassification::Migrated',src))
wire=dict((a,b) for a,b in re.findall(r'"([A-Za-z0-9]+)"\s+as\s+"([a-z0-9-]+)"',src))
print('migrated literal',len(mig),'wire',len(wire))
print('proof without literal migration:',sorted(set(c)-mig)[:40])
print('migrated without proof:',sorted(mig-set(c))[:40])
print('proof without wire:',sorted(set(c)-set(wire))[:40])
pub=re.findall(r'ArtifactToolPublicationContract\s*\{\s*tool_id\s*:\s*"([A-Za-z0-9]+)"',src)
pc=collections.Counter(pub);print('publication',len(pub),'dups',[x for x,n in pc.items() if n>1],'without proof',sorted(set(pub)-set(c)))
