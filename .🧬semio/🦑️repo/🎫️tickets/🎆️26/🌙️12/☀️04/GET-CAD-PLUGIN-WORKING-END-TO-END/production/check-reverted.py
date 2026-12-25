"""🛟️ Names files that a sync has set back: the last freeze held a version other than HEAD, and the live tree is HEAD again or lost most of the added lines. Usage: check-reverted.py <frozen root> [folder…]"""
import os,subprocess,sys
frozen=sys.argv[1]; roots=sys.argv[2:] or ["✏️s/🔌️plugins/📐️cad","🌎️hub/🧩️compositions/📐️cad","🧰️framework/🔨️modules","🧰️framework/🛍️products/💻️os/🔨️modules"]
head={}
for line in subprocess.run(["git","ls-tree","-r","-z","HEAD","--",*roots],capture_output=True).stdout.split(b"\0"):
    if line: meta,path=line.split(b"\t",1); head[path.decode()]=meta.split()[2].decode()
checked=found=0
for root in roots:
    for folder,dirs,files in os.walk(root):
        dirs[:]=[d for d in dirs if d not in("node_modules","target","dist") and "generated" not in d]
        for name in files:
            path=os.path.join(folder,name)
            if not name.endswith((".rs",".ts",".tsx",".json",".toml",".py")) or not os.path.isfile(os.path.join(frozen,path)): continue
            live,old=open(path,"rb").read(),open(os.path.join(frozen,path),"rb").read()
            checked+=1
            if live==old or path not in head: continue
            base=subprocess.run(["git","cat-file","blob",head[path]],capture_output=True).stdout
            if old==base: continue
            added=set(old.splitlines())-set(base.splitlines()); kept=len(added&set(live.splitlines()))
            if live==base or (len(added)>5 and kept<len(added)*0.5): found+=1; print("REVERTED?",path[-150:],f"{kept}/{len(added)} added lines kept")
print(checked,"files compared,",found,"suspicious")
sys.exit(1 if found else 0)
