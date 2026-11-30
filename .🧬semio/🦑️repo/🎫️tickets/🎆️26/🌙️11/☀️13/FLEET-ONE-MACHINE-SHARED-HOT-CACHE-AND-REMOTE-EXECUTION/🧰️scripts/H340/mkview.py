import os,shutil,sys
"""Builds a view of the live checkout in which the staged files replace their live versions: every folder on the path of a staged file is real, every other entry is a symlink to live and every staged file a copy, and so is every file beside a staged one (a sibling imports its neighbours by relative path), so relative imports resolve exactly as after landing."""
live,stage,view=sys.argv[1:4]
tree=os.path.join(stage,"tree")
def link(src,dst):
    os.symlink(src,dst)
def build(rel):
    src=os.path.join(live,rel) if rel else live
    dst=os.path.join(view,rel) if rel else view
    os.makedirs(dst,exist_ok=True)
    staged={}
    t=os.path.join(tree,rel) if rel else tree
    for name in os.listdir(t):
        staged[name]=os.path.isdir(os.path.join(t,name))
    if os.path.isdir(src):
        for name in os.listdir(src):
            if name in staged:continue
            if rel and os.path.isfile(os.path.join(src,name)):shutil.copy2(os.path.join(src,name),os.path.join(dst,name))
            else:link(os.path.join(src,name),os.path.join(dst,name))
    for name,isdir in staged.items():
        child=os.path.join(rel,name) if rel else name
        if isdir:build(child)
        else:
            d=os.path.join(dst,name)
            if os.path.lexists(d):os.remove(d)
            shutil.copy2(os.path.join(tree,child),d)
build("")
