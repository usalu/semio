import os,re
S='/Users/ueli/.l/3f08/c/f58975f9e9af'
ROOTS=['✏️s/🔌️plugins/🌀️procedural','✏️s/🔌️plugins/🌊️flow','✏️s/🔌️plugins/📖️playbook','🌎️hub/🧩️compositions/🌀️procedural','🌎️hub/🧩️compositions/🌊️flow','🌎️hub/🧩️compositions/📖️playbook']
def files(roots=ROOTS,tests=False):
    for r in roots:
        for d,ds,fs in os.walk(os.path.join(S,r)):
            ds[:]=[x for x in ds if x not in('node_modules','target','dist') and (tests or '🧪️' not in x)]
            for f in fs:
                if f.endswith('.rs'): yield os.path.join(d,f)
def rel(p): return p[len(S)+1:]
def line(s,i): return s.count('\n',0,i)+1
