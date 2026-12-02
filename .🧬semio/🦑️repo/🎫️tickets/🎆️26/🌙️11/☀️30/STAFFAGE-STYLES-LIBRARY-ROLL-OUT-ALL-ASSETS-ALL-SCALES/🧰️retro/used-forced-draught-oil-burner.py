"""📦 Removed heating-boiler oil burner in an open pine crate with two severed hose tails."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-72-study"
def crated(s,slats,flutes,label):
    f=Fig("used-forced-draught-oil-burner","🧱️components/used-forced-draught-oil-burner",s,pen={50:.003,100:.0027,200:.0021,500:.0016}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for i,z in enumerate([-.21,.135]):box("skid-"+str(i),"crate",0,.62,0,.045,z,z+.075,"burnt-orange-flat","pine",1.01)
    for j in range(slats):
        z=-.21+j*.42/slats;box("floor-"+str(j),"crate",0,.62,.045,.063,z,z+.42/slats-.002,"mustard-flat","pine",1.02)
    for j,z in enumerate([-.21,.192]):
        box("crate-side-"+str(j),"crate",0,.62,.045,.175,z,z+.018,"mustard-flat","pine",1.20 if j else 1.03)
    for j,x in enumerate([0,.602]):box("crate-end-"+str(j),"crate",x,x+.018,.045,.175,-.192,.192,"burnt-orange-flat","pine",1.19 if j else 1.04)
    f.slab("blower-casting","burner",[(.09,.135),(.106,.092),(.149,.063),(.245,.063),(.288,.098),(.325,.157),(.325,.233),(.275,.246),(.23,.291),(.174,.303),(.122,.28),(.09,.236)],-.096,.097,"burnt-orange-flat","housing-alu",1.11)
    f.path("drive-motor","burner",[(.16,.173,.097,.055),(.16,.173,.182,.052)],"teal-flat","motor-steel",1.12)
    box("oil-pump","burner",.125,.195,.118,.208,-.152,-.096,"teal-flat","pump-alu",1.12)
    box("controller","burner",.095,.215,.303,.358,-.065,.065,"teal-flat","polyamide",1.15)
    box("reset","burner",.129,.15,.358,.366,-.022,.001,"mustard-flat","polyamide",1.16)
    box("air-shutter","air-damper",.075,.09,.143,.233,-.055,.055,"mustard-flat","housing-alu",1.14)
    for j,y in enumerate(flutes):box("vent-"+str(j),"air-damper",.074,.076,y,y+.003,-.047,.047,"teal-flat","housing-alu",1.15)
    for tag,x,u,r,c,m in [("collar",.321,.35,.056,"teal-flat","flange-steel"),("flange",.352,.360,.085,"mustard-flat","flange-steel"),("burner-tube",.36,.470,.0445,"cream","stainless-tube"),("sooted-tip",.47,.498,.044,"teal-flat","head-steel")]:
        f.run(tag,"burner",[(x,.193,r,r,2),(u,.193,r,r,2)],c,m,1.14)
    for j,z in enumerate([-.115,-.137]):
        f.path("cut-hose-"+str(j),"hoses",[(.16,.108,z,.008),(.22,.085,z-.006,.008),(.35,.076,z,.008),(.50,.084,z+.006,.008)],"teal-flat","braided-hose",1.09)
        f.run("cap-"+str(j),"hoses",[(.496,.084,.010,.010,4),(.512,.084,.010,.010,4)],"mustard-flat","brass",1.10,zc=z+.006)
    if label:box("plate","burner",.14,.20,.205,.226,-.098,-.095,"cream","housing-alu",1.14)
    for shape in f.views["plan"]:
        if shape["id"].startswith("crate-"):shape["z"]=1.24
    ch=decisions(("The removed boiler burner sits in a low open timber crate with two capped hose tails.","Der ausgebaute Kesselbrenner liegt mit zwei verschlossenen Schlauchenden in einer niedrigen offenen Holzkiste."),("The fan casting, motor, control box and soot-darkened end remain visually distinct.","Gebläseguss, Motor, Steuerkasten und rußdunkles Ende bleiben getrennt erkennbar."),(f"{len(flutes)} visible air shutter marks.",f"{len(flutes)} sichtbare Markierungen an der Luftklappe."),("Small cable labels are omitted.","Kleine Kabelschilder entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Used boiler oil burner in an open crate.","de":"Gebrauchter Kesselölbrenner in offener Holzkiste."} if s==50 else None)
if __name__=="__main__":
    crated(50,6,[.160,.177,.194,.211],True)
    crated(100,5,[.164,.185,.207],True)
    crated(200,4,[.177,.204],False)
    crated(500,3,[],False)
