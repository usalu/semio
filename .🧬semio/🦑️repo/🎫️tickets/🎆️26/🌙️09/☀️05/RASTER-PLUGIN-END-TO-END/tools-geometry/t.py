import re,sys
s=open(sys.argv[1],encoding='utf-8',errors='replace').read()
def block(name):
    i=s.find("---- "+name+" stdout ----")
    if i<0: return None
    j=s.find("\n---- ",i+10); k=s.find("\nfailures:\n",i+10)
    j=min(x for x in (j,k,len(s)) if x>i)
    return s[i:j]
for n in sys.argv[2:]:
    b=block(n)
    if b is None: print("NOBLOCK",n); continue
    print("=====",n,len(b))
    a=b.find(" left: "); c=b.find("\n right: ")
    if a>0 and c>0:
        x=b[a+7:c].strip(); y=b[c+9:].strip().split('\n')[0]
        print(b[:a][:600])
        i=0
        while i<min(len(x),len(y)) and x[i]==y[i]: i+=1
        print('diff@',i,len(x),len(y)); print(' L',x[max(0,i-200):i+300]); print(' R',y[max(0,i-200):i+300])
    else: print(b[:1500])
