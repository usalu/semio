import hashlib,json,sys

print(json.dumps([{"digest":hashlib.sha256(case["second"].encode()).hexdigest(),"inodeKept":case["first"]==case["second"]} for case in json.load(open(sys.argv[1]))["cases"]]))
