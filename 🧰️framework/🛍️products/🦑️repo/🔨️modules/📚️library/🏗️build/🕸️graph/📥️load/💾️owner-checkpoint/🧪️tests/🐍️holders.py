import json,sys
def held(record,alive):
    try:value=json.loads(record)
    except ValueError:return False
    holders=value.get("holders") if isinstance(value,dict) else None
    if not isinstance(holders,list):return False
    for row in holders:
        if not isinstance(row,dict):continue
        pid,start=row.get("pid"),row.get("startMs")
        if isinstance(pid,int) and isinstance(start,int) and not isinstance(pid,bool) and not isinstance(start,bool) and pid>0 and start>0 and pid in alive:return True
    return False
cases=json.load(open(sys.argv[1]))["cases"]
print(json.dumps([held(row["record"],row["alive"]) for row in cases]))
