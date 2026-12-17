#!/usr/bin/env python3
"""🔁️ Re-apply local edits that a hand copy replaced: three-way merge of pre-image (local), git index blob (base) and the current file (remote). Clean merges are written, conflicts get a .afr14.merge file with markers next to the target. Usage: LIST.json KEY OUT.json (paths = list under KEY)"""
import json,sys,os,subprocess,tempfile,shutil
WT="/home/deck/semio";T=os.path.dirname(os.path.abspath(__file__));PRE=T+"/🗑️generated/afr14-preimages/"
paths=json.load(open(sys.argv[1]))[sys.argv[2]];out={"merged":[],"conflict":[],"same":[]}
for p in paths:
    fp=os.path.join(WT,p);pre=PRE+p
    if not os.path.exists(pre):continue
    ib=subprocess.run(["git","-C",WT,"ls-files","-s","--",p],capture_output=True).stdout.decode().split()
    if not ib:continue
    with tempfile.TemporaryDirectory() as td:
        open(td+"/b","wb").write(subprocess.run(["git","-C",WT,"cat-file","blob",ib[1]],capture_output=True).stdout)
        shutil.copyfile(pre,td+"/l");shutil.copyfile(fp,td+"/r")
        m=subprocess.run(["git","merge-file","-p",td+"/l",td+"/b",td+"/r"],capture_output=True)
        if open(td+"/l","rb").read()==open(td+"/r","rb").read():out["same"].append(p);continue
        if m.returncode==0:
            open(fp+".afr14.tmp","wb").write(m.stdout);os.replace(fp+".afr14.tmp",fp);out["merged"].append(p)
        else:
            m2=subprocess.run(["git","merge-file","-p","-L","local","-L","base","-L","remote",td+"/l",td+"/b",td+"/r"],capture_output=True)
            open(PRE+p+".conflict","wb").write(m2.stdout);out["conflict"].append(p)
json.dump(out,open(sys.argv[3],"w"),ensure_ascii=False);print({k:len(v) for k,v in out.items()})
