#!/usr/bin/env python3
"""🗑️ deletions-waiting.py, from the checkout root, reading only: every file the hub's register holds as living and that is not on live, so its deletion waits. Writes deletions-waiting-on-the-hub-2027-01-01.tsv anew (the saved register is up to some minutes old)."""
import array,os,struct,time
T=os.path.dirname(os.path.abspath(__file__));f=".cache/f/state.ckp"
if not os.path.exists(f):f+=".prev"
M=os.path.getmtime(f);B=open(f,"rb").read();assert B[:8]==b"SEMIOSNP";D=[];i=96
while B[i:i+1].isalpha():D.append((B[i:i+24].split(b"\0")[0].decode(),struct.unpack("<Q",B[i+24:i+32])[0]));i+=32
O={};at=i
for n,l in D:O[n]=(at,l);at+=l
assert at==len(B),"the layout is another one"
c=lambda n:B[O[n][0]:O[n][0]+O[n][1]]
S=array.array("d",c("book.starts"));L=array.array("H",c("book.lengths"));P=c("book.pages");F=c("files.flags");miss=[]
for i in range(min(len(S),len(F))):
    if F[i]&1 and F[i]>>1&3==1:
        a=int(S[i]);k=P[a:a+L[i]]
        if k.startswith((b".git/",b".cache/")):continue
        k=k.decode()
        if not os.path.lexists(k):miss.append(k)
known={l.rstrip("\n").split("\t")[-1] for l in open(T+"/gone-on-live-but-alive-in-the-journals-2027-01-01.tsv",encoding="utf8")}
open(T+"/deletions-waiting-on-the-hub-2027-01-01.tsv","w",encoding="utf8").write("in the list of 615\tpath\n"+"".join(f"{'yes' if p in known else 'NO'}\t{p}\n" for p in sorted(miss)))
print(len(miss),"wait; register of",time.strftime("%T",time.localtime(M)))
