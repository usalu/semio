import os
exec(open('scan.py',encoding='utf-8').read().split('for n,d,t in sorted(crates):')[0])
want=['semio-s-artifact-raster-raster-io-formats','semio-s-artifact-raster-raster-editor','semio-s-artifact-raster-raster','semio-hub-raster','semio-hub-raster-editor-app','semio-hub-raster-component']
def read(p):
    try: return open(p,'rb').read()
    except OSError: return None
for n,d,t in crates:
    if n not in want: continue
    files=set(); tests.clear(); walk(os.path.join(d,t.get('lib',{}).get('path','src/lib.rs')),False,files)
    for f in sorted(files-tests)+[os.path.join(d,'Cargo.toml')]:
        r=os.path.relpath(f,root)
        a=read(f); l1=read('/private/tmp/l1/'+r); live=read('/Users/ueli/Documents/semio/'+r)
        if a!=l1: print(n.replace('semio-s-artifact-raster-','').replace('semio-',''),'| l1:',('missing' if l1 is None else 'DIFF'),'| live:',('same' if a==live else 'DIFF'),'|',r.split('✳️any/')[-1])
