import json,re,sys
for l in open(sys.argv[1]):
    r=json.loads(l); f=r["file"].replace("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/","")
    print("##",f[-70:],r.get("kind"),r.get("status"),r.get("pass"),r.get("fail"),r.get("reason"),r.get("detail"))
    if len(sys.argv)>2:
        for m in list(re.finditer(r"(?m)^(error: .*|\(fail\) .*|.*Error:.*)$",r.get("tail","")))[:int(sys.argv[2])]: print("  ",m.group(0)[:300])
