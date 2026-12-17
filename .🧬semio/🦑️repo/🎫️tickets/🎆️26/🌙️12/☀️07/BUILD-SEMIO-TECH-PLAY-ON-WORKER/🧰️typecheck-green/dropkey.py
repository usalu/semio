import re,sys
def drop(text,keys):
    lines=text.split("\n");out=[];i=0
    pat=re.compile(r'^(\s*)"(%s)"\s*(:|,|$)'%"|".join(map(re.escape,keys)))
    while i<len(lines):
        m=pat.match(lines[i])
        if not m: out.append(lines[i]);i+=1;continue
        depth=0;j=i
        while True:
            s=re.sub(r'"(?:[^"\\]|\\.)*"','""',lines[j]);depth+=s.count("{")+s.count("[")-s.count("}")-s.count("]")
            if depth<=0:break
            j+=1
        last=not lines[j].rstrip().endswith(",")
        if last:
            k=len(out)-1
            while k>=0 and not out[k].strip():k-=1
            if k>=0 and out[k].rstrip().endswith(","):out[k]=out[k].rstrip()[:-1]
        i=j+1
    return "\n".join(out)
if __name__=="__main__":
    f=sys.argv[1];keys=sys.argv[2:]
    t=open(f,encoding="utf8").read();n=drop(t,keys)
    open(f,"w",encoding="utf8").write(n)
