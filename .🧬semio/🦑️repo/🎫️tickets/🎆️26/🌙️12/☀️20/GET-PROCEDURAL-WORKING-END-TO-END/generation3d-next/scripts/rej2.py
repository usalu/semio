import os,glob,re,sys
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/generation2d-next"
names="c-1-refresh-scope c-2-keep c-3-scene c-4-path b2-direct c-5- c-6- c-7- c-8- c-9- c-10- c-11- c-12- c-13- c-14-".split()
patches={n:open(glob.glob(G+'/'+n+'*.patch')[0]).read() for n in names}
for d,_,fs in os.walk('.'):
    for f in fs:
        if not f.endswith('.rej'): continue
        p=os.path.join(d,f)
        body=open(p,errors='replace').read()
        hs=re.split(r'(?m)^(?=@@)',body)[1:]
        for h in hs:
            ch="\n".join(l for l in h.split('\n')[1:] if l[:1] in '+-')
            if not ch: continue
            for n,t in patches.items():
                if f[:-4] and p[2:-4] in t and ch in t: print(n,p,h.split('\n')[0])
