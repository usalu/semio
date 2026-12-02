"""🐿️ Red squirrel with tufted ears, cream bib and a six-jointed feathered brush."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-32-study"

def sciurus(s,locks,tufts,claws):
    f=Fig("red-squirrel","🐕️animals/red-squirrel",s,pen={50:.004,100:.003,200:.0025,500:.002}[s])
    f.run("round-rump","spine-r",[(-.012,0,.013,.012,2),(.003,0,.029,.024,2),(.023,-.001,.032,.026,2),(.046,-.002,.026,.023,2),(.059,-.003,.018,.019,2)],"burnt-orange-flat","fur-red",2)
    f.run("arched-loin","lumbar",[(.025,-.002,.024,.021,2),(.047,.003,.030,.025,2),(.074,.006,.029,.025,2),(.099,.002,.025,.023,2),(.123,-.004,.025,.023,2),(.142,-.005,.014,.017,2)],"burnt-orange-flat","fur-red",2.08)
    f.run("cream-belly","lumbar",[(.035,-.021,.006,.016,2),(.061,-.018,.011,.019,2),(.093,-.018,.010,.018,2),(.121,-.020,.010,.014,2),(.135,-.013,.007,.012,2)],"cream","fur-white",2.14)
    f.path("neck","neck",[(.121,-.001,0,.022),(.143,.005,0,.020),(.159,.012,0,.017)],"burnt-orange-flat","fur-red",2.24,slender=True)
    f.run("small-head","head",[(.143,.012,.014,.014,2),(.158,.014,.019,.020,2),(.173,.015,.019,.021,2),(.189,.010,.014,.016,2),(.206,.005,.008,.010,2),(.211,.005,.005,.006,2)],"burnt-orange-flat","fur-red",2.34)
    f.orb("button-nose","head",(.210,.007,0),(.0038,.0037,.0053),"brown-black","bare-skin",2.48,steps=8)
    for side,sign in [("n",-1),("f",1)]:
        f.orb("large-eye-"+side,"head",(.183,.021,sign*.017),(.006,.006,.0037),"brown-black","cornea",2.53,steps=8)
        f.path("ear-tuft-"+side,"head",[(.170,.025,sign*.012,.006),(.170,.036,sign*.014,.007),(.167,.047,sign*.015,.005),(.163,.057,sign*.017,.001)],"burnt-orange-flat","fur-red",2.40,slender=True)
        for j,(dx,dy) in enumerate(tufts):f.path(f"ear-hair-{side}-{j}","head",[(.167+dx,.044,sign*.015,.002),(.162+dx,.054+dy,sign*.017,.0004)],"brown-black","fur-red",2.47,slender=True)
        for leg,segments in [("fore",[("arm",.009,.006),("forearm",.006,.004)]),("hind",[("thigh",.019,.011),("shank",.011,.006)])]:
            for tag,r,w in segments:
                b=tag+"-"+side;L=f.rest[b]["length"]
                f.limb("fur-"+b,b,[(-.003,0,r*.91,r*.80,2),(.33*L,.001,r,r*.79,2),(.73*L,.001,w*1.14,w,2),(L+.002,0,w,w*.89,2)],"burnt-orange-flat","fur-red",2.17 if sign<0 else 1.77)
            b=("hand" if leg=="fore" else "foot")+"-"+side;x,y,z=f.rest[b]["o"]
            if leg=="hind":
                f.path("long-sole-"+side,b,[(x-.009,y-.003,z,.006),(x+.002,y-.012,z,.007),(x+.021,y-.022,z,.005),(x+.027,y-.026,z,.003)],"mustard-flat","bare-skin",2.23,slender=True)
            else:f.path("palm-"+side,b,[(x-.002,y+.001,z,.004),(x+.006,y-.006,z,.005),(x+.013,y-.009,z,.003)],"mustard-flat","bare-skin",2.23,slender=True)
            offx,offy=(.025,-.023) if leg=="hind" else (.011,-.008)
            for k,off in enumerate(claws):f.path(f"digit-{b}-{k}",b,[(x+offx,y+offy,z+off*.4,.0018),(x+offx+.006,y+offy-.005,z+off,.0014),(x+offx+.008,y+offy-.014,z+off,.0006)],"brown-black","bare-skin",2.33,slender=True)
            if not claws and leg=="hind":f.path("toe-tip-"+side,b,[(x+.023,y-.024,z,.004),(x+.031,y-.035,z,.001)],"mustard-flat","bare-skin",2.28,slender=True)
    brush=[((-.004,.013),(-.029,.021),.010,.016),((-.026,.020),(-.061,.032),.016,.025),((-.056,.031),(-.089,.042),.024,.030),((-.084,.042),(-.123,.053),.030,.029),((-.114,.053),(-.151,.064),.029,.024),((-.142,.063),(-.181,.073),.023,.002)]
    for j,(a,b,r,w) in enumerate(brush):
        bone="tail-"+str(j+1)
        f.path("brush-"+str(j),bone,[(a[0],a[1],0,r),((a[0]+b[0])*.5,(a[1]+b[1])*.5,0,(r+w)*.52),(b[0],b[1],0,w)],"burnt-orange-flat","tail-fur",1.94+j*.007,slender=True)
        if j in locks:
            for k,sign in enumerate([-1,1]):
                f.path(f"brush-light-{j}-{k}",bone,[(a[0]+.003,a[1]+.003,sign*r*.85,.002),(b[0]+.007,b[1]+.006,sign*w*.91,.003),(b[0]-.002,b[1]+.009,sign*w*.88,.001)],"mustard-flat","tail-fur",2.34,slender=True)
    ch=decisions(("Chestnut squirrel with a cream belly, dark eyes and tufted ears.","Rotbraunes Eichhörnchen mit hellem Bauch, dunklen Augen und Ohrpinseln."),("Six articulated brush sections follow nibbling and bounding poses.","Sechs bewegliche Schweifabschnitte folgen Nage- und Sprunghaltungen."),(f"{len(locks)} highlighted brush sections.",f"{len(locks)} aufgehellte Schweifabschnitte."),("Individual whiskers are omitted.","Einzelne Tasthaare entfallen."))
    f.write(ch if s<=100 else None,ch,{"en":"Red squirrel with ochre tail locks.","de":"Eichhörnchen mit ockerfarbenen Schweifsträhnen."} if s==50 else None)

if __name__=="__main__":
    sciurus(50,[1,2,3,4,5],[(-.002,.002),(.002,.003)],[-.003,0,.003])
    sciurus(100,[2,3,5],[(0,.002)],[-.002,.002])
    sciurus(200,[2,4],[],[])
    sciurus(500,[3],[],[])
