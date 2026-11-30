import os,shutil,sys
root,proof,stage=os.path.abspath("."),sys.argv[1],sys.argv[2]
leaf="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity".split("/")
shutil.rmtree(proof,ignore_errors=True)
def build(src,dst,rest):
    os.makedirs(dst)
    for name in os.listdir(src):
        if rest and name==rest[0]:
            if len(rest)==1:shutil.copytree(src+"/"+name,dst+"/"+name,symlinks=True)
            else:build(src+"/"+name,dst+"/"+name,rest[1:])
        else:os.symlink(src+"/"+name,dst+"/"+name)
build(root,proof,leaf)
base=stage+"/tree"
for d,_,files in os.walk(base):
    for f in files:
        rel=os.path.relpath(d+"/"+f,base);t=proof+"/"+rel
        if not rel.startswith(leaf[0]+"/"):continue
        os.makedirs(os.path.dirname(t),exist_ok=True)
        if os.path.islink(t):os.remove(t)
        shutil.copy(d+"/"+f,t)
print("overlay",proof)
