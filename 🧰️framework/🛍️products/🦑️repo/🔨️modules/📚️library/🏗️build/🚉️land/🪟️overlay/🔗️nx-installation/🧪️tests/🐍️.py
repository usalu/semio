import json,os,sys

fixture=json.load(open(sys.argv[1]))
base=sys.argv[2]
tooling=os.path.realpath(os.path.join(base,fixture["installation"],fixture["entry"]))
local=os.path.realpath(os.path.join(base,"lane",".nx","installation",fixture["entry"]))
print(json.dumps({"resolved":local,"tooling":tooling,"same":local==tooling}))
