#!/usr/bin/env python3
"""🔏️ lock-after-landing.py <lock path> <landed sum> <mac with an own text> <size if joined> <size if replaced>: for ten minutes after a lock has landed, looks at live every 20 s and says at once when it is no longer the landed text; asks the named Mac every 60 s for size and time of its file and says when that changes. Changes nothing, starts nothing but the mesh's own listing."""
import hashlib,json,os,subprocess,sys,time
def listing(mac,path):
    """📏️ Size and time of one file on a Mac, or None without an answer."""
    folder,name=os.path.split(path)
    try:
        out=subprocess.run(["repo","fleet","mesh","call",mac,"listing","--input=-","--json","--language=en"],input=json.dumps({"dirs":[folder]},ensure_ascii=False).encode(),capture_output=True,timeout=60,cwd=ROOT).stdout.decode()
        row=next(x for x in json.JSONDecoder().raw_decode(out[out.find("{"):])[0]["result"]["rows"][0]["entries"] if x[0]==name)
        return row[2],time.strftime("%d %b %H:%M:%S",time.localtime(row[3]/1000))
    except Exception:return None
ROOT=os.path.expanduser("~/Documents/semio/")
if __name__=="__main__":
    path,landed,mac,joined,replaced=sys.argv[1:];last=seen=None;end=time.time()+600;ask=0
    while time.time()<end:
        now=hashlib.sha256(open(ROOT+path,"rb").read()).hexdigest()
        if now!=last:print(time.strftime("%T"),"live is the landed text" if now==landed else "LIVE IS ANOTHER TEXT: "+now,flush=True);last=now
        if time.time()>=ask:
            ask=time.time()+60;row=listing(mac,path)
            if row and row!=seen:print(time.strftime("%T"),mac,*row,{int(joined):"JOINED",int(replaced):"REPLACED, secure the text set aside"}.get(row[0],"neither of the two sizes"),flush=True);seen=row
        time.sleep(20)
    print(time.strftime("%T"),"ten minutes over; live","landed" if last==landed else last,"|",mac,seen)
