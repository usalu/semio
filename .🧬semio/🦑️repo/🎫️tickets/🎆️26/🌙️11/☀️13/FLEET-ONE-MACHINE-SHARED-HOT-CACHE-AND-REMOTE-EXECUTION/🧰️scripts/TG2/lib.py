import os
OUT="/Users/ueli/semio-wave-sp/1205/TG2/tree/"
LAND="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land"
def edit(rel,pairs):
    path=OUT+LAND+"/"+rel
    assert os.path.realpath(path).startswith("/Users/ueli/semio-wave-sp/1205/TG2/tree/")
    text=open(path,encoding="utf8").read()
    for old,new in pairs:
        assert text.count(old)==1,(rel,text.count(old),old[:90])
        text=text.replace(old,new)
    tmp=path+".tmp";open(tmp,"w",encoding="utf8").write(text);os.replace(tmp,path)
