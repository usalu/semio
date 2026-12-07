import sys,os,re
P="std::thread::panicking()"
def split_top(s,sep):
    d=0;i=0;out=[];last=0;instr=False
    while i<len(s):
        c=s[i]
        if instr:
            if c=="\\":i+=1
            elif c=='"':instr=False
        elif c=='"':instr=True
        elif c in "([{":d+=1
        elif c in ")]}":d-=1
        elif d==0 and s.startswith(sep,i):
            out.append(s[last:i]);i+=len(sep);last=i;continue
        i+=1
    out.append(s[last:]);return out
def balanced_end(s,start):
    d=0;i=start;instr=False
    while i<len(s):
        c=s[i]
        if instr:
            if c=="\\":i+=1
            elif c=='"':instr=False
        elif c=='"':instr=True
        elif c in "([{":d+=1
        elif c in ")]}":
            d-=1
            if d==0:return i
        i+=1
    return -1
count=0
for root in sys.argv[1:]:
  for dp,dn,fn in os.walk(root):
    dn[:]=[d for d in dn if d not in("node_modules","target")and "🧪️test" not in d]
    for f in fn:
      if not f.endswith(".rs"):continue
      p=os.path.join(dp,f)
      raw=open(p,encoding="utf8",newline="").read()
      if "panicking()" not in raw:continue
      s=raw;pos=0;changed=False
      while True:
        m=s.find("assert!(",pos)
        if m<0:break
        e=balanced_end(s,m+7)
        if e<0:break
        inner=s[m+8:e]
        args=split_top(inner,",")
        if len(args)>=2 and args[-1].strip().startswith('"') and "," not in "".join(args[1:-1])+"x"[:0] or False:
            pass
        parts=split_top(inner,",")
        cond=parts[0];msg=",".join(parts[1:]).strip()
        ok=len(parts)==2 or (len(parts)>=2 and msg.startswith('"') and msg.endswith('"') and "{" not in msg)
        if ok and P in cond and msg.startswith('"'):
            alts=[a.strip() for a in split_top(cond,"||")]
            if P in alts and len(alts)>=2:
                rest=[a for a in alts if a!=P]
                expr="||".join(rest)
                new="semio_framework_trace::assert_terminal_or_failed("+("("+expr+")" if len(rest)>1 else expr)+","+msg+")"
                s=s[:m]+new+s[e+1:];pos=m+len(new);changed=True;count+=1;print(p.split("🧵️job")[-1][-40:] if "🧵️job" in p else p)
                continue
        pos=m+8
      if changed:open(p,"w",encoding="utf8",newline="").write(s)
print(count)
