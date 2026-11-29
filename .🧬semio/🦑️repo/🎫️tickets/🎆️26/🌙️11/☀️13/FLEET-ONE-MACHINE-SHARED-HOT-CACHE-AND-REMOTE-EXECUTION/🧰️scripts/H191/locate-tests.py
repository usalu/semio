"""H191: where do test sources live? counts the test files (by the import patterns of the policy) that sit outside a `🧪️tests`/`tests` directory. usage: locate-tests.py <out.json>"""
import sys,os,json
import importlib.util,collections
here=os.path.dirname(os.path.abspath(__file__))
spec=importlib.util.spec_from_file_location("gd",here+"/gen-declarations.py");gd=importlib.util.module_from_spec(spec)
saved=sys.argv;sys.argv=["x","/dev/null"];spec.loader.exec_module(gd);sys.argv=saved
outside=collections.Counter();total=0;samples=[]
for p in gd.universe():
    k=gd.classify(p)
    if not k:continue
    total+=1
    parts=p.split("/")[:-1]
    if not any(x in("🧪️tests","tests") for x in parts):
        outside[k[0]]+=1
        if len(samples)<15:samples.append(p)
json.dump({"total":total,"outside":outside,"samples":samples},open(os.environ["OUT"],"w"),ensure_ascii=False,indent=1)
