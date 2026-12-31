"""🧪️ Lays a copy of the Staffage catalog to check assets that are not on live: category and asset folders are real, their files linked to live, and the asked files of the given stages written over them. Reads live, writes only below <target>.
Usage: python3 -I m03-staffage-copy.py <target> <stage name>..."""
import os,shutil,sys
R=os.path.expanduser("~/Documents/semio/");C="🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog";root,stages=sys.argv[1],sys.argv[2:]
os.makedirs(root)
for top in os.scandir(R+C):
    if not top.is_dir() or top.name.startswith(("🎭️","🖨️","🌤️")) or not any(e.is_dir() and os.path.isfile(e.path+"/🔣️.json") for e in os.scandir(top.path)):
        os.symlink(top.path,f"{root}/{top.name}");continue
    for folder,_,files in os.walk(top.path):
        at=f"{root}/{os.path.relpath(folder,R+C)}";os.makedirs(at,exist_ok=True)
        for name in files:os.symlink(f"{folder}/{name}",f"{at}/{name}")
for stage in stages:
    tree=os.path.expanduser(f"~/.local/share/semio/{stage}/tree/{C}")
    for folder,_,files in os.walk(tree):
        at=f"{root}/{os.path.relpath(folder,tree)}";os.makedirs(at,exist_ok=True)
        for name in files:
            if not name.startswith("._"):shutil.copyfile(f"{folder}/{name}",f"{at}/{name}")
