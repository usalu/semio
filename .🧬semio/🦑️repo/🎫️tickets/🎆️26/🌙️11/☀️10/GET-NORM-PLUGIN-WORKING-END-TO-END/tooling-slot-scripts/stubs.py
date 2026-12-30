import json,os,glob,re
S='/private/tmp/claude-501/s/630522798485/scratchpad';W='/Users/ueli/Documents/semio';C=S+'/slot';N=C+'/node_modules/@semio-tech'
made=0;miss=0
for d in glob.glob(W+'/node_modules/@semio-tech/*'):
    real=os.path.realpath(d)
    if not real.startswith(W+'/') or '/node_modules/' in real[len(W):]: continue
    target=C+real[len(W):]
    if not os.path.isfile(target+'/package.json'): miss+=1;continue
    j=json.load(open(target+'/package.json'));ex=j.get('exports') or {'.':j.get('module') or j.get('main') or './index.ts'}
    if isinstance(ex,str) or not all(k.startswith('.') for k in ex): ex={'.':ex}
    out=N+'/'+os.path.basename(d);os.makedirs(out,exist_ok=True);new={}
    for n,(k,v) in enumerate(ex.items()):
        while isinstance(v,dict): v=v.get('bun') or v.get('import') or v.get('default') or v.get('types') or next(iter(v.values()))
        if not isinstance(v,str) or '*' in k: continue
        f=os.path.normpath(target+'/'+v)
        if not os.path.isfile(f): continue
        rel=os.path.relpath(f,out);rel=rel if rel.startswith('.') else './'+rel
        if f.endswith('.json'): stub=f's{n}.js';body=f'export {{default}} from {json.dumps(rel)};\n'
        else:
            stub=f's{n}.ts';text=open(f,errors='replace').read();body=f'export * from {json.dumps(rel)};\n'
            if re.search(r'^export default\b|as default\b',text,re.M): body+=f'export {{default}} from {json.dumps(rel)};\n'
        open(out+'/'+stub,'w').write(body);new[k]='./'+stub
    json.dump({'name':j['name'],'type':'module','exports':new},open(out+'/package.json','w'));made+=1
print('stub packages',made,'outside copy',miss,'links',sum(os.path.islink(os.path.join(r,x)) for r,ds,fs in os.walk(C) for x in ds+fs))
r=[json.loads(l) for l in open(S+'/res-base.jsonl')]
open(S+'/res-base1.jsonl','w').writelines(json.dumps(x,ensure_ascii=False)+'\n' for x in r)
keep=[x for x in r if x['r']=='absent' or x['r'].split()[0].endswith('/0')]
open(S+'/res-base.jsonl','w').writelines(json.dumps(x,ensure_ascii=False)+'\n' for x in keep);print('rerun',len(r)-len(keep))
