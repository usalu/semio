"""🗺️ Tells when a machine that was working off git objects begins a new plan of files (git objects waiting at 0, or the working-tree count falls by 15 or more from its highest), and writes a line every ten minutes with both counts. Reads the published records on the hub's disk only. Usage: python3 -I plan-watch.py <minutes> <g1-m15> ..."""
import json,sys,time
O="/Users/Shared/semio-store/v1/origins/";n=lambda x:len(x) if isinstance(x,list) else (x or 0);end=time.time()+float(sys.argv[1])*60;top={};said={};first={}
while time.time()<end:
    for m in sys.argv[2:]:
        try:q=json.load(open(O+m+"/attest.json"))["queue"]
        except (OSError,ValueError,KeyError):continue
        w,g=n(q.get("checkout")),n(q.get("incoming"))-n(q.get("checkout"));first.setdefault(m,(time.time(),w,g));top[m]=max(top.get(m,0),w);t=time.time()
        if m not in said:
            if g==0 and first[m][2]>0 or w<=top[m]-15:said[m]=t;print(time.strftime("%T"),m,"GIT TAIL ENDED, so a new plan has begun: working tree" if g==0 and first[m][2]>0 else "files are being put in place (no sign of a new plan): working tree",w,"(highest",str(top[m])+"), git objects",g,flush=True)
        if t-first[m][0]>600:
            f=first[m];print(time.strftime("%T"),m,"working tree",f[1],"->",w,"| git objects",f[2],"->",g,"| per minute",round((f[2]-g)/(t-f[0])*60,1),"git,",round((f[1]-w)/(t-f[0])*60,1),"files (net)",flush=True);first[m]=(t,w,g)
    time.sleep(6)
