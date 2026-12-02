import os,re,sys
GATE=os.path.abspath('/Users/ueli/Documents/semio/🧰️framework/🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts')
def rel(p):
    r=os.path.relpath(GATE,os.path.dirname(os.path.abspath(p)))
    return r if r.startswith('.') else './'+r
def addimport(s,p,after_regex=r'^import[^\n]*\n'):
    if 'storeGateV1' in s.split('\n',30)[0:30].__str__() and 'store-gate' in s: return s
    line='import {storeGateV1} from "%s";\n'%rel(p)
    last=None
    for m in re.finditer(r"^import[^\n]*\n",s,flags=re.M): last=m
    return s[:last.end()]+line+s[last.end():]
