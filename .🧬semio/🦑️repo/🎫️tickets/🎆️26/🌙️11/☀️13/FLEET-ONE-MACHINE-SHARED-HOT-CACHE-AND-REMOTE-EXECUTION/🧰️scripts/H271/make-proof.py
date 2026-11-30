"""H271: copies the staged owner-records member into <out>/m (short paths) and points its imports of live siblings at the live files. usage (cwd = checkout): make-proof.py <stage-dir> <out-dir>; prints the test file."""
import os,shutil,sys
ROOT=os.getcwd();stage,out=sys.argv[1],os.path.abspath(sys.argv[2])
GEN="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations"
src=os.path.join(stage,"tree",GEN,"🧾️owner-records");dest=os.path.join(out,"m")
shutil.rmtree(out,ignore_errors=True);shutil.copytree(src,dest)
live=os.path.join(ROOT,GEN)
def rel(frm):return os.path.relpath(live,frm)
for dp,_,fs in os.walk(dest):
    for f in fs:
        if not f.endswith((".mjs",".ts")):continue
        p=os.path.join(dp,f);text=open(p,encoding="utf8").read()
        if f.endswith(".mjs"):text=text.replace('"../🧮️','"'+rel(dp)+'/🧮️').replace('"../🧩️','"'+rel(dp)+'/🧩️')
        else:text=text.replace('"../../🧩️','"'+rel(dp)+'/🧩️')
        open(p,"w",encoding="utf8").write(text)
print(os.path.relpath(os.path.join(dest,"🧪️tests","🟦️.ts"),ROOT))
