"""✂️ Splits the main test of the start code into parts of a few cases, each run in a process of its own, as two check stages: on live's text and with the repair. Never land them."""
import hashlib,json,os,re,shutil,sys
R='/Users/ueli/Documents/semio/';H=os.path.expanduser('~/.local/share/semio/');F='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧪️tests/🚦️trampoline/';SIZE=int(sys.argv[1]) if len(sys.argv)>1 else 5
text=open(R+F+'🟦️.ts',encoding='utf8').read();starts=[m.start() for m in re.finditer(r'^test[\.(]',text,re.M)]
assert text.count('\ntest(')+text.count('\ntest.')==len(starts);head=text[:starts[0]];cases=[text[a:b] for a,b in zip(starts,starts[1:]+[len(text)])]
between=''
for i,c in enumerate(cases):
    ends=[m.end() for m in re.finditer(r'^\}.*\);?[ \t]*$',c,re.M)];assert ends,'no end: '+c[:80]
    between+=c[ends[0]:].strip('\n')+'\n' if c[ends[0]:].strip() else '';cases[i]=c[:ends[0]]+'\n\n'
head+=between
parts=[''.join(cases[i:i+SIZE]) for i in range(0,len(cases),SIZE)];names=[f'part-{i+1}.test.ts' for i in range(len(parts))]
sha=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest()
for name,under in (('check-start-cases-LIVE-stage',None),('check-start-cases-REPAIR-stage',sys.argv[3] if len(sys.argv)>3 else 'promotion-survives-an-edit-stage')):
    N=H+name+'/';shutil.rmtree(N,ignore_errors=True);bases,deletes={},[]
    if under:
        stage=json.load(open(H+under+'/stage.json'));bases.update(stage['bases']);deletes=stage.get('deletes') or [];shutil.copytree(H+under+'/tree',N+'tree');shutil.copytree(H+under+'/base',N+'base')
        for p,b in bases.items():assert (sha(R+p) if os.path.isfile(R+p) else None)==b,'live moved: '+p
    os.makedirs(N+'tree/'+F,exist_ok=True);os.makedirs(N+'base',exist_ok=True)
    for n,part in zip(names,parts):open(N+'tree/'+F+n,'w',encoding='utf8').write(head+part);bases[F+n]=None
    json.dump({'version':1,'id':name,'lane':'agent','title':'Check only, never land: the main test of the start code in parts','after':[],'bases':bases,'deletes':deletes},open(N+'stage.json','w'),ensure_ascii=False,indent=2)
print(len(cases),'cases in',len(parts),'parts');open(sys.argv[2],'w',encoding='utf8').write('\n'.join(F+n for n in names)) if len(sys.argv)>2 else None
for i,c in enumerate(cases):print(f'{i//SIZE+1}: {c[6:96]}')
