import re
from common import *
table=set(re.findall(r'^\s*"([A-Za-z0-9]+\.[A-Za-z0-9]+)" => \(',open(S+'/🧰️framework/🔨️modules/🛂️manifest/🧮️arg-schema/🤝️shared-arguments/🦀️.rs').read(),re.M))
n=0
for p in files(ROOTS+['🧰️framework','✏️s/🔨️modules'] ):
    s=open(p).read()
    for m in re.finditer(r'ActionArgDef::shared\(\s*([^)]*)\)',s):
        a=m.group(1).strip(); n+=1
        lit=re.fullmatch(r'"([^"]*)"',a)
        if not lit: print('NONLITERAL',rel(p),line(s,m.start()),a)
        elif lit.group(1) not in table: print('UNDECLARED',rel(p),line(s,m.start()),a)
print(n,'calls,',len(table),'keys')
