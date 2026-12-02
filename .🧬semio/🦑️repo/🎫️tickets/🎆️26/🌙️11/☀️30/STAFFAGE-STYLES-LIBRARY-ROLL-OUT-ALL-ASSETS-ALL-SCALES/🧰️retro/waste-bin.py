"""🗑️ Tapered public bin on a plinth with a separate oval hinged cap."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-52-study"
def bin_model(s,wall,lidEdge,ribs,feet):
    f=Fig("waste-bin","🪑️objects/waste-bin",s,pen={50:.010,100:.008,200:.006,500:.004}[s])
    def symmetric(edge):return [(x,-z) for x,z in edge]+[(x,z) for x,z in reversed(edge)]
    f.board("base-plinth","base-plate",[(0,-.191),(.009,-.20),(.391,-.20),(.40,-.191),(.40,.191),(.391,.20),(.009,.20),(0,.191)],-.017 if feet else -.025,0,"brown-black","hdpe-plastic",1.01)
    if feet:
        for i,(x,z) in enumerate([(0,-.20),(.35,-.20),(0,.15),(.35,.15)]):
            f.board("pad-"+str(i),"base-plate",[(x,z),(x+.05,z),(x+.05,z+.05),(x,z+.05)],-.025,-.0165,"brown-black","hdpe-plastic",1.02)
    f.turned("bottom","body",[(.025,0),(.025,.183),(.037,.193),(.041,0)],"burnt-orange-flat","hdpe-plastic",1.06)
    f.turned("tapered-shell","body",wall,"teal-flat","hdpe-plastic",1.08)
    for i,(h,r) in enumerate(ribs):
        f.turned("moulded-rib-"+str(i),"body",[(h,r-.008),(h,r),(h+.006,r+.002),(h+.016,r),(h+.018,r-.007)],"mustard-flat","hdpe-plastic",1.10)
    f.turned("liner-cuff","body",[(.939,.236),(.941,.246),(.945,.251),(.952,.250),(.957,.240),(.955,.234)],"brown-black","ldpe-film",1.12)
    f.turned("rim-seat","body",[(.950,.234),(.952,.245),(.977,.245),(.980,.239),(.978,.230)],"teal-flat","hdpe-plastic",1.14)
    edge=symmetric(lidEdge)
    f.board("cap-skirt","lid",edge,0,.020,"burnt-orange-flat","hdpe-plastic",1.16)
    f.board("crowned-cap","lid",[(.265+(x-.265)*.969,z*.966) for x,z in edge],.018,.038,"mustard-flat","hdpe-plastic",1.18)
    f.path("hinge-pin","lid",[(-.255,.980,-.212,.008),(-.255,.980,.212,.008)],"brown-black","hdpe-plastic",1.21)
    f.path("grip","lid",[(.145,1.016,-.046,.005),(.151,1.027,-.040,.006),(.207,1.027,.039,.006),(.215,1.016,.046,.005)],"burnt-orange-flat","hdpe-plastic",1.24)
    ch=decisions(("Tapered pedestal bin with a hinged cap and liner collar.","Konischer Sockelbehälter mit Klappdeckel und Sackrand."),("The moulded cap lifts clear of the dark liner.","Der geformte Deckel hebt sich über den dunklen Sackrand."),(f"{len(ribs)} raised bands on the body.",f"{len(ribs)} erhabene Bänder am Behälter."),("Individual mould parting lines are omitted.","Einzelne Formtrennlinien entfallen."))
    f.write(ch,ch,{"en":"Lidded pedestal litter bin.","de":"Abfallbehälter mit Sockel und Klappdeckel."} if s==50 else None)
if __name__=="__main__":
    bin_model(50,[(.025,.185),(.041,.194),(.123,.202),(.295,.214),(.672,.232),(.905,.246),(.952,.248),(.952,.239),(.899,.237),(.668,.223),(.292,.205),(.043,.185)],[(.014,.038),(.034,.112),(.079,.174),(.147,.219),(.222,.242),(.304,.242),(.385,.221),(.455,.174),(.503,.106),(.520,.030)],[(.150,.207),(.473,.222),(.802,.239)],True)
    bin_model(100,[(.025,.185),(.043,.195),(.295,.214),(.673,.233),(.952,.248),(.952,.239),(.670,.224),(.293,.205),(.043,.185)],[(.014,.040),(.048,.139),(.126,.207),(.222,.242),(.308,.241),(.406,.21),(.479,.147),(.520,.035)],[(.150,.207),(.473,.222),(.802,.239)],True)
    bin_model(200,[(.025,.185),(.047,.196),(.412,.220),(.952,.248),(.952,.238),(.414,.210),(.045,.185)],[(.014,.040),(.063,.156),(.162,.227),(.257,.242),(.361,.232),(.463,.165),(.520,.036)],[(.150,.207),(.802,.239)],False)
    bin_model(500,[(.025,.185),(.050,.196),(.952,.248),(.952,.237),(.047,.184)],[(.014,.047),(.085,.18),(.197,.238),(.313,.242),(.436,.191),(.520,.042)],[(.802,.239)],False)
