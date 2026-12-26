import re,sys,os,subprocess
apply=len(sys.argv)>1
roots=["🧰️framework","✏️s"]
total=0
for root in roots:
    for d,dirs,files in os.walk(root):
        dirs[:]=[x for x in dirs if x not in("node_modules","target",".cache")]
        for f in files:
            if not f.endswith(".rs"): continue
            p=os.path.join(d,f); s=open(p,errors="ignore").read()
            out=[];last=0;n=0
            for m in re.finditer(r'\b(CompositeLayer|RasterStackLayer)\s*\{',s):
                pre=s[max(0,m.start()-12):m.start()]
                if re.search(r'(struct|impl|for)\s+$|->\s*&?$|->\s*(mut )?$|&\x27\w+ $',pre): continue
                i=m.end();depth=1;top=[]
                while depth and i<len(s):
                    c=s[i]
                    if c in "{([": depth+=1
                    elif c in "})]": depth-=1
                    elif depth==1: top.append(c)
                    i+=1
                body=s[m.end():i-1];toptext="".join(top)
                if ".." in toptext or "clipping" in body: print("SKIP",p,s.count("\n",0,m.start())+1,body[:160]); continue
                print("ADD",p,s.count("\n",0,m.start())+1,body[:200].replace("\n"," "))
                out.append(s[last:m.end()]);out.append("clipping:false,");last=m.end();n+=1
            if n and apply:
                out.append(s[last:]);open(p,"w").write("".join(out))
            total+=n
print(total)
