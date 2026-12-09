"""Builds an overlay of the workspace in which `🏗️build` is a private copy (so scratch edits can be loaded and measured without touching the shared tree); every other entry is a symlink to the real tree. Usage: make-overlay.py <overlay-directory> [<scratch-land-directory>]; files of the land directory (mirrored paths relative to the workspace) are copied over the private copy."""
import os,shutil,sys
REAL="/Users/ueli/Documents/semio"
PATH=["🧰️framework","🛍️products","🦑️repo","🔨️modules","📚️library","🏗️build"]
overlay=sys.argv[1]
if os.path.exists(overlay): shutil.rmtree(overlay)
os.makedirs(overlay)
here_real,here_over=REAL,overlay
for depth,part in enumerate(PATH):
    for entry in os.listdir(here_real):
        if entry==part: continue
        os.symlink(os.path.join(here_real,entry),os.path.join(here_over,entry))
    here_real=os.path.join(here_real,part);here_over=os.path.join(here_over,part)
    if depth<len(PATH)-1: os.makedirs(here_over)
shutil.copytree(here_real,here_over,symlinks=True)
if len(sys.argv)>2:
    land=sys.argv[2]
    for root,_,files in os.walk(land):
        for name in files:
            source=os.path.join(root,name);rel=os.path.relpath(source,land)
            target=os.path.join(overlay,rel);os.makedirs(os.path.dirname(target),exist_ok=True);shutil.copyfile(source,target)
print("overlay ready:",overlay)
