"""🔗️ Every way out of an overlay into the live checkout: symbolic links whose target lies in it (grouped by place), hard links shared with it, everything else is a file of its own. Usage: python3 -I overlay-links.py <overlay>"""
import collections,os,sys
O=sys.argv[1].rstrip('/');L='/Users/ueli/Documents/semio';link=collections.Counter();ex={};hard=collections.Counter();files=collections.Counter();kinds=collections.Counter()
for at,ds,fs in os.walk(O):
    for n in ds+fs:
        p=at+'/'+n;r=p[len(O)+1:];s=os.lstat(p)
        parts=r.split('/');g='/'.join(parts[:3] if parts[0]=='.cache' else parts[:1]) if 'node_modules' not in parts else 'node_modules of '+('root' if parts[0]=='node_modules' else parts[0])
        if os.path.islink(p):
            t=os.readlink(p);t=t if t.startswith('/') else os.path.normpath(at+'/'+t)
            if t==L or t.startswith(L+'/'):
                k=(g,'folder' if os.path.isdir(p) else 'file' if os.path.exists(p) else 'broken');link[k]+=1;ex.setdefault(k,r+' -> '+t[len(L)+1:]);kinds[(g,os.access(p,os.W_OK))]+=1
        elif n in fs and s.st_nlink>1: hard[g]+=1;ex.setdefault(('hard',g),r)
        elif n in fs: files[g]+=1
print('LINKS INTO LIVE');[print(v,k,'|',ex[k][:210]) for k,v in link.most_common()]
print('HARD LINKS (more than one name)');[print(v,k,'|',ex[('hard',k)][:200]) for k,v in hard.most_common(12)]
print('OWN FILES',files.most_common(8))
