import json,os,sys
M={"/Users/ueli/semio-wave-sp/1205/RS48/N3f":"N3g","/Users/ueli/semio-wave-sp/1205/RS48/SA1h":"SA1i","/Users/ueli/semio-wave-sp/1204/LT2/stage":"LT2c","/Users/ueli/semio-wave-sp/1205/RS60/GI1h":"GI1j","/Users/ueli/semio-wave-sp/1205/RS60/TY2f":"TY2g","/Users/ueli/semio-wave-sp/1203/N7b/stage":"N7f","/Users/ueli/semio-wave-sp/1203/A1R/stage":"A1Re","/Users/ueli/semio-wave-sp/1203/TY1/final":"TY1g"}
for s,n in M.items():
    p=s+"/stage.json";d=json.load(open(p));d["id"]=n;assert len(d["title"])<=200
    t=p+".rs69tmp";open(t,"w",encoding="utf8").write(json.dumps(d,indent=1,ensure_ascii=False)+"\n");os.replace(t,p);print(n,"ok")
