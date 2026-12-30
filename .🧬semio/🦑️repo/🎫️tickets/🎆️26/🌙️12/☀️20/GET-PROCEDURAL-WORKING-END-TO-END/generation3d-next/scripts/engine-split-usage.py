import os,re
E='/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine'
def code(p):
    return '\n'.join(l for l in open(p,encoding='utf8').read().split('\n') if not l.lstrip().startswith('//'))
def files(dirs,tests):
    out=[]
    for d in dirs:
        for b,_,fs in os.walk(os.path.join(E,d)):
            if ('🧪️tests' in b)!=tests: continue
            out+=[os.path.join(b,f) for f in fs if f.endswith('.rs')]
    return out
LOW=['🗃️session']
UP=['⏱️operation-jobs','🎯️one-shot-solving','🔀️boolean-transform-and-copy','🔌️brep-kernel-implementation','🖼️primitive-preview','🧠️brep-session-state','🧹️retirement']
root=open(E+'/🦀️.rs').read()
names=[]
for m in re.finditer(r'^(?:#\[cfg\(test\)\] )?(pub )?use (.*);$',root,re.M):
    body=m[2]
    def expand(s,prefix=''):
        s=s.strip()
        if '{' in s:
            i=s.index('{'); pre=prefix+s[:i]; inner=s[i+1:s.rindex('}')]
            depth=0;cur=''
            for c in inner+',':
                if c==',' and depth==0:
                    if cur.strip(): expand(cur,pre)
                    cur=''
                else:
                    depth+=c=='{';depth-=c=='}';cur+=c
        else:
            n=s.split(' as ')[-1].split('::')[-1]
            names.append((n,prefix+s,bool(m[1])))
    expand(body)
low=' '.join(code(p) for p in files(LOW,False)); up=' '.join(code(p) for p in files(UP,False))
for n,path,pub in names:
    if n=='*': continue
    print('%s %s low=%d up=%d %s'%('pub' if pub else '   ',n,len(re.findall(r'\b%s\b'%n,low)),len(re.findall(r'\b%s\b'%n,up)),path))
print('=== tests-only / upper')
tf=[p for p in files(['🧪️tests/🔀️booleans','🧪️tests/⚖️corner-three-radii','🧪️tests/⚖️corner-canal','🧪️tests/⚖️corner-radii','🧪️tests/⚖️variable-corner','🧪️tests/⚖️tangent-chain','🧪️tests/🧱️primitive-and-curve-constructors'],True)+files(['⏱️operation-jobs','🔀️boolean-transform-and-copy'],True)]
tt=' '.join(code(p) for p in tf)
t_low=' '.join(code(p) for p in files(LOW,True))
import sys
for n,path,pub in names:
    a=len(re.findall(r'(?<![\.\w:])%s\b(?!\s*:[^:])'%n,up)); b=len(re.findall(r'(?<![\.\w:])%s\b'%n,tt)); c=len(re.findall(r'(?<![\.\w:])%s\b'%n,t_low))
    l=len(re.findall(r'(?<![\.\w:])%s\b'%n,low))
    if n!='*': print(n,'P' if pub else '-','up=%d uptest=%d low=%d lowtest=%d'%(a,b,l,c))
