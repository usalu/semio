import re,sys
def split_top(body):
    parts=[];depth=0;cur='';i=0;instr=False
    while i<len(body):
        c=body[i]
        if instr:
            cur+=c
            if c=='\\':cur+=body[i+1];i+=1
            elif c=='"':instr=False
        elif c=='"':instr=True;cur+=c
        elif c in '([{':depth+=1;cur+=c
        elif c in ')]}':depth-=1;cur+=c
        elif c==',' and depth==0:parts.append(cur);cur=''
        else:cur+=c
        i+=1
    if cur.strip():parts.append(cur)
    return parts
def match_brace(s,i):
    depth=0;instr=False;j=i
    while j<len(s):
        c=s[j]
        if instr:
            if c=='\\':j+=1
            elif c=='"':instr=False
        elif c=='"':instr=True
        elif c=='{':depth+=1
        elif c=='}':
            depth-=1
            if depth==0:return j
        j+=1
    return -1
for p in sys.argv[1:]:
    s=open(p).read();out='';pos=0;changed=0
    for m in re.finditer(r'RetainedDiagnosticSpec\s*\{',s):
        if m.start()<pos:continue
        pre=s[max(0,m.start()-12):m.start()]
        if 'struct' in pre:continue
        b=m.end()-1;e=match_brace(s,b)
        body=s[b+1:e];fields={}
        ok=True
        for f in split_top(body):
            f=f.strip()
            if not f:continue
            mm=re.match(r'(?:pub\s+)?(level|code|message)\s*(?::\s*(.*))?$',f,re.S)
            if not mm:ok=False;break
            fields[mm.group(1)]=(mm.group(2) or mm.group(1)).strip()
        if not ok or set(fields)!={'level','code','message'}:print('SKIP',p,body[:80]);continue
        out+=s[pos:m.start()]+'RetainedDiagnosticSpec::fixed(%s,%s,%s)'%(fields['level'],fields['code'],fields['message']);pos=e+1;changed+=1
    out+=s[pos:]
    if changed:open(p,'w').write(out);print('OK',changed,p[-60:])
