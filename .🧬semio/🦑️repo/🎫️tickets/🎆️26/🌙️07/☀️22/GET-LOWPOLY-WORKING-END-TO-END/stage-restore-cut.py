"""♻️ Restores the script and style files of the page stage ~/.lp/stage to the sealed cut ~/.l/3f08/c/e1e3a83f005a: replaces differing files and removes files the cut does not hold. Usage: stage-restore-cut.py [dry]"""
import os, shutil, sys
CUT="/Users/ueli/.l/3f08/c/e1e3a83f005a"; ST="/Users/ueli/.lp/stage"
EXT=(".ts",".tsx",".css",".mjs",".cjs",".js",".svg",".md")
dry=len(sys.argv)>1
changed=extra=0
for top in ("✏️s","🧰️framework","🌎️hub"):
    for base,names,files in os.walk(os.path.join(ST,top)):
        names[:]=[n for n in names if n not in("node_modules","target",".cache")]
        for f in files:
            if not f.endswith(EXT): continue
            p=os.path.join(base,f); c=os.path.join(CUT,os.path.relpath(p,ST))
            if not os.path.isfile(c):
                extra+=1; print("extra",os.path.relpath(p,ST)) if dry else os.remove(p); continue
            a,b=os.stat(p),os.stat(c)
            if a.st_size!=b.st_size or open(p,"rb").read()!=open(c,"rb").read():
                changed+=1; 
                if dry: print("diff",os.path.relpath(p,ST))
                else:
                    t=p+".part"; shutil.copyfile(c,t); os.utime(t,(b.st_mtime,b.st_mtime)); os.replace(t,p)
print("differing",changed,"extra",extra)
