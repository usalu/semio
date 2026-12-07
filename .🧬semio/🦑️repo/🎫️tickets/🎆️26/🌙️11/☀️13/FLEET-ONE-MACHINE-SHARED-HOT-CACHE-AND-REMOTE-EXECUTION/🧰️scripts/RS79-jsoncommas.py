import sys,json,re
f=sys.argv[1];t=open(f,encoding="utf-8",newline="").read().split("\n")
for i in range(len(t)-1):
    if not re.match(r'^\s*".*"\s*,?$',t[i]):continue
    j=i+1
    while j<len(t) and t[j].strip()=="":j+=1
    if j>=len(t):continue
    nxt=t[j].lstrip()
    if nxt.startswith('"') and re.match(r'^\s*".*"\s*,?$',t[j]) and not t[i].rstrip().endswith(","):t[i]=t[i].rstrip()+","
    elif nxt[:1] in "]}" and t[i].rstrip().endswith(","):t[i]=t[i].rstrip()[:-1]
open(f,"w",encoding="utf-8",newline="").write("\n".join(t))
try:json.load(open(f,encoding="utf-8"));print("json ok")
except Exception as e:print("json BAD",e)
