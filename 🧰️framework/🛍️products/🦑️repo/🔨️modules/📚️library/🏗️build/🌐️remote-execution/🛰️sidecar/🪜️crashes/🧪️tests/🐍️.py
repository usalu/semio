import json,sys
v=json.load(open(sys.argv[1],encoding="utf8"));p=v["policy"];out=[]
for run in v["runs"]:
    crashes=0;rows=[]
    for ran in run["ranMilliseconds"]:
        crashes=1 if crashes==0 or ran>=p["stableMilliseconds"] else crashes+1
        rows.append({"crashes":crashes,"wait":p["ladderMilliseconds"][min(crashes,len(p["ladderMilliseconds"]))-1],"loop":crashes>=p["loopMinimum"],"refusal":" ".join(run["refusal"].split())[:p["refusalCharacters"]]})
    out.append(rows)
print(json.dumps(out))
