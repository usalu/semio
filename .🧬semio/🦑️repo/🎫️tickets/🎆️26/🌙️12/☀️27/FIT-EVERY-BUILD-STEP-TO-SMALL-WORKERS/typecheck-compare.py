import re,sys
def rows(f):
    s=set()
    for l in open(f,encoding="utf8"):
        m=re.match(r'^(.+?)\((\d+),(\d+)\): error (TS\d+)',l)
        if m: s.add((m[1].split("/repo/")[-1].split("st-agent-0930a1/")[-1].split("warm-0/")[-1],int(m[2]),int(m[3]),m[4]))
    return s
a,b=rows(sys.argv[1]),rows(sys.argv[2])
print(len(a),len(b),"common",len(a&b))
for n,d in(("only "+sys.argv[1],a-b),("only "+sys.argv[2],b-a)):
    print(n); [print("  ",x[0][-110:],*x[1:]) for x in sorted(d)]
