"""❔️ Says for every ticket stage relief.py may land why it does not land yet, by the program's own rules. Reads only, lands nothing. Usage: python3 -I relief-why.py"""
import glob,json,os,sys,time
C=os.path.dirname(os.path.abspath(__file__));s=open(C+"/relief.py",encoding="utf8").read();s=s[:s.index('\nif "--once" in sys.argv')];N={"__file__":C+"/relief.py","__name__":"why"};sys.argv=["relief.py"];exec(compile(s,"relief.py","exec"),N)
print(time.strftime("%T"),"machines over the limit:",N["behind"](),"without g1-m15 and g1-m03:",N["behind"](N["LATE"]));both=N["RULE"]["shared"]();L=N["L"]
for f in sorted(glob.glob(L+"m[0-9][0-9]-held-*-stage/stage.json"),key=N["order"]):
    n=os.path.basename(os.path.dirname(f));age=time.time()-os.path.getmtime(f)
    if n[:3] not in N["M"] or age>2*86400 or glob.glob(L+n+"-rollback-*"):continue
    P=list(json.load(open(f))["bases"]);live=sum(os.path.lexists(N["R"]+p) for p in P)
    held=os.path.isfile(C+"/relief-hold.txt") and n in open(C+"/relief-hold.txt").read().split();print("HELD BACK" if held else "",n,len(P),"files,",live,"on live,",f"{age/3600:.1f} h |",N["RULE"]["why_not"](P,time.localtime().tm_hour,N["turn"](n[:3]),both,None,max(N["turn"](m) or 0 for m in N["M"]),N["behind"](N["LATE"]),N["relieved"](n[:3])) or "may land")
