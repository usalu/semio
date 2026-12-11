import sys,struct
f=open(sys.argv[1],'rb');d=f.read(8);
def leb():
    r=0;s=0
    while True:
        b=f.read(1)[0];r|=(b&127)<<s;s+=7
        if b<128:return r
import os
n=os.path.getsize(sys.argv[1])
while f.tell()<n:
    id=f.read(1)[0];sz=leb();st=f.tell()
    name=''
    if id==0:
        l=leb();name=f.read(l).decode()
    print(id,name,sz)
    f.seek(st+sz)
