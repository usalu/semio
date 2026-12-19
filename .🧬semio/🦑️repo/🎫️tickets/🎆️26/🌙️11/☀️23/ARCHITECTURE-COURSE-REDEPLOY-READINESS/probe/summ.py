import re,sys
t=open(sys.argv[1]).read()
parts=re.split(r"\n\s+(\d+)\) \[",t)
for i in range(1,len(parts),2):
    n=parts[i]; body=parts[i+1]
    head=body.split("\n")[0][:110]
    err=re.search(r"\n\s+((?:Timeout)?Error:[^\n]*)",body)
    loc=re.findall(r"\n\s+(> \d+ \|[^\n]*)",body)
    wait=re.search(r"\n\s+(- waiting for[^\n]*)",body)
    print(n,head.split("tests/")[-1][:70],"|",(err.group(1) if err else "")[:140])
    if wait: print("    ",wait.group(1)[:170])
    if loc: print("    ",loc[0][:170])
