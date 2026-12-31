"""⚖️ Compares two parallel-stage-test.sh runs by each file's own log: compare-runs.py <list of files> <result folder of the stage> <result folder of live>. New = fails on the stage and not on live."""
import hashlib,os,re,sys
files=[l for l in open(sys.argv[1],encoding="utf-8").read().split("\n") if l]
def read(d,f):
    p=f"{d}/{hashlib.sha1(f.encode()).hexdigest()[:12]}"
    if not os.path.exists(p+".exit"):return None
    t=open(p+".log",encoding="utf-8",errors="replace").read()
    return open(p+".exit").read().strip(),{re.sub(r" \[[\d.]+ms\]$","",l)[7:] for l in t.split("\n") if l.startswith("(fail) ")},re.findall(r"^ *(\d+) pass",t,re.M)
green=old=new=missing=tests=0
for f in files:
    s=read(sys.argv[2],f);l=read(sys.argv[3],f);n=f.split("🏗️build/")[-1]
    if s is None:missing+=1;print("NOT RUN  ",n);continue
    tests+=sum(map(int,s[2]))
    if s[0]=="0":green+=1;continue
    if l is None:new+=1;print("NO LIVE  ",n,sorted(s[1]));continue
    fresh=s[1]-l[1]
    if fresh or l[0]=="0":new+=1;print("NEW      ",n,sorted(fresh))
    else:old+=1;print("old      ",n,len(s[1]),"of",len(l[1]))
print(f"{len(files)} files: green {green}, red on live too {old}, new {new}, not run {missing}; {tests} tests passed")
