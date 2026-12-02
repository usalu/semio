"""🎶 Concert keyboard, graduated resonators and a pair of parked mallets on a rolling stand."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-52-study"
def xylophone(s,notes,sharps,width,wear):
    f=Fig("used-xylophone","🪑️objects/used-xylophone",s,pen={50:.007,100:.006,200:.004,500:.003}[s])
    def board(tag,b,x0,x1,z0,z1,h,th,c,m,order):
        coords=[f.loc(b,(x,h,z)) for x,z in [(x0,z0),(x1,z0),(x1,z1),(x0,z1)]]
        f.board(tag,b,[(v[0],v[2]) for v in coords],coords[0][1],coords[0][1]+th,c,m,order)
    for end,x in [("bass",-.6925),("treble",.6925)]:
        leg="leg-"+end
        f.path("axle-"+end,leg,[(x,.105,-.229,.024),(x,.105,.392,.024)],"brown-black","steel-powder",1.02)
        for side,z in [("r",-.2284),("l",.3916)]:
            k=end+"-"+side
            f.path("leg-"+k,leg,[(x,.112,z,.019),(x,.766,.0816+(z-.0816)*(.92 if end=="bass" else .48),.020)],"teal-flat","steel-powder",1.06)
            f.path("fork-"+k,"castor-"+k,[(x,.098,z,.017),(x-.027,.039,z,.012)],"mustard-flat","steel-zinc",1.05)
            f.orb("tyre-"+k,"wheel-"+k,(x-.03,.0375,z),(.0375,.0375,.014),"brown-black","rubber",1.07)
            if end=="bass":
                f.path("brake-"+k,"brake-"+k,[(x,.070,z,.007),(x+.040,.063,z,.009)],"burnt-orange-flat","steel-zinc",1.08)
        depth=.345 if end=="bass" else .190
        board("end-cheek-"+end,"keyboard",x-.0125,x+.0125,.0816-depth,.0816+depth,.77,.09,"burnt-orange-flat","beech",1.18)
    f.path("stand-brace","stand",[(-.6925,.334,.0816,.018),(.6925,.334,.0816,.018)],"teal-flat","steel-powder",1.08)
    for i,(l,r,h) in enumerate([(-.235,-.072,.824),(.012,.036,.824),(.137,.124,.844),(.399,.236,.844)]):
        f.path("rail-"+str(i),"keyboard",[(-.680,h,l,.020),(.680,h,r,.020)],"burnt-orange-flat","beech",1.19)
    for sharp,indices in [(False,notes),(True,sharps)]:
        b="accidentals" if sharp else "naturals"
        for i in indices:
            x=-.65+.052*i+(.026 if sharp else 0)
            h=.868 if sharp else .848
            near=.0966 if sharp else .0666
            far=.4728-.0076*i if sharp else -.3134+.0076*i
            col="burnt-orange-flat" if i==10 or not sharp else "brown-black"
            wood="padauk" if i==10 and not sharp else "rosewood"
            name=("raised-" if sharp else "lower-")+str(i)
            board("bar-"+name,b,x-width,x+width,min(near,far),max(near,far),h,.022,col,wood,1.34 if sharp else 1.32)
            mid=(near+far)/2
            bottom=(.628 if sharp else .595)+.133*(i/25)**.72
            f.path("tube-"+name,"resonators-"+b,[(x,bottom,mid,.019),(x,h-.019,mid,.019)],"mustard-flat","alu-lacquer",1.16)
            if wear and not sharp and i in (0,5,12,16,19):
                board("rub-"+name,b,x-width*.55,x+width*.48,mid-.023,mid+.019,h+.022,.0005,"mustard-flat",wood,1.37)
    for label,x in [("bass",-.442),("treble",-.338)]:
        b="mallet-"+label
        f.path("shaft-"+label,b,[(x,.863,-.4727,.004),(x,.876,-.262,.004),(x,.885,-.109,.004)],"cream","rattan",1.41)
        f.orb("beater-"+label,b,(x,.885,-.1085),(.015,.015,.015),"brown-black","phenolic",1.43)
    ch=decisions(("Two banks of graduated bars and resonators over a braked concert stand.","Zwei Reihen abgestufter Klangstäbe und Resonatoren über gebremstem Konzertgestell."),("The raised chromatic bank tapers towards the treble end; two mallets rest across the bass.","Die erhöhte chromatische Reihe verjüngt sich zum Diskant; zwei Schlägel liegen über dem Bass."),(f"{len(notes)} natural and {len(sharps)} raised marks.",f"{len(notes)} untere und {len(sharps)} erhöhte Stäbe."),("Fine tuning cuts on bar undersides are omitted.","Feine Stimmkerben auf den Stabunterseiten entfallen."))
    f.write(ch,ch,{"en":"Used concert xylophone on its wheeled stand.","de":"Gebrauchtes Konzertxylophon auf Rollgestell."} if s==50 else None)
if __name__=="__main__":
    xylophone(50,list(range(26)),[0,1,2,4,5,7,8,9,11,12,14,15,16,18,19,21,22,23],.020,True)
    xylophone(100,list(range(26)),[0,1,2,4,5,7,8,9,11,12,14,15,16,18,19,21,22,23],.020,False)
    xylophone(200,[0,2,4,6,8,10,12,14,16,18,20,22,24,25],[0,2,4,7,9,11,14,16,19,21,23],.020,False)
    xylophone(500,[0,3,6,9,12,15,18,21,24,25],[0,4,7,11,14,18,21,23],.020,False)
