import sys,re
t=open(sys.argv[1],errors="ignore").read().split("\n")
out=[];i=0
while i<len(t):
    l=t[i]
    if l.startswith("error"):
        msg=l
        loc=""
        for j in range(i+1,min(i+4,len(t))):
            if t[j].strip().startswith("-->"): loc=t[j].strip()[4:]; break
        loc=loc.replace("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/","")
        out.append((loc,msg[:170]))
    i+=1
for loc,msg in out: print(loc[-120:],"|",msg)
