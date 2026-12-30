import os,re
E='/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine'
def mods(root,cfg):
    seen=[]
    def walk(f,istest):
        seen.append((f,istest))
        L=open(f,encoding='utf8').read().split('\n'); path=None; test=False
        for l in L:
            s=l.strip()
            if re.match(r'#\[cfg\(test\)\]$',s): test=True; continue
            m=re.match(r'#\[path\s*=\s*"([^"]+)"\]',s)
            if m: path=m[1]; continue
            md=re.match(r'(?:pub(?:\([a-z]+\))? )?mod (\w+);',s)
            if md:
                t=os.path.normpath(os.path.join(os.path.dirname(f),path or md[1]+'.rs'))
                if os.path.exists(t): walk(t,istest or test)
                else: print('MISSING MOD',f,t)
            if s and not s.startswith('#'): path=None; test=False
    walk(root,False); return seen
for name,root in [('lower',E+'/🗃️session/🦀️.rs'),('upper',E+'/🦀️.rs')]:
    n=set(); t=set()
    for f,istest in mods(root,None):
        txt='\n'.join(l for l in open(f,encoding='utf8').read().split('\n') if not l.lstrip().startswith('//'))
        lines=txt.split('\n')
        for i,l in enumerate(lines):
            found=re.findall(r'\b(semio_\w+|parry3d\w*|serde_json|serde|three_d_\w+)\b(?=::|!)',l)
            cfg=istest or l.startswith('#[cfg(test)]') or (i and lines[i-1].strip()=='#[cfg(test)]')
            (t if cfg else n).update(found)
        for m in re.findall(r'include_str!\("([^"]+)"',txt): 
            if not os.path.exists(os.path.join(os.path.dirname(f),m)): print('MISSING INCLUDE',f,m)
    print(name,'files',len(mods(root,None))); print(' deps',sorted(n)); print(' dev only',sorted(t-n))
