import re
def load(f):
    out={}; cur=out
    for line in open(f.name if hasattr(f,'name') else f,encoding='utf-8'):
        s=line.strip()
        if not s or s.startswith('#'): continue
        m=re.match(r'^\[\[([^\]]+)\]\]$',s)
        if m: cur={}; out.setdefault(m[1],[]).append(cur); continue
        m=re.match(r'^\[([^\]]+)\]$',s)
        if m:
            cur=out
            for p in m[1].split('.'): cur=cur.setdefault(p,{})
            continue
        m=re.match(r'^([\w\-.]+)\s*=\s*(.*)$',s)
        if not m: continue
        k,v=m[1],m[2]
        if v.startswith('{'): v={a:(b if b else c=='true') for a,b,c in re.findall(r'([\w\-]+)\s*=\s*(?:"([^"]*)"|(true|false))',v)}
        elif v.startswith('"'): v=v[1:v.index('"',1)]
        if k.endswith('.workspace'): cur.setdefault(k[:-10],{})['workspace']=True
        else: cur[k]=v
    return out
