import json,sys

def host_floor(m,total):
    return min(m["hostFreeFloorBytes"],max(m["alignBytes"],(total*m["hostFreeFloorPercent"]//100//m["alignBytes"])*m["alignBytes"]))

def role_of(v,role):
    sz=v["sizing"];roles={x["id"]:x for x in sz["roles"]};return roles.get(role,roles[sz["defaultRole"]])

def reserve(v,role,total):
    sz=v["sizing"];r=role_of(v,role)
    return min(total//2,max(total*r["reservePercent"]//100,min(r["reserveFloorBytes"],total*sz["reserveFloorMaxPercent"]//100),host_floor(v["machine"],total)))

def partition(v,row):
    inner=reserve(v,row["role"],row["volume"]["total"]);outer=reserve(v,row["role"],row["host"]["total"])
    used=row["volume"]["total"]-row["volume"]["free"];slack=max(0,row.get("image",{}).get("allocated",0)-used)
    return [row["volume"]["total"],min(row["volume"]["free"],slack+max(0,row["host"]["free"]-outer)+inner),inner]

def cap(v,row):
    sz=v["sizing"];r=role_of(v,row["role"]);m=v["machine"];step=m["alignBytes"]
    total=row["volume"]["total"];host_total=row["host"]["total"];free=partition(v,row)[1];store=row["store"]
    reserve_bytes=partition(v,row)[2]
    derivable=total>=(v["budget"]["largestNeedBytes"]*v["factor"]+v["budget"]["largestNeedBytes"])*v["budget"]["minimumTotalFactor"]
    watermark=v["budget"]["largestNeedBytes"]*v["factor"] if derivable else -(-total*(100-v["highUsedPercent"])//100)
    headroom=max(host_floor(m,total),watermark)
    floor=sz["transientBytes"]+r["releases"]*sz["releaseBytes"]+(sz["serverBytes"] if r["server"] else 0)
    room=store+max(0,free-headroom);claim=room*r["freePercent"]//100
    wanted=max(total*r["sharePercent"]//100,floor,claim)
    w=max(v["minimumCapBytes"],min(wanted,room))
    host_cap=max(step,(host_total*m["hostSharePercent"]//100//step)*step)
    proportional=min(v["capBytes"],host_cap,max(v["minimumCapBytes"],(w//step)*step))
    return min(proportional,max(v["minimumCapBytes"],((store+free-reserve_bytes-total*v["sizing"]["growthMarginPercent"]//100)//step)*step))

v=json.load(sys.stdin)
print(json.dumps({"rows":[partition(v,row) for row in v["rows"]],"caps":[cap(v,row) for row in v["capRows"]]}))
