"""⏳️ Independent reading of the lasting hold: each case is a list of looks [time, held]; answers after every look whether the hold lasts and how many minutes it held. Counts single seconds instead of minutes' sums. usage: python3 -I 🐍️.py <schema>, cases on standard input
@see ../🧬️schema/🔣️.json"""
import json,sys
P=json.load(open(sys.argv[1],encoding="utf-8"))["definitions"]["Policy"]["const"]
out=[]
for looks in json.load(sys.stdin):
    held,last,rows=set(),None,[]
    for at,hold in looks:
        if hold and last is not None:held|=set(range(max(last,at-P["maximumGapMilliseconds"])//1000,at//1000))
        last=at;first=(at//60000-P["minutes"]+1)*60;n=sum(s>=first for s in held)
        rows.append([n*10000>=P["minutes"]*60*P["shareBasisPoints"],int(n/60+.5)])
    out.append(rows)
print(json.dumps(out))
