"""🌤️ Contoured public sun lounger on bolted steel frames and buried cross footings."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-39-study"

def wave(s,planks,bolts,rust):
    f=Fig("used-sun-lounger-bench","🛋️furniture/used-sun-lounger-bench",s,pen={50:.035,100:.026,200:.019,500:.014}[s])
    for end,x,h,y in [("head",.500,.447,.097),("foot",1.550,.347,.072)]:
        f.slab("cross-footing-"+end,"footing-"+end,[(x-.150,-.485),(x-.135,-.500),(x+.135,-.500),(x+.150,-.485),(x+.150,0),(x-.150,0)],-.400,.400,"cream","concrete-c25",1.82)
        b="leg-"+end
        for k,z in enumerate([-.264,.264]):
            f.stack("welded-plate-"+end+str(k),b,[(0,x,.059,.055,5),(.018,x,.060,.055,5),(.021,x,.055,.051,5)],"burnt-orange-flat","steel-rusted",1.98,zc=z)
            f.stack("square-post-"+end+str(k),b,[(.020,x,.021,.022,5),(y,x,.030,.030,5),(h,x,.030,.030,5)],"teal-flat","steel-coated-weathered",2.05,zc=z)
            if bolts:
                for n,off in enumerate([-.039,.039]):f.orb(f"bolt-{end}-{k}-{n}",b,(x+off,.022,z),(.009,.005,.009),"brown-black","steel-rusted",2.07,steps=8)
        f.path("lower-crossbar-"+end,b,[(x,.122,-.267,.012),(x,.122,.267,.012)],"teal-flat","steel-coated-weathered",2.07,slender=True)
    for k,z in enumerate([-.294,.294]):
        f.slab("back-stringer-"+str(k),"stringer-back",[(.001,.667),(.077,.660),(.298,.535),(.537,.378),(.744,.287),(.878,.254),(.880,.311),(.759,.342),(.560,.433),(.322,.585),(.093,.713),(.004,.725)],z-.006,z+.006,"teal-flat","steel-coated-weathered",2.09)
        f.slab("leg-stringer-"+str(k),"stringer-leg",[(.873,.253),(1.043,.255),(1.338,.278),(1.566,.284),(1.768,.271),(1.989,.228),(1.992,.280),(1.768,.328),(1.571,.348),(1.342,.343),(1.047,.315),(.878,.310)],z-.006,z+.006,"teal-flat","steel-coated-weathered",2.10)
    for i,(x,y,half,slope) in enumerate(planks):
        b="stringer-back" if x<.871 else "stringer-leg"
        l,r=x-half,x+half; yl,yr=y-slope*half,y+slope*half
        f.slab("robinia-lath-"+str(i),b,[(l,yl-.016),(l+.004,yl-.020),(r-.004,yr-.020),(r,yr-.016),(r,yr+.016),(r-.004,yr+.020),(l+.004,yl+.020),(l,yl+.016)],-.350,.350,"mustard-flat" if i%4!=2 else "burnt-orange-flat","robinia-weathered",2.21)
    if rust:
        f.slab("weld-discolouration","leg-head",[(.475,.122),(.506,.117),(.525,.147),(.492,.153)],-.295,-.293,"burnt-orange-flat","steel-rusted",2.23)
    ch=decisions(("Outdoor slatted sun lounger dipping under the hips and rising below the knees.","Öffentliche Lattenliege mit Hüftmulde und Anstieg unter den Knien."),("Two contoured steel stringers bridge separate cross footings.","Zwei geschwungene Stahlwangen überspannen getrennte Querfundamente."),(f"{len(planks)} broad robinia slats follow the seat profile.",f"{len(planks)} breite Robinienlatten folgen der Liegekontur."),("Small longitudinal timber splits are omitted.","Kleine Längsrisse im Holz entfallen."))
    f.write(ch,ch,{"en":"Weathered slatted sun lounger on buried footings.","de":"Verwitterte Lattenliege auf eingelassenen Fundamenten."} if s==50 else None)

if __name__=="__main__":
    wave(50,[(.050,.740,.036,-.17),(.139,.712,.036,-.37),(.225,.676,.036,-.49),(.309,.632,.036,-.62),(.386,.583,.036,-.66),(.460,.531,.036,-.68),(.536,.478,.036,-.65),(.612,.429,.036,-.54),(.692,.394,.036,-.38),(.778,.370,.036,-.20),(.867,.355,.036,-.10),(.955,.351,.036,0),(1.045,.356,.036,.07),(1.137,.362,.036,.09),(1.228,.369,.036,.07),(1.320,.374,.035,.04),(1.412,.377,.035,.03),(1.504,.379,.035,0),(1.596,.376,.035,-.03),(1.687,.371,.035,-.07),(1.779,.362,.036,-.12),(1.870,.350,.036,-.15),(1.962,.332,.037,-.19)],True,True)
    wave(100,[(.059,.738,.043,-.19),(.177,.697,.045,-.42),(.286,.644,.045,-.59),(.392,.578,.045,-.67),(.495,.504,.045,-.65),(.601,.437,.045,-.54),(.714,.387,.046,-.33),(.839,.359,.048,-.13),(.966,.351,.048,0),(1.095,.359,.048,.08),(1.224,.369,.048,.07),(1.352,.375,.047,.03),(1.480,.379,.047,0),(1.607,.375,.047,-.04),(1.735,.368,.047,-.09),(1.860,.350,.047,-.15),(1.953,.334,.046,-.19)],True,False)
    wave(200,[(.074,.731,.059,-.23),(.231,.670,.060,-.49),(.376,.586,.060,-.65),(.516,.490,.060,-.65),(.658,.408,.061,-.45),(.812,.363,.063,-.18),(.978,.353,.066,.01),(1.146,.363,.066,.09),(1.313,.373,.065,.04),(1.480,.378,.065,0),(1.645,.374,.066,-.05),(1.812,.357,.066,-.13),(1.938,.337,.061,-.18)],False,False)
    wave(500,[(.105,.718,.088,-.27),(.325,.621,.087,-.62),(.524,.488,.087,-.65),(.730,.385,.088,-.31),(.951,.353,.091,0),(1.182,.366,.092,.08),(1.413,.377,.092,.02),(1.644,.373,.092,-.05),(1.899,.345,.098,-.16)],False,False)
