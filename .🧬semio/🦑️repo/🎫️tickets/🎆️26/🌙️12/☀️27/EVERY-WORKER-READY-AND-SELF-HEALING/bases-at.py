"""⏰ At a given time: do the bases of a stage still stand on live, and does its tree differ from live at all? Usage: bases-at.py <HH:MM|now> <stage> …"""
import datetime,hashlib,json,os,sys,time
if sys.argv[1]!='now':
    h,m=map(int,sys.argv[1].split(':'));w=datetime.datetime.now().replace(hour=h,minute=m,second=0)
    while datetime.datetime.now()<w: time.sleep(5)
R='/Users/ueli/Documents/semio/';H=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.isfile(p) else None
for s in sys.argv[2:]:
    D=os.path.expanduser('~/.local/share/semio/')+s;B=json.load(open(D+'/stage.json'))['bases'];mv=[p for p,v in B.items() if H(R+p)!=v];print(time.strftime('%T'),s,len(B),'files; bases moved',len(mv),'; already live',sum(H(R+p)==H(D+'/tree/'+p) for p in B),[(p[-90:]) for p in mv[:6]],flush=True)
