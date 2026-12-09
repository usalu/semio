import json,sys
row=json.load(open(sys.argv[1]))
assert row["version"]==1
print(json.dumps({"atMs":row["atMs"],"message":row["message"]}))
