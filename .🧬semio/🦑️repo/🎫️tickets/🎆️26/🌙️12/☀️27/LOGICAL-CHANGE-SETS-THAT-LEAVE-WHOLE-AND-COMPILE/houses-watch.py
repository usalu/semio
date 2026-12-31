"""🏠️ Watches eight changed files of g1-m03 (houses, above 1 MiB, never sent): one listing question every ten minutes, names, sizes and times only. Ends and rings when one of them no longer has the size and time of the listing of 30 December, 15:17; says whether it now equals live's size (then its old bytes lie in .cache/f/lost there). Three silent rounds in a row are said once.
Usage: python3 -u -B -I houses-watch.py [hours=20]"""
import json,os,sys,time
C=os.path.dirname(os.path.abspath(__file__))+"/";L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";F=json.load(open(L+"m03-full.json"))["files"];H=[l.rstrip("\n").split("\t")[-1] for l in open(C+"m03-large-files.tsv",encoding="utf8")];H=[p for p in H if "🏠️houses" in p and p in F];D=sorted({os.path.dirname(p) for p in H});ns={};exec(open(L+"mesh_ask.py").read(),ns);end=time.time()+float(sys.argv[1] if len(sys.argv)>1 else 20)*3600;quiet=0
print(time.strftime("%T"),"watching",len(H),flush=True);assert len(H)==8
while time.time()<end:
    try:rows,_=ns["ask"]("m03","listing",D,partly=True)
    except Exception:rows=[]
    N={r["dir"]+"/"+e[0]:(e[2],int(e[3])) for r in rows for e in r.get("entries") or []};quiet=0 if N else quiet+1
    if quiet==3:print(time.strftime("%T"),"m03 gave no answer three times",flush=True)
    moved=[(p,N.get(p)) for p in H if N and N.get(p)!=(F[p][0],F[p][1])]
    if moved:
        for p,n in moved:
            l=os.path.getsize(R+p) if os.path.isfile(R+p) else None;print(time.strftime("%T"),"CHANGED THERE",p,"| was",F[p][0],"now",n and n[0],"at",n and time.strftime("%d %b %H:%M:%S",time.localtime(n[1]/1000)),"|","EQUALS LIVE: look in lost, or it was sent" if n and n[0]==l else "gone" if n is None else "new text there",flush=True)
        sys.exit(0)
    time.sleep(600)
print("unchanged")
