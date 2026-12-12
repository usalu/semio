import json,sys
schema=json.load(open(sys.argv[1]))
rules=json.load(open(sys.argv[2]))
shed=schema["definitions"]["Shed"]["const"]
def tasks(shedding,short=False):
    row={name:True for name in shed["keep"]}
    row.update({name:(not shedding) or (short and name in shed["urgent"]) for name in shed["shed"]})
    return row
sequence=rules["sequence"]
notices=sum(1 for before,now in zip([False]+sequence,sequence) if before!=now)
short=rules["short"]
print(json.dumps({"tasks":[tasks(value) for value in sequence],"urgent":shed["urgent"],"shortTasks":[tasks(value,short[i]) for i,value in enumerate(sequence)],"notices":notices,"keep":sorted(shed["keep"]),"shed":sorted(shed["shed"])}))
