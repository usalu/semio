"""🔥️ How local the changes of the fleet are: of the paths changed in each half hour, how many were created there, and how many of the edited ones had changed within the 6, 24 or 72 hours before. Reads the replica journal. Usage: python3 -I change-locality.py <hours>"""
import json,os,sys,glob,time
S='/Users/Shared/semio-store/v1/origins';H=int(sys.argv[1]);ev=[];t=time.time()
roots=('🧰️framework/','🌎️hub/','✏️s/','.storybook/')
for o in os.listdir(S):
    for f in sorted(glob.glob(f'{S}/{o}/journal/*')+glob.glob(f'{S}/{o}/segments/*'))[-60:]:
        if time.time()-t>45: print('time limit reached');break
        for l in open(f,errors='replace'):
            try: r=json.loads(l)
            except ValueError: continue
            p=r.get('path')
            if p and p.startswith(roots): ev.append((int(r['hlc'].split('-')[0]),p,r.get('operation','put'),r.get('sha256')))
ev.sort();print('events',len(ev),'from',time.strftime('%d. %H:%M',time.localtime(ev[0][0]/1e3)),'read in',round(time.time()-t,1),'s')
end=ev[-1][0];last={};first={};born={}
W={}
for at,p,op,sh in ev:
    k=int((end-at)//1800000)
    if at>end-H*3600000 and p not in W.setdefault(k,{}): W[k][p]=(at,op,last.get(p))
    last[p]=at
tot=dict(paths=0,known=0,h6=0,h24=0,h72=0,deleted=0,unknown_new=0,unknown_old=0)
for k in W:
    for p,(at,op,prev) in W[k].items():
        tot['paths']+=1
        if op!='put': tot['deleted']+=1
        if prev is not None:
            tot['known']+=1;d=(at-prev)/3.6e6;tot['h6']+=d<=6;tot['h24']+=d<=24;tot['h72']+=d<=72
        else:
            try: b=os.stat(p).st_birthtime*1000
            except OSError: continue
            tot['unknown_new' if b>at-600000 else 'unknown_old']+=1
print(tot)
now=end
for h in (6,24,72): print('hot set',h,'h:',len({p for a,p,_,_ in ev if a>now-h*3.6e6}),'paths')
