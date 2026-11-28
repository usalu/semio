"""H163: copies the staged files of a stage unrewritten into raw/ with an index, for a worker-side static scan. usage: make-raw.py <stage-dir>"""
import os,sys,json,shutil
tree=os.path.join(sys.argv[1].rstrip("/"),"tree");out=os.path.join(os.path.dirname(os.path.abspath(__file__)),"raw")
shutil.rmtree(out,ignore_errors=True);os.makedirs(out);index={}
for d,_,fs in os.walk(tree):
    for f in fs:
        if f.endswith((".ts",".mjs")):
            r=os.path.relpath(os.path.join(d,f),tree);n="r%d.txt"%len(index);shutil.copy(os.path.join(d,f),os.path.join(out,n));index[r]=n
json.dump(index,open(os.path.join(out,"index.json"),"w"),ensure_ascii=False)
