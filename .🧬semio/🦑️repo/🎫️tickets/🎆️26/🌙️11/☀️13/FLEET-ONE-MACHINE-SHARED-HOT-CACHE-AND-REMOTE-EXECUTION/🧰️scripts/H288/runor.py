import sys,types,json,runpy,io
sys.modules["tomllib"]=types.ModuleType("tomllib")
orc,fx,cmd,key=sys.argv[1:5]
j=json.load(open(fx,encoding="utf8"))
sys.argv=[orc,cmd];sys.stdin=io.StringIO(json.dumps({"rules":j["rules"],"cases":j[key]}))
out=io.StringIO();so=sys.stdout;sys.stdout=out
runpy.run_path(orc,run_name="__main__")
sys.stdout=so
for c,o in zip(j[key],json.loads(out.getvalue())):print(cmd,c["id"],o)
