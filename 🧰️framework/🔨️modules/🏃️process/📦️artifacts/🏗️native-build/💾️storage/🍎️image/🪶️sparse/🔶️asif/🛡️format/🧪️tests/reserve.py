import json,sys
rows=json.load(sys.stdin)
print(json.dumps({row["id"]:(row["input"]["peakBirthBytes"]>0 and row["input"]["freeBytes"]>=row["input"]["floorBytes"]+row["input"]["peakBirthBytes"]) for row in rows}))
