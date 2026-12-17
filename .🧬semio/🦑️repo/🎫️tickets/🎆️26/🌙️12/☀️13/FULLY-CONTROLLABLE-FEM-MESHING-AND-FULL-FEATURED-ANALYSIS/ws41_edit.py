import sys
def load(p):
    raw=open(p,encoding='utf-8',newline='').read()
    crlf=raw.count('\r\n')>raw.count('\n')/2
    return raw.replace('\r\n','\n'),crlf
def save(p,s,crlf):
    open(p,'w',encoding='utf-8',newline='').write(s.replace('\n','\r\n') if crlf else s)
def sub(p,pairs):
    s,crlf=load(p)
    for a,b in pairs:
        assert s.count(a)==1,(p,a[:80],s.count(a))
        s=s.replace(a,b)
    save(p,s,crlf)
