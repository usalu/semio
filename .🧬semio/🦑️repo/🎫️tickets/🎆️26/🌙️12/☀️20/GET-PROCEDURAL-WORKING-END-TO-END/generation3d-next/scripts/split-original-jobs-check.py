import re,glob,os
def strip(s):
    s=re.sub(r'//.*','',s); return re.sub(r'"(?:\\.|[^"\\])*"','""',s)
def uses(t): return re.findall(r'^[ \t]*(?:pub(?:\([a-z]+\))? )?use [^;]+;',t,re.M)
def imported(st):
    st=st.split('use ',1)[1][:-1]
    seg=st[st.index('{')+1:st.rindex('}')].split(',') if '{' in st else [st.split('::')[-1] if ' as ' not in st else st]
    return [x.strip().split(' as ')[-1].split('::')[-1] for x in seg if x.strip()]
files={p:open(p).read() for p in glob.glob('**/*.rs',recursive=True)}
defs={}
for p,t in files.items():
    for m in re.finditer(r'\b(?:fn|struct|enum|const|trait|type|mod) (\w+)',strip(t)): defs.setdefault(m[1],set()).add(p)
imp={p:{n for u in uses(t) for n in imported(u)} for p,t in files.items()}
extern=set().union(*imp.values())
for p,t in sorted(files.items()):
    body=strip(t)
    for u in uses(t): body=body.replace(u,'') 
    body=re.sub(r'^[ \t]*use [^;]+;','',body,flags=re.M)
    own={m[1] for m in re.finditer(r'\b(?:fn|struct|enum|const|trait|type|mod) (\w+)',strip(t))}
    avail=set(imp[p])|own
    glob_super='use super::*' in t
    if glob_super:
        r=files['🦀️.rs']; avail|=imp['🦀️.rs']|{m[1] for m in re.finditer(r'\b(?:fn|struct|enum|const|trait|type|mod) (\w+)',strip(r))}
        if 'deconstruct' in p and 'labels' in p: pass
    refs=set()
    for n in set(defs)|extern:
        if n[0].isupper() and re.search(r'(?<![\w:.])'+n+r'\b',body): refs.add(n)
        elif n[0].islower() and re.search(r'(?<![\w:.])'+n+r'(?:\(|::)',body) and not re.search(r'fn '+n+r'\b',body): refs.add(n)
    miss=sorted(n for n in refs-avail if len(n)>1)
    unused=sorted(n for n in imp[p] if not re.search(r'(?<![\w.])'+n+r'\b',body))
    if p=='🦀️.rs': 
        others=''.join(strip(v) for k,v in files.items() if 'use super::*' in v and not k.startswith('🪜'))+strip(files['📣️notices/🦀️.rs'])
        print('root-only-imports-used-only-by-children',[n for n in unused if re.search(r'(?<![\w.])'+n+r'\b',others)])
    if miss or unused: print(p,'missing',miss,'unused',unused)
