"""H179: builds the proof overlay of stage-A (graph laws) inside the ticket folder so idle fleet workers can run its test file.
usage (cwd = checkout): python3 make-proof.py <out-dir-inside-checkout> <stage-dir> [snapshot.json]
The graph-laws folder is mirrored as <out>/g1 (folders kept: the test finds its oracle beside it), relative imports that leave the folder are rewritten to relative paths to the live files, a snapshot (tracked files and git's ignore answer) is copied beside the test and the proof copy reads it. Prints the proof test file."""
import os,re,shutil,sys
ROOT=os.getcwd();out=os.path.abspath(sys.argv[1]);stage=sys.argv[2];snapshot=sys.argv[3] if len(sys.argv)>3 else None
GL="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️preflight/🔁️graph-laws"
src=os.path.join(stage,"tree",GL);shutil.rmtree(out,ignore_errors=True);dest=os.path.join(out,"g1")
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
def rel(final,base):
    r=os.path.relpath(final,base);return r if r.startswith(".") else "./"+r
for dp,_,fs in os.walk(src):
    for f in fs:
        path=os.path.join(dp,f);target=os.path.join(dest,os.path.relpath(path,src));os.makedirs(os.path.dirname(target),exist_ok=True)
        if not f.endswith(".ts"):shutil.copy(path,target);continue
        text=open(path,encoding="utf8").read();origin=os.path.dirname(os.path.join(ROOT,GL,os.path.relpath(path,src)))
        def sub(m):
            spec_=m.group(2)
            if m.group(2).startswith("./") and not m.group(2).startswith("../"):return m.group(0)
            resolved=os.path.normpath(os.path.join(origin,spec_))
            inside=os.path.relpath(resolved,os.path.join(ROOT,GL))
            if not inside.startswith(".."):return m.group(0)
            return m.group(1)+rel(resolved,os.path.dirname(target))+m.group(3)
        text=spec.sub(sub,text)
        if snapshot:text=text.replace("process.env.SEMIO_GRAPH_LAWS_SNAPSHOT",'join(import.meta.dir,"..","snapshot.json")')
        open(target,"w",encoding="utf8").write(text)
if snapshot:shutil.copy(snapshot,os.path.join(dest,"snapshot.json"))
shutil.copy(os.path.join(os.path.dirname(os.path.abspath(__file__)),"real.test.ts"),os.path.join(dest,"real.test.ts")) if snapshot else None
print(os.path.relpath(os.path.join(dest,"🧪️tests","🟦️.ts"),ROOT))
if snapshot:print(os.path.relpath(os.path.join(dest,"real.test.ts"),ROOT))
