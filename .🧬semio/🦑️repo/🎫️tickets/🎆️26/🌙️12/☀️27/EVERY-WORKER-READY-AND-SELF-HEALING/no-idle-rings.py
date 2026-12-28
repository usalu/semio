"""Read-only reader of the workers' replicated metrics rings (layout: the metrics oracle beside the ring schema)."""
import importlib.util,sys
sys.dont_write_bytecode=True
ROOT="/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/🧪️tests/🐍️.py"
spec=importlib.util.spec_from_file_location("metrics_oracle",ROOT);O=importlib.util.module_from_spec(spec);spec.loader.exec_module(O)
S="/Users/Shared/semio-store/v1/origins/"
CACHE={}
def rings(worker):
    if worker not in CACHE:
        found=[]
        for i in range(5):
            try:
                r=O.Ring(S+worker+"/metrics/t%d.ring"%i)
                if r.ok: found.append((r,{m:n for n,m in enumerate(r.ids)}))
            except OSError: pass
        CACHE[worker]=found
    return CACHE[worker]
def at(worker,ms,metric):
    """(mean, last, bucketMs) of the finest tier that holds a sample of the metric in the bucket of ms or one of the two before it."""
    for r,col in rings(worker):
        if metric not in col: continue
        for back in (0,1,2):
            row=r.row_at(int(ms)//r.bucket*r.bucket-back*r.bucket)
            if row and row[col[metric]][0]>0:
                c,_,_,total,last=row[col[metric]];return (total/c,last,r.bucket)
    return None
