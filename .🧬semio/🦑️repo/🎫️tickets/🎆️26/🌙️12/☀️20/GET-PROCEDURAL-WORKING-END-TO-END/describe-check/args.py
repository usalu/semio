import re,collections,json
from common import *
from apps import *
def top(a):
    out=[];d=0;q=False;cur='';i=0
    while i<len(a):
        c=a[i]
        if q:
            cur+=c
            if c=='\\': cur+=a[i+1];i+=2;continue
            if c=='"': q=False
        elif c=='"': q=True;cur+=c
        elif c in '([{': d+=1;cur+=c
        elif c in ')]}': d-=1;cur+=c
        elif c==',' and d==0: out.append(cur);cur=''
        else: cur+=c
        i+=1
    return out+[cur]
n=0
for p in files():
    s=open(p).read()
    for m in re.finditer(r'\.\s*(action_args|command_args|with_args)\s*\(',s):
        try: a,_=balanced(s,m.end()-1)
        except ValueError: continue
        v=a if m.group(1)=='with_args' else (top(a)+[''])[1]
        k=v.find('[')
        if k<0: continue
        elems=top(v[k+1:v.rindex(']')])
        ids=[]
        for e in elems:
            x=re.search(r'ActionArgDef::(\w+)\(\s*"([^"]*)"',e)
            if x: ids.append(x.group(2).split('.')[0] if x.group(1)=='shared' else x.group(2))
            if x and x.group(1)=='select' and re.search(r'vec!\[\s*\]',e): print('EMPTY SELECT',rel(p),line(s,m.start()))
        n+=1
        d=[i for i,c in collections.Counter(ids).items() if c>1]
        if d: print('DUP ARG',rel(p),line(s,m.start()),d)
print(n,'arg lists')
