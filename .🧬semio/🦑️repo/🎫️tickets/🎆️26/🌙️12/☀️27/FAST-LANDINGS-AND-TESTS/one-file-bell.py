#!/usr/bin/env python3
"""🔒️ one-file-bell.py <hours> <path> <machine> | test: rings at once when this Mac sends this file, into left-behind-rings.log and by ending: for a text that must not stand on live, such as the root Cargo.lock of g1-m01 that is built on an older one (live-is-whole, 1 January 2027, 14:58). Reads only what is new in that Mac's journals, every 15 seconds. Stops nothing by itself.
@see older-base.py"""
import glob,json,os,sys,time
T=os.path.dirname(os.path.abspath(__file__));KEPT=os.path.expanduser("~/.local/share/semio/fast-landings")
def hit(lines,path):
    for l in lines:
        if path not in l:continue
        try:e=json.loads(l)
        except ValueError:continue
        if e.get("path")==path:return e
    return None
def main(hours,path,mac):
    at={};first=True;end=time.time()+3600*hours
    while time.time()<end:
        for f in glob.glob(f"/Users/Shared/semio-store/v1/origins/{mac}/segments/[0-9]*.jsonl"):
            z=os.path.getsize(f);a=at.get(f,z if first else 0)
            with open(f,"rb") as h:h.seek(a);b=h.read(z-a)
            k=b.rfind(b"\n")+1;at[f]=a+k;e=hit(b[:k].decode("utf8","replace").split("\n"),path)
            if e:
                l=f"{time.strftime('%Y-%m-%d %H:%M:%S')} THE WATCHED FILE HAS COME | {mac} | {path} | {str(e.get('sha256'))[:12]} base {str(e.get('base'))[:12]}";open(KEPT+"/left-behind-rings.log","a",encoding="utf8").write(l+"\n");print(l);return 1
        first=False;time.sleep(15)
    return 0
if __name__=="__main__":
    if sys.argv[1:]==["test"]:assert hit(['{"path":"a/Cargo.lock"}','{"path":"Cargo.lock","sha256":"x"}'],"Cargo.lock")["sha256"]=="x" and hit(['{"path":"b"}'],"Cargo.lock") is None;print("all good")
    else:sys.exit(main(float(sys.argv[1]),*sys.argv[2:4]))
