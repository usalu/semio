import json,sys
f=json.load(sys.stdin)
foreign=["lib%03d"%i for i in range(f["foreign"])]
sealedAdmit=sorted(set(f["observed"])|{f["producedOwner"]})
legacy=sorted(set(f["observed"])|{f["producedOwner"]}|set(foreign))
print(json.dumps({"sealed":sealedAdmit,"legacy":legacy,"sealedFiles":f["foreign"]}))
