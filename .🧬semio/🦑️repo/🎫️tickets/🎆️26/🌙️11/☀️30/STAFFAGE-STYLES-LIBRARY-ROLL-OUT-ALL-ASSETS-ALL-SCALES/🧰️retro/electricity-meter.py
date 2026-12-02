"""🔢 Ferraris induction meter with a sealed cover, roller register and aluminium disc."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-56-study"
def ferraris(s,case,digits,seals):
    f=Fig("electricity-meter","🔌️appliances/electricity-meter",s,pen={50:.0016,100:.0011,200:.0009,500:.0007}[s])
    def slab(tag,poly,lo,hi,c,m,z,b="body"):f.slab(tag,b,poly,lo,hi,c,m,z)
    def rect(tag,x0,x1,y0,y1,lo,hi,c,m,z):slab(tag,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],lo,hi,c,m,z)
    rect("backplate",-.066,.066,-.102,.094,.053,.059,"brown-black","abs-plastic",1.01)
    if s!=500:slab("mount-lug",[(-.008,.088),(.008,.088),(.008,.101),(.004,.106),(-.004,.106),(-.008,.101)],.056,.059,"burnt-orange-flat","steel-zinc",1.02)
    slab("terminal-cap",[(-.064,-.098),(-.057,-.106),(.057,-.106),(.064,-.098),(.064,-.05),(-.064,-.05)],-.012,.048,"teal-flat","abs-plastic",1.06)
    slab("enclosure",case,-.050,.044,"cream","abs-plastic",1.10)
    rect("view-window",-.047,.047,-.025,.073,-.0565,-.050,"teal-flat","polycarbonate",1.12)
    rect("counter-bed",-.033,.033,.031,.061,-.057,-.055,"brown-black","abs-plastic",1.14)
    for i,x in enumerate(digits):
        rect("counter-roller-"+str(i),x-.0034,x+.0034,.037,.054,-.0576,-.057,"mustard-flat" if i==len(digits)-1 else "cream","abs-plastic",1.15)
    f.turned("rotor-disc","disc",[(.0192,0),(.0192,.042),(.0208,.042),(.0208,0)],"mustard-flat","aluminium-disc",1.17)
    f.turned("turning-hub","disc",[(.0164,0),(.0164,.005),(.0236,.005),(.0236,0)],"burnt-orange-flat","steel-zinc",1.19)
    slab("black-index",[(-.006,-.0108),(.006,-.0108),(.006,-.0092),(-.006,-.0092)],-.0462,-.0412,"brown-black","aluminium-disc",1.20,"disc")
    for j,(x,y) in enumerate(seals):f.orb("seal-"+str(j),"body",(x,y,-.055),(.003,.003,.004),"burnt-orange-flat","steel-zinc",1.21)
    ch=decisions(("Induction meter with roller register and horizontal Ferraris disc.","Induktionszähler mit Rollenzählwerk und waagrechter Ferraris-Scheibe."),("The cream enclosure steps down into a separate teal terminal cap.","Die cremefarbene Haube endet über einer abgesetzten türkisen Klemmenabdeckung."),(f"{len(digits)} counter rollers.",f"{len(digits)} Zählwerksrollen."),("Small maker lettering is omitted.","Kleine Herstelleraufschriften entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Ferraris electricity meter.","de":"Ferraris-Stromzähler."} if s==50 else None)
if __name__=="__main__":
    ferraris(50,[(-.066,-.037),(-.057,-.046),(.057,-.046),(.066,-.037),(.066,.080),(.055,.094),(-.055,.094),(-.066,.080)],[-.024,-.014,-.004,.006,.016,.026],[(-.055,-.032),(.055,-.032)])
    ferraris(100,[(-.066,-.036),(-.057,-.046),(.057,-.046),(.066,-.036),(.066,.080),(.054,.094),(-.054,.094),(-.066,.080)],[-.023,-.012,-.001,.010,.021],[(-.055,-.032),(.055,-.032)])
    ferraris(200,[(-.066,-.036),(-.055,-.046),(.055,-.046),(.066,-.036),(.066,.079),(.052,.094),(-.052,.094),(-.066,.079)],[-.022,-.007,.008,.023],[(-.055,-.032)])
    ferraris(500,[(-.066,-.035),(-.054,-.046),(.054,-.046),(.066,-.035),(.066,.078),(.051,.094),(-.051,.094),(-.066,.078)],[-.019,0,.019],[(-.055,-.032)])
