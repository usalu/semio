import json,sys
def total(pools,key):return sum(p.get(key,0) for p in pools)
def half_up(value):
    import math
    return math.floor(value+0.5)
req=json.load(sys.stdin);out=[]
for case in req["cases"]:
    pools=case["pools"];worked=total(pools,"workedMilliseconds");cpu=case["cpuMilliseconds"]
    out.append({"projects":case["projects"],"pools":len(pools),"jobs":total(pools,"jobs"),"workedMilliseconds":half_up(worked),"cpuMilliseconds":half_up(cpu),"cpuShare":None if worked<=0 else half_up(1000*cpu/worked)/1000,"queuedMilliseconds":half_up(total(pools,"queuedMilliseconds")),"bootMilliseconds":half_up(total(pools,"bootMilliseconds")),"restarts":total(pools,"restarts"),"lost":total(pools,"lost"),"recycled":total(pools,"recycled")})
print(json.dumps(out,sort_keys=True))
