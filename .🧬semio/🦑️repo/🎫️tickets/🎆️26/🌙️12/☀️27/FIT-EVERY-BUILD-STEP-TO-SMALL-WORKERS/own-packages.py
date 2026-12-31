#!/usr/bin/env python3
"""📦️ Gives a test copy its own package links: own-packages.py <copy>. In a copy `node_modules` is one link to live's dependencies, and the links below `node_modules/@semio…` lead from there into LIVE's tree, so every import by package name ran live's text. Afterwards `node_modules` is a folder whose entries link to live's as before, and in the own scopes every link that led into live's tree leads to the same path of the copy. The same for every folder of the copy's own whose `node_modules` on live holds own scopes (`🌎️hub`, `✏️s`). Removes only links that lie in the copy; refuses a target outside the copy. usage: own-packages.py <copy> | --test"""
import os,sys,tempfile
SCOPES="@semio"
def swap(link,target):
    if os.path.islink(link):os.unlink(link)
    elif os.path.lexists(link):return False
    os.symlink(target,link);return True
def own(copy,live):
    copy,live=os.path.realpath(copy),os.path.realpath(live)
    if copy==live or live.startswith(copy+os.sep) or not os.path.isdir(copy):raise SystemExit(f"not a copy: {copy}")
    if not os.path.isdir(os.path.join(live,"node_modules")):raise SystemExit("live has no node_modules")
    moved=give(copy,live,"")
    for a,below,_ in os.walk(copy):
        rel=os.path.relpath(a,copy);inner="node_modules" in below and rel!="."
        below[:]=[n for n in below if n not in("node_modules",".cache",".git",".🧬semio") and not os.path.islink(os.path.join(a,n))]
        if inner and any(n.startswith(SCOPES) for n in os.listdir(os.path.join(live,rel,"node_modules")) if os.path.isdir(os.path.join(live,rel,"node_modules"))):moved+=give(copy,live,rel)
    return moved
def give(copy,live,rel):
    """🎁️ One `node_modules` of the copy: a folder with live's entries as links, those of the own scopes into the copy; what live no longer has goes, what is new comes."""
    here=os.path.join(copy,rel,"node_modules");there=os.path.realpath(os.path.join(live,rel,"node_modules"));moved=0
    if os.path.islink(here) or not os.path.lexists(here):
        if os.path.islink(here):os.unlink(here)
        os.mkdir(here)
        for name in os.listdir(there):
            if not name.startswith(SCOPES):os.symlink(os.path.join(there,name),os.path.join(here,name))
    elif rel:
        mine,now=set(os.listdir(here)),set(os.listdir(there))
        for name in now-mine:
            if not name.startswith(SCOPES):os.symlink(os.path.join(there,name),os.path.join(here,name))
        for name in mine-now:
            if os.path.islink(os.path.join(here,name)):os.unlink(os.path.join(here,name))
    for scope in sorted(n for n in os.listdir(there) if n.startswith(SCOPES)):
        folder=os.path.join(here,scope)
        if os.path.islink(folder):os.unlink(folder)
        os.makedirs(folder,exist_ok=True)
        for name in os.listdir(os.path.join(there,scope)):
            target=os.path.realpath(os.path.join(there,scope,name));tree=target.startswith(live+os.sep) and not target.startswith(there+os.sep) and "/node_modules/" not in target[len(live):]
            aim=copy+target[len(live):] if tree else target
            if tree and not os.path.normpath(aim).startswith(copy+os.sep):raise SystemExit(f"target outside the copy: {aim}")
            moved+=bool(swap(os.path.join(folder,name),aim) and tree)
    return moved
def test():
    with tempfile.TemporaryDirectory() as box:
        box=os.path.realpath(box);live,copy,deps=(os.path.join(box,n) for n in("live","copy","deps"))
        for p in(live+"/pkg/a",copy+"/pkg/a",deps+"/node_modules/@semio-tech",deps+"/node_modules/react",deps+"/node_modules/.store/b"):os.makedirs(p)
        for root,text in((live,"live"),(copy,"copy")):open(root+"/pkg/a/index","w").write(text)
        open(deps+"/node_modules/react/index","w").write("react");open(deps+"/node_modules/.store/b/index","w").write("b")
        os.symlink(live+"/pkg/a",deps+"/node_modules/@semio-tech/a");os.symlink("../.store/b",deps+"/node_modules/@semio-tech/b")
        for root in(live,copy):os.symlink(deps+"/node_modules",root+"/node_modules")
        read=lambda p:open(copy+"/node_modules/"+p+"/index").read()
        assert read("@semio-tech/a")=="live";assert own(copy,live)==1;assert(read("@semio-tech/a"),read("@semio-tech/b"),read("react"))==("copy","b","react")
        assert own(copy,live)==1;assert open(live+"/node_modules/@semio-tech/a/index").read()=="live";assert os.path.islink(live+"/node_modules")
        try:own(live,live)
        except SystemExit as refusal:assert "not a copy" in str(refusal)
        else:raise AssertionError("live was accepted as a copy")
        for root in(live,copy):os.makedirs(root+"/hub/src")
        os.makedirs(live+"/hub/node_modules/@semio-tech");os.makedirs(live+"/hub/node_modules/vite");os.symlink(live+"/pkg/a",live+"/hub/node_modules/@semio-tech/a");os.symlink(live+"/hub/node_modules",copy+"/hub/node_modules")
        inner=lambda:open(copy+"/hub/node_modules/@semio-tech/a/index").read();assert inner()=="live";assert own(copy,live)==2 and inner()=="copy" and os.path.isdir(copy+"/hub/node_modules/vite")
        os.makedirs(live+"/hub/node_modules/new");os.rmdir(live+"/hub/node_modules/vite");own(copy,live);assert sorted(os.listdir(copy+"/hub/node_modules"))==["@semio-tech","new"] and os.path.realpath(live+"/hub/node_modules/@semio-tech/a")==live+"/pkg/a"
    print("own-packages: 2 cases, all right")
if __name__=="__main__":
    if sys.argv[1:]==["--test"]:test()
    elif len(sys.argv)==2:print(f"[packages] {own(sys.argv[1],os.path.expanduser('~/Documents/semio'))} package links lead into the copy")
    else:raise SystemExit(__doc__)
