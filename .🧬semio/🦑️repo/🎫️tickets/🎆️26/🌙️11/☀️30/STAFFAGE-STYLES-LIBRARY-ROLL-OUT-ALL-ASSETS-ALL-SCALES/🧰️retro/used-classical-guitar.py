"""🎸 Student classical guitar on its stand, beside a gig bag and folding footstool."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-45-study"
def guitar(s,curve,frets,strings,pocket):
    f=Fig("used-classical-guitar","🪑️objects/used-classical-guitar",s,pen={50:.010,100:.008,200:.006,500:.004}[s])
    def symmetric(edge):return [(u,-w) for u,w in edge]+[(u,w) for u,w in reversed(edge)]
    def plate(tag,profile,v0,v1,c,m,order):
        f.board(tag,"guitar",profile,v0,v1,c,m,order)
    def rect(tag,u0,u1,w0,w1,v0,v1,c,m,order):
        plate(tag,[(u0,w0),(u1,w0),(u1,w1),(u0,w1)],v0,v1,c,m,order)
    case=symmetric([(0,.087),(.048,.167),(.14,.203),(.21,.205),(.34,.144),(.45,.159),(.54,.099),(.61,.049),(.94,.052),(1.05,.038)])
    f.board("bag-base","bag",case,-.020,-.008,"burnt-orange-flat","padded-nylon",1.01)
    for i,((a,b),(c,d)) in enumerate(zip(case,case[1:]+case[:1])):
        wall=[(a,b),(c,d),(.52+(c-.52)*.985,d*.967),(.52+(a-.52)*.985,b*.967)]
        f.board("bag-side-"+str(i),"bag",wall,-.136,-.020,"burnt-orange-flat","padded-nylon",1.04)
    f.board("gusset-cover","bag-lid",[(1.05-u,w) for u,w in case],-.012,0,"teal-flat","padded-nylon",1.08)
    if pocket:
        f.stack("accessory-pocket","bag-lid",[(.146,-.638,.142,.133,5),(.163,-.638,.128,.126,5)],"mustard-flat","padded-nylon",1.10)
    body=symmetric(curve)
    plate("rosewood-shell",body,-.040,.049,"burnt-orange-flat","rosewood-laminate",1.32)
    plate("spruce-top",body,-.049,-.040,"mustard-flat","spruce-top",1.36)
    plate("cedar-neck",[(.443,-.039),(.535,-.032),(.825,-.026),(.825,.026),(.535,.032),(.443,.039)],-.034,.019,"burnt-orange-flat","cedar-neck",1.39)
    plate("fretboard",[(.389,-.031),(.825,-.026),(.825,.026),(.389,.031)],-.054,-.043,"brown-black","rosewood",1.46)
    head=[(.815,-.027),(.868,-.036),(.966,-.036),(.994,-.021),(.987,0),(.994,.021),(.966,.036),(.868,.036),(.815,.027)]
    plate("slotted-head",head,-.014,.016,"burnt-orange-flat","cedar-neck",1.40)
    for j,w in enumerate([-.018,.018]):
        rect("head-slot-"+str(j),.870,.961,w-.007,w+.007,-.016,-.014,"brown-black","rosewood",1.42)
        for k,u in enumerate([.877,.912,.947]):
            rect(f"roller-{j}-{k}",u,u+.006,w-.012,w+.012,-.018,-.015,"cream","tuner-plastic",1.43)
            rect(f"tuner-{j}-{k}",u-.005,u+.009,w*2.7-.006,w*2.7+.006,-.005,.004,"cream","tuner-plastic",1.44)
    def disc(tag,r,c,depth):
        plate(tag,[(.330+r*math.cos(i*math.tau/24),r*math.sin(i*math.tau/24)) for i in range(24)],depth-.001,depth,c,"rosewood",1.42 if tag=="rosette" else 1.44)
    disc("rosette",.061,"burnt-orange-flat",-.050)
    disc("soundhole",.044,"brown-black",-.052)
    rect("bridge",.147,.169,-.092,.092,-.058,-.048,"brown-black","rosewood",1.48)
    rect("saddle",.153,.157,-.036,.036,-.062,-.058,"cream","bone",1.50)
    for i in frets:
        u=.808-.650*(1-2**(-i/12))
        rect("fret-"+str(i),u,u+.0015,-.029,.029,-.055,-.054,"cream","nickel-silver",1.48)
    for j,w in enumerate(strings):
        rect("nylon-string-"+str(j),.155,.814,w-.0006,w+.0006,-.062,-.060,"cream","nylon-string",1.51)
    for j,z in enumerate([-.14,.14]):
        f.path("front-stand-"+str(j),"stand",[(-.091,.008,z,.008),(-.178,.490,z,.008)],"teal-flat","steel-powder",1.17)
        f.path("rear-stand-"+str(j),"stand-rear",[(-.420,.008,z*.87,.008),(-.178,.490,z*.87,.008)],"teal-flat","steel-powder",1.16)
        f.path("padded-cradle-"+str(j),"stand",[(-.112,.124,z,.012),(-.060,.064,z,.014),(.021,.071,z,.014),(.035,.099,z,.012)],"brown-black","pe-foam",1.29)
    f.path("stand-brace","stand",[(-.142,.265,-.14,.009),(-.142,.265,.14,.009)],"teal-flat","steel-powder",1.18)
    f.stack("footstool-top","footstool",[(.1355,.255,.135,.048,16),(.15,.255,.129,.045,12)],"mustard-flat","rubber",1.24,zc=.296)
    for j,z in enumerate([.260,.332]):
        for tag,x0,x1 in [("front",.400,.162),("rear",.100,.370)]:
            f.path(f"stool-{tag}-{j}","footstool-"+tag+"-leg",[(x0,.008,z,.008),(x1,.140,z,.007)],"brown-black","steel-black",1.20)
    ch=decisions(("Six-string classical guitar on a folding stand with a gig bag and footstool.","Sechssaitige Konzertgitarre auf einem Klappständer mit Gigbag und Fußbank."),("Gold spruce face, dark rosette and slotted headstock distinguish the instrument from its teal case.","Goldene Fichtendecke, dunkle Rosette und Schlitzkopf heben das Instrument von der petrolfarbenen Tasche ab."),(f"{len(frets)} separate frets are drawn.",f"{len(frets)} Bünde sind einzeln gezeichnet."),("Hairline lacquer cracks are omitted.","Haarfeine Lackrisse entfallen."))
    f.write(ch,ch,{"en":"Second-hand student classical guitar.","de":"Gebrauchte Schülerkonzertgitarre."} if s==50 else None)
if __name__=="__main__":
    guitar(50,[(0,.045),(.017,.107),(.054,.153),(.108,.177),(.161,.183),(.209,.171),(.260,.136),(.293,.121),(.323,.124),(.363,.141),(.403,.144),(.447,.12),(.478,.064),(.486,.029)],range(1,20),[-.026,-.016,-.005,.005,.016,.026],True)
    guitar(100,[(0,.045),(.025,.123),(.083,.173),(.16,.183),(.22,.164),(.29,.122),(.33,.125),(.39,.144),(.44,.126),(.486,.029)],range(1,16),[-.026,-.016,-.005,.005,.016,.026],True)
    guitar(200,[(0,.045),(.044,.144),(.14,.183),(.22,.164),(.29,.122),(.395,.144),(.445,.119),(.486,.029)],range(1,16,2),[-.022,0,.022],True)
    guitar(500,[(0,.045),(.06,.158),(.16,.183),(.29,.122),(.39,.144),(.445,.119),(.486,.029)],range(2,15,4),[-.018,.018],False)
