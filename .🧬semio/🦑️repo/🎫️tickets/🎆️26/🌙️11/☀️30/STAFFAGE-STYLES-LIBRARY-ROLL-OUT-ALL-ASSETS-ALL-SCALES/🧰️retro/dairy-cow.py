"""🐄 Hornless dairy cow in cream and ink with separate udder and dewclaws."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-30-study"
SLUG="dairy-cow"
PATCHES=[("hip","lumbar",[(-.22,.08),(-.17,.23),(.01,.26),(.14,.20),(.13,.10),(.036,.054),(-.048,-.109),(-.168,-.14)],.21,.272),("flank","lumbar",[(.23,.09),(.31,.18),(.51,.17),(.57,.084),(.52,-.018),(.64,-.10),(.59,-.23),(.43,-.26),(.35,-.19),(.31,-.098),(.23,-.067)],.23,.347),("ribs","thorax",[(.70,.14),(.87,.15),(1.01,.082),(1.05,-.056),(.95,-.10),(.99,-.191),(.88,-.26),(.73,-.215),(.78,-.079),(.67,.009)],.22,.348),("brisket","thorax",[(1.05,-.22),(1.19,-.19),(1.35,-.24),(1.38,-.37),(1.31,-.426),(1.12,-.40)],.16,.267)]

def holstein(s,patches,dew,face,teats):
    f=Fig(SLUG,"🐕️animals/"+SLUG,s,pen={50:.035,100:.028,200:.021,500:.014}[s])
    f.run("hindquarter","lumbar",[(-.333,-.005,.071,.089,3),(-.26,.003,.222,.21,3),(-.10,.012,.279,.269,3),(.11,.009,.276,.29,3),(.37,-.07,.26,.29,3)],"cream","white-hair",2.0)
    f.run("dairy-barrel","lumbar",[(-.07,-.12,.21,.23,3),(.18,-.16,.34,.29,3),(.45,-.18,.366,.338,3),(.81,-.19,.359,.36,3),(1.13,-.17,.339,.328,3),(1.39,-.15,.282,.242,3),(1.49,-.16,.127,.144,3)],"cream","white-hair",2.1)
    f.run("withers","thorax",[(.52,.04,.13,.24,3),(.95,.061,.17,.265,3),(1.17,.071,.221,.245,3),(1.39,.031,.13,.173,3)],"cream","white-hair",2.14)
    f.run("neck","neck",[(1.18,-.085,.226,.148,3),(1.39,-.032,.201,.147,3),(1.59,.015,.17,.131,3),(1.78,.063,.133,.105,3),(1.94,.09,.100,.088,3)],"cream","white-hair",2.25)
    f.run("long-face","head",[(1.846,.038,.129,.076,3),(1.934,.054,.145,.111,3),(2.029,-.035,.172,.107,3),(2.092,-.160,.141,.090,3),(2.146,-.267,.088,.071,3),(2.177,-.31,.045,.056,3)],"cream","white-hair",2.52)
    f.orb("soft-muzzle","head",(2.130,-.318,0),(.049,.043,.076),"burnt-orange-flat","bare-skin",2.77,steps=12 if s<=100 else 8)
    f.run("jaw-line","jaw",[(1.910,-.063,.044,.067,3),(1.981,-.143,.053,.077,3),(2.10,-.296,.035,.060,3)],"mustard-flat","bare-skin",2.49)
    for side,sign in [("n",-1),("f",1)]:
        f.path("spoon-ear-"+side,"ear-"+side,[(1.961,.133,sign*.066,.017),(1.945,.144,sign*.107,.033),(1.912,.154,sign*.204,.050),(1.885,.170,sign*.265,.015)],"brown-black","black-hair",2.72,slender=True)
        f.orb("eye-"+side,"head",(2.011,.088,sign*.101),(.026,.023,.014),"brown-black","bare-skin",2.89,steps=8)
        if face:
            f.orb("nostril-"+side,"head",(2.152,-.302,sign*.051),(.012,.008,.012),"brown-black","bare-skin",2.92,steps=8)
        for tag,b,outline,inside,outside in PATCHES:
            if tag in patches:
                f.slab(f"holstein-{tag}-{side}",b,outline,*sorted((sign*inside,sign*outside)),"brown-black","black-hair",2.48)
    f.orb("udder-bag","udder",(.175,-.498,0),(.228,.158,.176),"burnt-orange-flat","bare-skin",1.77,steps=12 if s<=100 else 8)
    for i,(x,z) in enumerate(teats):
        f.path("teat-"+str(i),"udder",[(x,-.59,z,.030),(x+.006,-.644,z,.026),(x+.004,-.699,z,.014)],"mustard-flat","bare-skin",1.83,slender=True)
    for side,sign in [("n",-1),("f",1)]:
        for leg,segments in [("h",[("thigh",.128,.112,.081),("shank",.080,.074,.046),("metatarsus",.045,.032,.029),("pastern",.036,.030,.026)]),("f",[("humerus",.105,.083,.061),("forearm",.072,.053,.039),("cannon",.040,.033,.026),("pastern",.033,.026,.023)])]:
            foot=leg+side
            for j,(part,r,m,w) in enumerate(segments):
                b=part+"-"+foot;L=f.rest[b]["length"]
                f.limb(f"{part}-coat-{foot}",b,[(-.018,0,r*.91,r*.80,3),(.31*L,.006,r,r*.86,3),(.69*L,.004,m,m*.87,3),(L+.013,0,w,w*.91,3)],"cream" if j<2 or side=="f" else "burnt-orange-flat","white-hair",1.66 if side=="f" else 2.19)
            hoof="hoof-"+foot;x,y,z=f.rest[hoof]["o"]
            for j,off in enumerate([-.022,.022]):
                f.run(f"split-claw-{foot}-{j}",hoof,[(x-.044,y-.012,.028,.021,4),(x-.008,y-.017,.043,.025,4),(x+.047,y-.027,.03,.021,4),(x+.063,y-.039,.014,.017,4)],"brown-black","claw-horn",2.38,zc=z+off)
            if dew:
                f.orb("dewclaw-"+foot,"pastern-"+foot,(x-.038,y+.025,z+sign*.027),(.016,.017,.012),"mustard-flat","claw-horn",2.40,steps=8)
    for j,(k,start,end,r) in enumerate([("tail-1",(-.27,.21,0),(-.32,-.09,0),.035),("tail-2",(-.32,-.09,0),(-.34,-.54,0),.025),("tail-3",(-.34,-.54,0),(-.338,-.85,.004),.021)]):
        f.path("plumb-"+k,k,[(*start,r),(*end,r*.73)],"cream" if j<2 else "brown-black","white-hair" if j<2 else "black-hair",1.98,slender=True)
    f.orb("tail-brush","tail-3",(-.337,-.747,.003),(.041,.125,.033),"brown-black","black-hair",2.0,steps=8)
    ch=decisions(("Hornless Holstein with irregular ink patches, split claws and a full udder.","Hornlose Holsteinkuh mit unregelmäßigen dunklen Flecken, gespaltenen Klauen und vollem Euter."),("Long barrel, angular high hips and a low muzzle define the dairy profile.","Langer Rumpf, kantige hohe Hüften und ein tiefes Flotzmaul prägen die Milchkuh."),(f"{len(patches)} coat patches per side and {len(teats)} teats.",f"{len(patches)} Fellflecken je Seite und {len(teats)} Zitzen."),("Hair strands and small skin folds are omitted.","Einzelhaare und kleine Hautfalten entfallen."))
    f.write(ch,ch,{"en":"Ink-and-cream Holstein with a rust udder.","de":"Schwarz-cremefarbene Holsteinkuh mit rostrotem Euter."} if s==50 else None)

if __name__=="__main__":
    holstein(50,["hip","flank","ribs","brisket"],True,True,[(.091,-.092),(.239,-.095),(.097,.092),(.238,.095)])
    holstein(100,["hip","flank","ribs"],True,True,[(.091,-.092),(.239,-.095),(.097,.092),(.238,.095)])
    holstein(200,["hip","ribs"],False,True,[(.10,-.083),(.23,.081)])
    holstein(500,["flank","brisket"],False,False,[])
