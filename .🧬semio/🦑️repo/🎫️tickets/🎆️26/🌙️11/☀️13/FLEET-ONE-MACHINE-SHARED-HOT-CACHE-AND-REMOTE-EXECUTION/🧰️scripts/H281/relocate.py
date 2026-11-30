"""H281: copies a proof module to another proof folder, rewriting its relative imports so they still reach the same targets. usage: relocate.py <source-file> <destination-file>"""
import os,re,sys
src,dst=map(os.path.abspath,sys.argv[1:3])
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
def sub(m):
    target=os.path.normpath(os.path.join(os.path.dirname(src),m.group(2)))
    r=os.path.relpath(target,os.path.dirname(dst));return m.group(1)+(r if r.startswith(".") else "./"+r)+m.group(3)
text=open(src,encoding="utf8").read()
os.makedirs(os.path.dirname(dst),exist_ok=True)
open(dst,"w",encoding="utf8").write(spec.sub(sub,text))
