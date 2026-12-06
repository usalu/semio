"""🧪️ WM1: builds a light proof overlay: real directories along the paths of the two touched modules (APFS clones of live, never a hard link), symlinks to live for everything else, then the stage tree copied over. Writes only below the overlay (every destination is checked). usage: mkproof.py <overlay> <stage>"""
import os,shutil,subprocess,sys
LIVE="/Users/ueli/Documents/semio"
overlay,stage=os.path.realpath(sys.argv[1]) if os.path.exists(sys.argv[1]) else os.path.abspath(sys.argv[1]),os.path.abspath(sys.argv[2])
assert overlay.startswith("/Users/ueli/semio-wave-sp/1205/WM1/"),overlay
M="🧰️framework/🛍️products/🦑️repo/🔨️modules/"
targets=[M+"📚️library/🏗️build/🚉️land",M+"🤝️shared-worktree/🔁️replica/🔀️merge"]
if os.path.exists(overlay):shutil.rmtree(overlay)
os.makedirs(overlay)
def safe(path):
    real=os.path.realpath(os.path.dirname(path))
    assert real.startswith(overlay+os.sep) or real==overlay,("outside overlay",path,real)
real_dirs={""}
for t in targets:
    parts=t.split("/")
    for i in range(1,len(parts)):real_dirs.add("/".join(parts[:i]))
for rel in sorted(real_dirs,key=len):
    d=os.path.join(overlay,rel);os.makedirs(d,exist_ok=True)
    for name in os.listdir(os.path.join(LIVE,rel)):
        child=(rel+"/"+name).lstrip("/")
        if child in real_dirs or child in targets or name==".git":continue
        dest=os.path.join(d,name);safe(dest)
        if not os.path.lexists(dest):os.symlink(os.path.join(LIVE,child),dest)
for t in targets:
    safe(os.path.join(overlay,t));subprocess.run(["cp","-cR",os.path.join(LIVE,t),os.path.join(overlay,t)],check=True)
n=0
for r,_,fs in os.walk(os.path.join(stage,"tree")):
    for f in fs:
        src=os.path.join(r,f);rel=os.path.relpath(src,os.path.join(stage,"tree"));dest=os.path.join(overlay,rel)
        os.makedirs(os.path.dirname(dest),exist_ok=True);safe(dest)
        assert not os.path.islink(dest)
        shutil.copyfile(src,dest);n+=1
print("overlay",overlay,"stage files",n)
