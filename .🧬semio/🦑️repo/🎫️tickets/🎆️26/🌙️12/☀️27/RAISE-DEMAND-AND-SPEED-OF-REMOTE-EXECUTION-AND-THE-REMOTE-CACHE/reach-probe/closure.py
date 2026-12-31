import os,re,time,hashlib
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/'
rx=re.compile(r'''(?:from\s*|import\s*\(?\s*)["'](\.{1,2}/[^"']+)["']''')
for t in ['🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/📮️submitted/🟦️.ts','🌐️remote-execution/🗓️scheduler/🧪️tests/🧊️cooldown/🟦️.ts','🌐️remote-execution/🧱️actions/🧪️tests/🟦️.ts','🚉️land/🧪️tests/🟦️.ts','🔬️test-file/🧪️tests/🟦️.ts']:
    start=L+t
    if not os.path.isfile(start):print('absent',t);continue
    s=time.time();seen=set();todo=[os.path.normpath(start)];b=0
    while todo:
        p=todo.pop()
        if p in seen or not os.path.isfile(p):continue
        seen.add(p);d=open(p,'rb').read();b+=len(d);hashlib.sha256(d).digest()
        if p.endswith(('.ts','.tsx','.mjs','.js')):
            todo+=[os.path.normpath(os.path.join(os.path.dirname(p),m)) for m in rx.findall(d.decode('utf8','replace'))]
    print(len(seen),'files',b//1000,'KB',round(time.time()-s,2),'s',t)
