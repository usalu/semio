import os,sys,shutil
stage,out=sys.argv[1:];L="/Users/ueli/Documents/semio/";T=stage+"/tree/"
shutil.rmtree(out,ignore_errors=True);os.makedirs(out)
def fill(rel):
    a,b,o=L+rel,T+rel,os.path.join(out,rel)
    os.makedirs(o,exist_ok=True)
    mine=set(os.listdir(b)) if os.path.isdir(b) else set()
    for n in mine|set(os.listdir(a) if os.path.isdir(a) else []):
        r=os.path.join(rel,n)
        if n in mine and os.path.isdir(T+r): fill(r)
        elif n in mine: shutil.copy(T+r,out+"/"+r)
        elif os.path.isfile(L+r) and any(os.path.isfile(T+os.path.join(rel,m)) for m in mine): shutil.copy(L+r,out+"/"+r)
        else: os.symlink(L+r,out+"/"+r)
fill("")
