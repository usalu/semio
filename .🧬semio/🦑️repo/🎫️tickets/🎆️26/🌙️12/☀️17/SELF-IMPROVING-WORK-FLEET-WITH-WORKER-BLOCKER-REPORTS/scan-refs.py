import re,subprocess,sys,json,os
root=sys.argv[1];out=sys.argv[2];names=set(open(sys.argv[3]).read().split())
alt=names|{n.replace('-','_') for n in names}
files=subprocess.run(['git','ls-files','-z','--cached','--','*.toml','*.lock','*.rs','*.json','*.ts','*.py','*.md'],cwd=root,capture_output=True).stdout.decode().split('\0')
tok=re.compile(r'semio[-_][A-Za-z0-9_-]+')
hits={}
for f in files:
    if not f or f.startswith('.🧬semio/🦑️repo/🎫️tickets'):continue
    try:t=open(os.path.join(root,f),encoding='utf8').read()
    except Exception:continue
    c=sum(1 for m in tok.findall(t) if m in alt)
    if c:hits[f]=c
json.dump(hits,open(out,'w'),ensure_ascii=False,indent=0)
print(len(files),len(hits),sum(hits.values()))
