import os,re
exec(open('scan.py',encoding='utf-8').read().split('for n,d,t in sorted(crates):')[0])
for n,d,t in crates:
    if n not in('semio-s-artifact-raster-raster-editor','semio-hub-raster'): continue
    files=set(); tests.clear(); walk(os.path.join(d,t['lib']['path']),False,files)
    for f in files-tests:
        c=open(f,encoding='utf-8').read()
        c=re.split(r'#\[cfg\(test\)\]\s*mod\s+\w+\s*\{',c)[0]
        k=len(re.findall(r'RasterCommand::ExportWebp',c))
        if k or 'RasterCommand::ExportPng' in c: print(f[-70:],'ExportWebp',k,'ExportSvg',c.count('RasterCommand::ExportSvg'),'ExportPng',c.count('RasterCommand::ExportPng'))
