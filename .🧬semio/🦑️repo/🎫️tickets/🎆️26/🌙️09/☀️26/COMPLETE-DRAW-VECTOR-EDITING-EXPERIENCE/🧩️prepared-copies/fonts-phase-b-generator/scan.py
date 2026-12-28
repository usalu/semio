import os,re,sys,pickle
R="/Users/ueli/Documents/semio/"; D="✏️s/🔌️plugins/🖍️draw"
def mask(s):
    out=list(s); i=0; n=len(s)
    def blank(a,b):
        for k in range(a,b):
            if out[k]!='\n': out[k]=' '
    while i<n:
        if s.startswith('//',i):
            j=s.find('\n',i); j=n if j<0 else j; blank(i,j); i=j
        elif s.startswith('/*',i):
            j=s.find('*/',i)+2; j=n if j<2 else j; blank(i,j); i=j
        elif s[i]=='r' and re.match(r'r#*"',s[i:i+8]) and (i==0 or not (s[i-1].isalnum() or s[i-1]=='_')):
            h=re.match(r'r(#*)"',s[i:i+8]).group(1); j=s.find('"'+h,i+len(h)+2); j=n if j<0 else j+len(h)+1; blank(i+len(h)+2,j-len(h)-1); i=j
        elif s[i]=='"':
            j=i+1
            while j<n and s[j]!='"': j+=2 if s[j]=='\\' else 1
            blank(i+1,j); i=j+1
        elif s[i]=="'":
            m=re.match(r"'(\\.[^']*|[^\\'])'",s[i:i+12])
            if m: blank(i+1,i+m.end()-1); i+=m.end()
            else: i+=1
        else: i+=1
    return "".join(out)
OPEN="([{";CLOSE=")]}"
def close(s,i):
    d=0
    for j in range(i,len(s)):
        if s[j] in OPEN: d+=1
        elif s[j] in CLOSE:
            d-=1
            if d==0: return j
    return len(s)
def arms(s,a,b):
    """arms of the match block s[a]=='{' .. s[b]=='}' as (pattern start, pattern end, body start, body end)"""
    i=a+1; result=[]
    while i<b:
        while i<b and s[i] in " \n\t,": i+=1
        if i>=b: break
        start=i; d=0
        while i<b and not (d==0 and s.startswith('=>',i)):
            if s[i] in OPEN: d+=1
            elif s[i] in CLOSE: d-=1
            i+=1
        if i>=b: break
        pend=i; i+=2
        while i<b and s[i] in " \n\t": i+=1
        body=i
        if s[i]=='{':
            i=close(s,i)+1
            d=0
            while i<b and s[i] not in ',' and not s[i].isspace():
                if s[i] in OPEN: i=close(s,i)
                i+=1
        else:
            while i<b and s[i]!=',':
                if s[i] in OPEN: i=close(s,i)
                i+=1
        result.append((start,pend,body,i))
    return result
def matches(src):
    m=mask(src)
    for k in re.finditer(r"(?<![\w.])match(?![\w!])",m):
        i=k.end(); d=0
        while i<len(m) and not (d==0 and m[i]=='{'):
            if m[i] in "([": i=close(m,i)
            i+=1
        if i>=len(m): continue
        yield ("match",k.start(),i,close(m,i),m)
def over_mutations(src,m,a,b):
    pats=[m[x:y] for x,y,_,_ in arms(m,a,b)]
    direct=[p for p in pats if re.match(r"\s*(?:\(\s*)?&?\s*(?:[\w]+::)*DrawingMutation::",p)]
    return pats,direct
def files(overlay):
    seen=set()
    for root,dirs,fs in os.walk(R+D):
        dirs[:]=[d for d in dirs if d not in("node_modules","target","dist")]
        for f in fs:
            if f.endswith('.rs'): seen.add((root+"/"+f)[len(R):])
    seen|={k for k in overlay if k.startswith(D) and k.endswith('.rs')}
    return sorted(seen)
