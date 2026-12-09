import sys,re,os,hashlib,json
# usage: resolve.py <prefix> split  -> writes <prefix>.resolved with all conflicts kept
#        resolve.py <prefix> pick 1=s,2=t,3=st,4=ts,5=b   (only listed; others stay marked)
#        resolve.py <prefix> install   (requires no markers in .resolved)
pre,mode=sys.argv[1:3]
if mode=="pick":
    src=pre+".resolved" if os.path.exists(pre+".resolved") else pre+".conflict"
    t=open(src,encoding="utf8",newline="").read()
    pick=dict(x.split("=") for x in sys.argv[3].split(","))
    n=[0]
    def f(m):
        n[0]+=1;k=str(n[0]);g=m.groupdict()
        if k not in pick:return m.group(0)
        c=pick[k];out=""
        for ch in c:out+={"s":g["s"],"t":g["t"],"b":g["b"]}[ch]
        return out
    t=re.sub(r"<<<<<<< stage\n(?P<s>.*?)\|\|\|\|\|\|\| base\n(?P<b>.*?)=======\n(?P<t>.*?)>>>>>>> tip\n",f,t,flags=re.S)
    open(pre+".resolved","w",encoding="utf8",newline="").write(t);print("remaining markers:",t.count("<<<<<<< stage"))
elif mode=="install":
    t=open(pre+".resolved","rb").read()
    assert b"<<<<<<< stage" not in t,"markers remain"
    S,p=open(pre+".path",encoding="utf8").read().split("\n")[:2]
    tip=open(pre+".tip","rb").read();h=hashlib.sha256(tip).hexdigest()
    os.makedirs(S+"/base",exist_ok=True);open(S+"/base/"+h,"wb").write(tip);open(S+"/tree/"+p,"wb").write(t)
    d=json.load(open(S+"/stage.json"));d["bases"][p]=h;json.dump(d,open(S+"/stage.json.tmp","w"),ensure_ascii=False,indent=1);os.replace(S+"/stage.json.tmp",S+"/stage.json");print("installed",p[-50:])
