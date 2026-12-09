import os,sys
LIB="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/"
SET=os.path.dirname(os.path.abspath(__file__))+"/set/"
def target(rel):
    if rel.startswith("🏗️build/🏛️sealed/"):return SET+"sealed/"+rel[len("🏗️build/🏛️sealed/"):]
    if rel.startswith("🏗️build/"):return SET+"build/"+rel[len("🏗️build/"):]
    return SET+"library/"+rel
def mig(rel,edits,prepend=None,after_first_import=None):
    dst=target(rel)
    src=dst if os.path.exists(dst) else LIB+rel
    s=open(src).read()
    for a,b in edits:
        if a not in s:raise SystemExit("MISSING in "+rel+": "+a[:90])
        s=s.replace(a,b)
    if after_first_import:
        i=s.index("\n",s.index("import"))+1;s=s[:i]+after_first_import+"\n"+s[i:]
    os.makedirs(os.path.dirname(dst),exist_ok=True);open(dst,"w").write(s);print("ok",rel)
