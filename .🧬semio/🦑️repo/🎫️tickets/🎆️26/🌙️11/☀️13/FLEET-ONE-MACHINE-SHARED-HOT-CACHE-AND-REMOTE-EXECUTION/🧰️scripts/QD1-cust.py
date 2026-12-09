import re,sys
def run(pre,fns):
    t=open(pre+".conflict",encoding="utf8",newline="").read();n=[0]
    def f(m):
        n[0]+=1;S,B,T=m.group("s"),m.group("b"),m.group("t");return fns[n[0]-1](S,B,T)
    t=re.sub(r"<<<<<<< stage\n(?P<s>.*?)\|\|\|\|\|\|\| base\n(?P<b>.*?)=======\n(?P<t>.*?)>>>>>>> tip\n",f,t,flags=re.S)
    assert n[0]==len(fns),(n,len(fns))
    open(pre+".resolved","w",encoding="utf8",newline="").write(t)
def sub(x,a,b):
    assert x.count(a)==1,a;return x.replace(a,b)
