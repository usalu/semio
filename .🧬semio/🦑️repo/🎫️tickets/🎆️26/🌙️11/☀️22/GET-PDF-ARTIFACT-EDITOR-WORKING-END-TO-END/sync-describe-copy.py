import os,shutil,sys
"""🔁️ Copies the live files listed by list-live-vs-copy.py into the captured source copy, with fresh timestamps so Cargo rebuilds them."""
live="/Users/ueli/Documents/semio"
copy,listing=sys.argv[1],sys.argv[2]
section,done,failed=None,0,[]
for line in open(listing):
    if not line.startswith("   "):
        section=line.split()[0];continue
    relative=line[3:].rstrip("\n")
    if section=="deleted" or relative.startswith((".🧬semio/",".claude/",".cache")):continue
    source,target=os.path.join(live,relative),os.path.join(copy,relative)
    if not os.path.isfile(source) or os.path.islink(source):continue
    try:
        os.makedirs(os.path.dirname(target),exist_ok=True)
        if os.path.exists(target):os.chmod(target,os.stat(target).st_mode|0o200)
        shutil.copyfile(source,target);done+=1
    except OSError as error:failed.append(f"{relative}: {error}")
print("copied",done,"failed",len(failed))
for entry in failed:print("  ",entry)
