"""⏪️ Finds files rewritten since `sinceEpoch` whose content equals an older replica lost copy (or the git HEAD blob) while a newer lost copy exists: an old machine wrote a past version back. Prints `kind newestLostDir path` rows; `--apply` restores the newest lost copy, backing the disk file up under `backup`."""
import hashlib,os,shutil,subprocess,sys
ROOT="/Users/ueli/Documents/semio/";LOST=ROOT+".cache/f/lost/"
since=float(sys.argv[1]);apply="--apply" in sys.argv;backup=sys.argv[sys.argv.index("--backup")+1] if "--backup" in sys.argv else None
h=lambda b:hashlib.sha256(b).hexdigest()
copies={}
for d in os.listdir(LOST):
    head=d.split("-")[0]
    if not head.isdigit():continue
    for dp,_,fs in os.walk(LOST+d):
        for f in fs:
            p=os.path.join(dp,f);copies.setdefault(os.path.relpath(p,LOST+d),[]).append((int(head),d,p))
for rel,rows in sorted(copies.items()):
    disk=ROOT+rel
    if "🎫️tickets" in rel or not os.path.isfile(disk) or os.path.getmtime(disk)<since:continue
    rows.sort();now=h(open(disk,"rb").read());newest=rows[-1]
    hashes=[h(open(p,"rb").read()) for _,_,p in rows]
    if hashes[-1]==now:continue
    older=now in hashes[:-1]
    if not older:
        r=subprocess.run(["git","-C",ROOT,"show","HEAD:"+rel],capture_output=True)
        older=r.returncode==0 and h(r.stdout)==now
    if not older:continue
    print("revert",newest[1],rel)
    if apply:
        b=os.path.join(backup,rel);os.makedirs(os.path.dirname(b),exist_ok=True);shutil.copy2(disk,b)
        t=disk+".revert-tmp";shutil.copyfile(newest[2],t);os.replace(t,disk)
