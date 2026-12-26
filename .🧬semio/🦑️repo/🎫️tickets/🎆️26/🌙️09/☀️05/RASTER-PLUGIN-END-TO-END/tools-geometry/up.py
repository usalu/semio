import re,os,sys
exec(open('scan.py',encoding='utf-8').read().split('for n,d,t in sorted(crates):')[0])
want={'semio-hub-raster','semio-hub-raster-component','semio-hub-raster-editor-app','semio-s-artifact-raster-raster','semio-s-artifact-raster-raster-editor','semio-s-artifact-raster-raster-io-formats'}
alldefs=set()
for top in ['✏️s','🌎️hub','🧰️framework']:
    for d,ds,fs in os.walk(os.path.join(root,top)):
        ds[:]=[x for x in ds if x not in('node_modules','target') and not x.startswith('🗑')]
        for f in fs:
            if f.endswith('.rs'):
                c=clean(open(os.path.join(d,f),encoding='utf-8',errors='replace').read())
                alldefs|=set(re.findall(r'\b(?:fn|struct|enum|const|trait|type|mod|static|union)\s+(\w+)',c))
                alldefs|=set(re.findall(r'macro_rules!\s*(\w+)',c)); alldefs|=set(re.findall(r'\bas\s+(\w+)',c))
found=set()
for n,d,t in crates:
    if n not in want: continue
    found.add(n); files=set(); tests.clear()
    walk(os.path.join(d,t.get('lib',{}).get('path','src/lib.rs')),False,files)
    prod=files-tests
    deps={k.replace('-','_') for k in t.get('dependencies',{})}
    miss={}; undefined={}
    for f in prod:
        c=clean(open(f,encoding='utf-8').read())
        c=re.split(r'#\[cfg\(test\)\]\s*mod\s+\w+\s*\{',c)[0]
        for x in set(re.findall(r'(?<![\w:])(semio_\w+)::',c)):
            if x not in deps: miss.setdefault(x,os.path.relpath(f,root)[-90:])
        for u in re.findall(r'\buse\s+((?:semio_\w+|crate|super|formats)::[^;]+);',c):
            u=re.sub(r'\s+as\s+\w+','',u)
            for x in re.findall(r'\b(\w+)\s*(?=[,}]|$)',u):
                if x!='self' and x not in alldefs: undefined[x]=os.path.relpath(f,root)[-90:]
        for x in re.findall(r'\b(?:semio_\w+|crate|formats)(?:::\w+)*::(\w+)',c):
            if x not in alldefs: undefined[x]=os.path.relpath(f,root)[-90:]
    print(n,'files',len(prod),'\n  missing',miss,'\n  undefined',undefined)
print('not found',want-found)
