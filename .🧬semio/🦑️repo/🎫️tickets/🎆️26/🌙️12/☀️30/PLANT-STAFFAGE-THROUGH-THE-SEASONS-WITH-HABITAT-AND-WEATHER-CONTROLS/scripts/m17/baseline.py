"""🪞️ A season file that changes nothing: one tissue over every material, every calendar stage as authored; for looking at the plant as it is."""
import json,sys
S='/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage'
i,out=sys.argv[1],sys.argv[2]
a=json.load(open(f"{S}/🗂️catalog/🌳️vegetation/{i}/🔣️.json"))["asset"]
h=json.load(open(f"{S}/🗂️catalog/🌳️vegetation/{i}/🌱️habitat/🔣️.json"))["habitat"]
t=lambda s:{"en":s,"de":s}
grey={m["id"]:"#808080" for m in a["materials"]}
doc={"$schema":"x","version":"semio.staffage-season/v1","season":{"asset":i,"provenance":{"author":"semio","method":"handcrafted","created":"2026-12-30","notes":t("baseline")},"materials":[],"colours":grey,
"tissues":[{"id":"all","title":t("all"),"materials":[a["materials"][0]["id"]],"pivot":"centre"}],"parts":[],
"stages":[{"stage":h["authored"],"tissues":{"all":{"share":1,"size":1}},"parts":{},"notes":t("authored")}],"weather":{},"swatches":{}}}
json.dump(doc,open(out,"w"),ensure_ascii=False)
