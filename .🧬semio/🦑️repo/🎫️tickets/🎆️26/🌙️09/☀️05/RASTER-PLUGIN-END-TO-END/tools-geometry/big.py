import os,re
exec(open('/private/tmp/claude-501/s/410251243752/scratchpad/scan.py',encoding='utf-8').read().split('for n,d,t in sorted(crates):')[0])
for n,d,t in crates:
    if n=='semio-s-artifact-raster-raster-editor':
        files=set(); tests.clear(); walk(os.path.join(d,t['lib']['path']),False,files)
        rows=[]
        for f in files:
            c=open(f,encoding='utf-8').read()
            inline=sum(len(m.group(0).encode()) for m in re.finditer(r'#\[cfg\(test\)\]\s*(?:pub(?:\([a-z]+\))?\s+)?mod\s+\w+\s*\{.*\Z',c,re.S))
            rows.append((len(c.encode()) if f in tests else inline,'file' if f in tests else 'inline',os.path.relpath(f,root).split('✳️any/')[-1]))
        print(sum(os.path.getsize(f) for f in files))
        for r in sorted(rows,reverse=True)[:10]:
            if r[0]: print(r)
