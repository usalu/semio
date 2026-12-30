"""🔔️ Ends as soon as a stage mNN-asks-N-stage (a missing half that only the main session may land) stands that asks-told.txt does not name and whose files live still lacks. Usage: python3 -I asks-bell.py <seconds>"""
import glob,json,os,sys,time
C=os.path.dirname(os.path.abspath(__file__));L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";end=time.time()+float(sys.argv[1])
while time.time()<end:
    told=set(open(C+"/asks-told.txt").read().split()) if os.path.isfile(C+"/asks-told.txt") else set();new=[]
    for f in glob.glob(L+"m[0-9][0-9]-asks-*-stage/stage.json"):
        n=os.path.basename(os.path.dirname(f))
        if n in told or glob.glob(L+n+"-rollback-*"):continue
        left=[p for p in json.load(open(f))["bases"] if not os.path.lexists(R+p)]
        if left:new.append((n,left))
    if new:[print(n,len(l),"files live lacks:",*(p[-100:] for p in l[:4]),sep="\n   ") for n,l in new];break
    time.sleep(20)
