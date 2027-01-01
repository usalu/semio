import random,sys
random.seed(2)
d=open('rows.bin','rb').read();at=0;rows=[]
while at<len(d):
    pl=int.from_bytes(d[at+2:at+4],'little');sl=int.from_bytes(d[at+4:at+6],'little');cl=d[at+1];a=at+6
    rows.append((d[at],d[a:a+pl],d[a+pl:a+pl+cl],d[a+pl+cl:a+pl+cl+sl]));at=a+pl+cl+sl
n=len(rows);kind=[1]*877481+[2]*113565;kind+=[0]*(n-len(kind));random.shuffle(kind)
real=[r[3] for r in rows if len(r[3])==64]
with open('rows.real','wb') as o:
    for k,(op,p,c,s) in zip(kind,rows):
        s=b'' if k==1 else p[-40:] if k==2 else (s if len(s)==64 else random.choice(real))
        o.write(bytes([k,len(c)])+len(p).to_bytes(2,'little')+len(s).to_bytes(2,'little')+p+c+s)
print('rows',n,'bad stamps',sum(1 for r in rows if not(len(r[2])>=22 and r[2][13:14]==b'-' and r[2][20:21]==b'-')),'mean path',sum(len(r[1]) for r in rows)/n)
