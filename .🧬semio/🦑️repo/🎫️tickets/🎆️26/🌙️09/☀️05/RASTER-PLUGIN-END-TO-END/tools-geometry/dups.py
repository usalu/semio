import os,re,collections
exec(open('scan.py',encoding='utf-8').read().split('for n,d,t in sorted(crates):')[0])
files=set()
for n,d,t in crates:
    if ('raster' in n and not n.endswith(('tests','testkit','companion'))) and ('s-artifact-raster' in n or 'hub-raster' in n):
        s=set(); tests.clear(); walk(os.path.join(d,t.get('lib',{}).get('path','src/lib.rs')),False,s); files|=s-tests
def body(p):
    try: c=open(p,encoding='utf-8').read()
    except OSError: return ''
    return re.split(r'#\[cfg\(test\)\]\s*mod\s+\w+\s*\{',c)[0]
pats={'call':r'\.(command|action|tool|utility|interaction|dialog|window_kind|panel_tab|tutorial|step|media_port|mode|measure|setting|shortcut|keybinding|schema|codec|composer|deserializer|serializer|artifact|claim|capability)\(\s*"([^"]+)"',
      'row':r'(?m)^\s*"([\w.\-]+)"\s+as\s+"[\w\-]+"\s*=>','map':r'"(\w+)"\s*=>\s*media_export::',
      'factory':r'\bdownload\("(\w+)"\)','id':r'\bid:\s*"([^"]+)"','tuple':r'(?m)^\s*\(\s*"([a-z][\w.\-]+)",\s*"(composer|[a-z\-]+)"'}
print(len(files),'files')
for f in sorted(files):
    c=body(f); rel=f.split('✳️any/')[-1]
    for k,p in pats.items():
        got=collections.Counter(m if isinstance(m,str) else m[:2] if k=='call' else m[0] for m in re.findall(p,c))
        d={str(a):b for a,b in got.items() if b>1}
        if d: print('KEY',k,rel[-80:],d)
    r=f[len(root)+1:]
    lines=collections.Counter(l.strip() for l in c.split('\n') if len(l.strip())>45 and '"' in l and not l.strip().startswith('//'))
    old=[collections.Counter(l.strip() for l in body(b+'/'+r).split('\n')) for b in ('/private/tmp/l1','/Users/ueli/Documents/semio')]
    d=[a for a,b in lines.items() if b>1 and b>max(o[a] for o in old)]
    if d: print('LINE',rel[-90:],len(d),[x[:110] for x in d[:6]])
