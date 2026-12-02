"""🎹 Baby grand strapped on its padded edge skid for moving."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-43-study"

def grand(s,curve,strings,keylines,accidentals,scuffs):
    f=Fig("used-baby-grand-piano","🪑️objects/used-baby-grand-piano",s,pen={50:.010,100:.008,200:.006,500:.004}[s])
    def plank(id,bone,u0,u1,w0,w1,v0,v1,ink,stock,level):
        f.board(id,bone,[(u0,w0),(u1,w0),(u1,w1),(u0,w1)],v0,v1,ink,stock,level)
    def block(id,bone,x0,x1,y0,y1,z0,z1,ink,stock,level):
        f.stack(id,bone,[(y0,(x0+x1)/2,(x1-x0)/2,(z1-z0)/2,14),(y1,(x0+x1)/2,(x1-x0)/2,(z1-z0)/2,14)],ink,stock,level,zc=(z0+z1)/2)
    for i,z in enumerate([-.72,.00,.72]):
        block("skid-batten-"+str(i),"skid",-.184,.184,0,.020,z-.043,z+.043,"brown-black","plywood",1.01)
    block("skid-deck","skid",-.200,.200,.020,.045,-.85,.85,"burnt-orange-flat","plywood",1.04)
    block("skid-carpet","skid",-.196,.196,.045,.055,-.841,.841,"mustard-flat","carpet",1.06)
    outline=[(0,-.55),(1.45,-.55),*curve,(0,.63)]
    f.board("spruce-soundboard","case",outline,.002,.023,"mustard-flat","spruce",1.16)
    for i,((a,b),(c,e)) in enumerate(zip(outline,outline[1:]+outline[:1])):
        length=math.hypot(c-a,e-b)
        dx,dz=(e-b)*.018/length,-(c-a)*.018/length
        f.board("polished-rim-"+str(i),"case",[(a,b),(c,e),(c-dx,e-dz),(a-dx,b-dz)],.001,.302,"teal-flat","case-lacquer",1.58)
    f.board("gold-harp","case",[(.063,-.323),(1.38,-.323),(1.31,-.17),(.97,.03),(.41,.5),(.104,.682),(.062,.66)],.030,.053,"burnt-orange-flat","cast-iron",1.26)
    for i in range(strings):
        u=.085+i*(1.245/max(1,strings-1))
        tail=.623-.90*(u/1.39)
        plank("wire-"+str(i),"case",u,u+.002,-.31,tail,.054,.056,"cream","string-steel",1.30)
    f.board("polished-wing-lid","lid",[(0,-.36),(1.45,-.36),*curve,(0,.63)],-.020,0,"teal-flat","lid-lacquer",1.72)
    plank("front-lid-flap","lid-flap",0,1.45,-.240,0,-.020,0,"teal-flat","lid-lacquer",1.73)
    plank("keybed","case",0,1.45,-.750,-.320,-.030,.005,"brown-black","case-lacquer",1.30)
    plank("ivory-naturals","case",.1125,1.3375,-.738,-.571,.045,.067,"cream","key-ivorine",1.64)
    for i in keylines:
        u=.1125+i*1.225/52
        plank("ivory-seam-"+str(i),"case",u,u+.0018,-.738,-.571,.067,.068,"brown-black","key-ebonite",1.66)
    for i in accidentals:
        u=.1125+i*1.225/52-.006
        plank("ebony-sharp-"+str(i),"case",u,u+.012,-.671,-.571,.067,.079,"brown-black","key-ebonite",1.68)
    for i,(l,r) in enumerate([(0,.110),(1.34,1.45)]):
        plank("cheek-"+str(i),"case",l,r,-.748,-.52,.005,.080,"teal-flat","case-lacquer",1.71)
    plank("fallboard","fallboard",0,1.225,-.150,0,-.007,.006,"burnt-orange-flat","case-lacquer",1.75)
    for prop,length in [("prop-long",.48),("prop-short",.19)]:
        f.limb(prop,prop,[(0,0,.008,.008,4),(length,0,.006,.008,4)],"mustard-flat","beech-raw",1.47)
    plank("music-rest","desk",0,.64,0,.27,-.007,.007,"brown-black","case-lacquer",1.51)
    for leg,x,y,z,sign in [("leg-bass",-.2005,.05,-.62,-1),("leg-treble",-.2005,.15,-.62,-1),("leg-tail",.2005,.05,.55,1)]:
        f.limb(leg+"-taper",leg,[(0,0,.048,.045,5),(.058,0,.044,.044,5),(.48,0,.026,.028,5),(.554,0,.024,.025,4)],"burnt-orange-flat","case-lacquer",1.99)
        f.limb(leg+"-caster-socket",leg,[(.548,0,.027,.028,4),(.581,0,.022,.023,4),(.602,0,.011,.014,4)],"mustard-flat","brass",2.01)
        f.orb(leg+"-wheel",leg,(x+sign*.600,y,z),(.025,.018,.024),"brown-black","brass",2.03)
    block("lyre-head","lyre",.193,.453,.555,.605,-.50,-.44,"teal-flat","case-lacquer",1.91)
    block("pedal-box","lyre",.213,.433,.000,.075,-.52,-.42,"teal-flat","case-lacquer",1.92)
    for i,x in enumerate([.250,.396]):
        f.path("lyre-upright-"+str(i),"lyre",[(x,.07,-.47,.015),(x,.42,-.47,.013),(x,.567,-.47,.020)],"burnt-orange-flat","case-lacquer",1.90)
    for pedal,x in [("pedal-soft",.263),("pedal-sostenuto",.323),("pedal-sustain",.383)]:
        f.path(pedal,pedal,[(x,.040,-.470,.009),(x,.030,-.568,.011),(x,.040,-.623,.015),(x,.044,-.641,.008)],"mustard-flat","brass",1.95)
    for letter,z in [("a",-.15),("b",.30)]:
        base="strap-"+letter+"-"
        f.stack(base+"rising",base+"up",[(.0015,-.2015,.0015,.025,12),(1.5065,-.161,.0015,.025,12)],"mustard-flat","webbing",2.12,zc=z)
        f.stack(base+"return",base+"down",[(.0015,.203,.0015,.025,12),(1.5065,.164,.0015,.025,12)],"mustard-flat","webbing",2.12,zc=z)
        f.run(base+"cross",base+"top",[(-.161,1.507,.0015,.025,12),(.164,1.507,.0015,.025,12)],"mustard-flat","webbing",2.13,zc=z)
        block(base+"ratchet",base+"top",-.041,.020,1.508,1.536,z-.018,z+.018,"brown-black","brass",2.15)
    if scuffs:
        plank("lid-worn-edge","lid",.08,.38,.514,.518,-.022,-.020,"mustard-flat","worn-finish",1.74)
    ch=decisions(("Side-standing baby grand on a carpeted moving skid, with its three legs removed.","Seitlich auf dem gepolsterten Transportschlitten stehender Stutzflügel mit drei abgenommenen Beinen."),("Two gold straps cross the curved case. The three loose casters and separate pedal lyre sit beside it.","Zwei goldene Gurte umfassen den geschwungenen Korpus. Drei lose Rollenfüße und die separate Pedallyra liegen daneben."),(f"{strings} string lines beneath the hinged wing lid.",f"{strings} Saitenlinien unter dem aufklappbaren Flügeldeckel."),("Tiny hinge screws are omitted.","Die kleinen Scharnierschrauben entfallen."))
    f.write(ch,ch,{"en":"Used baby grand strapped on edge for transport.","de":"Gebrauchter Stutzflügel zum Transport auf die Seite gegurtet."} if s==50 else None)

if __name__=="__main__":
    sharps=[i for i in range(1,52) if (i-1)%7 in (0,2,3,5,6)]
    grand(50,[(1.45,-.345),(1.42,-.22),(1.34,-.14),(1.17,-.08),(1.04,.04),(.84,.19),(.59,.41),(.42,.57),(.24,.73),(.15,.75),(.06,.74),(.015,.70)],26,range(1,52),sharps,True)
    grand(100,[(1.45,-.34),(1.41,-.21),(1.22,-.10),(.98,.07),(.56,.44),(.23,.73),(.13,.75),(.04,.72)],14,range(2,52,2),sharps,True)
    grand(200,[(1.45,-.34),(1.39,-.19),(1.11,-.03),(.63,.39),(.25,.72),(.13,.75),(.03,.71)],8,range(4,52,4),sharps[::2],False)
    grand(500,[(1.45,-.33),(1.35,-.17),(.92,.12),(.25,.72),(.12,.75),(.03,.71)],4,range(7,52,7),sharps[::4],False)
