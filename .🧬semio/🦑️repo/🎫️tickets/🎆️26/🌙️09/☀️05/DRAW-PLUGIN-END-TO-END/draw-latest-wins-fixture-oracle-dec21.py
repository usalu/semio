import json,sys,glob
f=glob.glob(sys.argv[1])[0]
d=json.load(open(f))
a,b=d["prePublication"],d["afterOriginalRetry"]
assert a["pendingOwned"] and not a["mountedOwned"] and a["refused"]
assert b["pendingOwned"]!=b["mountedOwned"] and b["mountedOwned"]
print("ok")
