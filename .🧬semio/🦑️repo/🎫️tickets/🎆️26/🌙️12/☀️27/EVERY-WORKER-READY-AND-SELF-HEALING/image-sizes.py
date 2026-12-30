"""The disk image files of workers with the size their own disk count gives, and the free space. Usage: image-sizes.py <machine>… Writes image-sizes.md. Reads only (mesh verb status)."""
import os as _o;_o.environ['SEMIO_REPO_SELF_REINSTALL']='off'
import json,os,subprocess,sys,time
R=["# Disk images of the workers, "+time.strftime("%d. %B, %H:%M"),"","From the disk count each machine makes itself (mesh verb `status`). GB = 10^9 bytes.","","| Machine | Free GiB | Count made | Complete | Image | GB |","|---|---|---|---|---|---|"]
for m in sys.argv[1:]:
    j=None
    for _ in range(4):
        try:
            o=subprocess.run(["lockf","-k","/private/tmp/claude-501/s/520699792670/scratchpad/mesh.lock","repo","fleet","mesh","call",m,"status","--json","--language=en"],capture_output=True,timeout=400).stdout.decode(errors="replace");j=json.JSONDecoder().raw_decode(o[o.index('{"ok"'):])[0]["result"];break
        except Exception: time.sleep(5)
    if not j: R.append(f"| {m} | no answer | | | | |");print(m,"no answer",flush=True);continue
    c=(j.get("disk") or {}).get("census") or {};I=[x for x in c.get("images") or [] if x["path"].endswith("/fixed.dmg") or "sparseimage" in x["path"]]
    a=time.strftime("%H:%M",time.localtime(c["updatedMs"]/1000)) if c.get("updatedMs") else "?"
    for x in I or [{"path":"none listed","bytes":0}]: R.append(f"| {m} | {j['diskFreeBytes']/2**30:.1f} | {a} | {'yes' if c.get('complete') else 'no'} | `{x['path'].replace('/Users/ueli/','~/')}` | {x['bytes']/1e9:.2f} |")
    print(m,round(j["diskFreeBytes"]/2**30,1),a,[(x["path"][-34:],round(x["bytes"]/1e9,2)) for x in I],flush=True)
open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"image-sizes.md"),"w",encoding="utf-8").write("\n".join(R)+"\n");print("WRITTEN")
