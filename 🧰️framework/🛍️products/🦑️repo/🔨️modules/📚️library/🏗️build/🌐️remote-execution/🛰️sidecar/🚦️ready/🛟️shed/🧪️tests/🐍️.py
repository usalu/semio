import json,sys
schema=json.load(open(sys.argv[1]))
rules=json.load(open(sys.argv[2]))
shed=schema["definitions"]["Shed"]["const"]
def tasks(shedding):
    row={name:True for name in shed["keep"]}
    row.update({name:not shedding for name in shed["shed"]})
    return row
sequence=rules["sequence"]
notices=sum(1 for before,now in zip([False]+sequence,sequence) if before!=now)
print(json.dumps({"tasks":[tasks(value) for value in sequence],"notices":notices,"keep":sorted(shed["keep"]),"shed":sorted(shed["shed"])}))
