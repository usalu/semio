import json,os,sys
spec=json.load(sys.stdin)
MIB=1048576
INITIAL=67108864
def plan(c):
    size=c["filesystemBytes"]; initial=min(size,INITIAL)
    seed_target=os.path.join(c["staging"],"seed.dmg") if c["asif"] else c["image"]
    steps=[["/usr/bin/hdiutil",["create","-size",str(initial//MIB)+"m","-format","UDRW","-nospotlight","-fs","Case-sensitive APFS","-volname","semio","-srcfolder",c["seed"],seed_target]]]
    if c["asif"]:
        steps.append(["/usr/sbin/diskutil",["image","create","from","--format","ASIF",seed_target,c["image"]]])
        if initial!=size: steps.append(["/usr/sbin/diskutil",["image","resize","--size",str(size//MIB)+"m",c["image"]]])
    elif initial!=size: steps.append(["/usr/bin/hdiutil",["resize","-size",str(size//MIB)+"m",c["image"]]])
    return steps
print(json.dumps({"plans":[plan(c) for c in spec["cases"]],"platforms":[bool(p["platform"]=="darwin" and p["darwinMajor"] is not None and p["darwinMajor"]>=25) for p in spec["platforms"]]}))
