import os,sys,hashlib,pathlib,json,re

"""🟰️ Reads only: whether the linked and the pointer-named generation of each scope hold the same files, byte for byte; a link target is read with the generation names replaced."""
root=pathlib.Path(__file__).resolve().parents[9]
store=root/".cache/b/d/m/j"
names=sorted(os.listdir(store))
full={n[:8]:n for n in names}
def tree(prefix):
    base=store/full[prefix];rows={}
    for directory,folders,files in os.walk(base):
        for name in folders+files:
            path=os.path.join(directory,name);rel=path[len(str(base))+1:]
            if os.path.islink(path):
                target=os.readlink(path)
                for n in names:target=target.replace(n,"<generation>")
                rows[rel]="-> "+target
            elif os.path.isfile(path):
                with open(path,"rb") as handle:rows[rel]=hashlib.sha256(handle.read()).hexdigest()
            else:rows[rel]="folder"
    return rows
for scope,(linked,pointer) in {"mit-bestand":("07c216e0","82ef46a3"),"hub":("a86a75cb","ec0f0054"),"teaching":("7af75b28","1b92c742"),"semio-tech":("9b2b8984","f8eaebda")}.items():
    a,b=tree(linked),tree(pointer)
    only_linked=sorted(a.keys()-b.keys());only_pointer=sorted(b.keys()-a.keys());differ=sorted(k for k in a.keys()&b.keys() if a[k]!=b[k])
    print(f"{scope}: {linked} {len(a)} entries, {pointer} {len(b)}; only linked {len(only_linked)} {only_linked[:5]}; only pointer {len(only_pointer)} {only_pointer[:5]}; differ {len(differ)} {differ[:6]}",flush=True)
