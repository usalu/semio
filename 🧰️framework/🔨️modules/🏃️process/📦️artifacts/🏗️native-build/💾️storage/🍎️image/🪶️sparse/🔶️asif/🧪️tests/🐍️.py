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
        if initial!=size: steps.append(["/usr/sbin/diskutil",["image","resize","--size",str(size),c["image"]]])
    elif initial!=size: steps.append(["/usr/bin/hdiutil",["resize","-size",str(size//MIB)+"m",c["image"]]])
    return steps
print(json.dumps({"plans":[plan(c) for c in spec["cases"]],"platforms":[bool(p["platform"]=="darwin" and p["darwinMajor"] is not None and p["darwinMajor"]>=25) for p in spec["platforms"]],"blank":[["image","create","blank","--fs","none","--format","ASIF","--size",str(c["filesystemBytes"]),c["image"]] for c in spec["blank"]],"caseProbe":[["image","create","blank","--format","ASIF","--size",str(c["filesystemBytes"]),"--volumeName","semio","-fs","APFSX",c["image"]] for c in spec["blank"]],"deviceCommands":[[["image","attach","--noMount","--plist",c["image"]],["eraseDisk","APFSX",c["name"],"GPT",c["device"]],["detach",c["device"]]] for c in spec["deviceCommands"]]}))
