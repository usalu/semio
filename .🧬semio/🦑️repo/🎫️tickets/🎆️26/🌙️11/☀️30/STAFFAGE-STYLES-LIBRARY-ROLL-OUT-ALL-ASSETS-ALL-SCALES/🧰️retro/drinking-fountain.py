"""⛲ Cast-iron drinking pedestal, spun basin, arched bubbler and sprung button."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-41-study"

def bubbler(s,ribs,bolts,drops):
    f=Fig("drinking-fountain","🪑️objects/drinking-fountain",s,pen={50:.023,100:.017,200:.013,500:.009}[s])
    f.turned("cast-foot","pedestal",[(0,0),(0,.184),(.009,.199),(.032,.200),(.049,.182),(.062,.156),(.093,.134),(.138,.119),(.279,.112),(.315,.120),(.342,.117),(.360,.101),(.360,0)],"teal-flat","cast-iron",2.01)
    f.turned("fluted-shaft","pedestal",[(.345,0),(.345,.101),(.365,.112),(.389,.110),(.403,.092),(.437,.082),(.626,.082),(.673,.093),(.693,.097),(.706,.099),(.725,.091),(.725,0)],"teal-flat","cast-iron",2.05)
    f.turned("column-capital","pedestal",[(.689,0),(.689,.094),(.700,.102),(.709,.102),(.720,.090),(.748,.093),(.780,.112),(.796,.122),(.811,.121),(.811,0)],"burnt-orange-flat","cast-iron",2.10)
    for k,angle in enumerate(ribs):
        t=math.radians(angle);x,z=.081*math.cos(t),.081*math.sin(t)
        f.path("cast-rib-"+str(k),"pedestal",[(x,.422,z,.004),(x,.454,z,.006),(x,.619,z,.006),(x,.657,z,.004)],"mustard-flat","cast-iron",2.12,slender=True)
    f.slab("access-panel","pedestal",[(-.054,.122),(-.046,.115),(.049,.115),(.056,.123),(.053,.277),(.043,.285),(-.043,.285),(-.054,.275)],-.121,-.106,"burnt-orange-flat","cast-iron",2.13)
    for k,(x,y) in enumerate(bolts):f.orb("door-screw-"+str(k),"pedestal",(x,y,-.122),(.004,.004,.002),"cream","cast-iron",2.14,steps=8)
    f.turned("spun-basin","basin",[(0,0),(0,.030),(.008,.066),(.028,.115),(.056,.161),(.086,.184),(.103,.191),(.105,.185),(.090,.177),(.060,.151),(.039,.110),(.017,.060),(.011,.026),(.011,0)],"mustard-flat","stainless-basin",2.17)
    f.turned("rolled-basin-edge","basin",[(.097,.184),(.098,.196),(.102,.200),(.108,.199),(.109,.192),(.104,.185)],"cream","stainless-basin",2.26)
    f.orb("waste","basin",(0,.805,0),(.027,.004,.027),"brown-black","stainless-basin",2.24,steps=12)
    f.path("bubbler-arch","bubbler",[(-.100,.835,0,.014),(-.100,.911,0,.014),(-.091,.955,0,.014),(-.074,.980,0,.014),(-.051,.986,0,.014),(-.032,.980,0,.014),(-.012,.956,0,.013)],"teal-flat","chrome-brass",2.29,slender=True)
    f.orb("outlet","bubbler",(-.008,.957,0),(.012,.012,.014),"cream","chrome-brass",2.31,steps=8)
    f.run("push-button","button",[(.092,.735,.019,.019,3),(.101,.735,.021,.021,3),(.116,.735,.017,.017,3),(.119,.735,.014,.014,3)],"mustard-flat","chrome-brass",2.27)
    f.path("jet","jet",[(-.001,.952,0,.004),(.018,.931,0,.005),(.037,.888,0,.005),(.050,.840,0,.004),(.054,.800,0,.003)],"teal-flat","water",2.27,slender=True)
    for k,(x,z) in enumerate(drops):f.orb("water-drop-"+str(k),"jet",(x,.803,z),(.004,.005,.004),"teal-flat","water",2.28,steps=8)
    for shape in f.views["plan"]:
        if shape["id"]=="spun-basin":shape["z"]=2.265
        if shape["id"]=="waste":shape["z"]=2.266
    ch=decisions(("Cast-iron drinking fountain with a shallow spun basin, arched bubbler and side button.","Gusseiserner Trinkbrunnen mit flacher Schale, gebogenem Auslauf und Seitentaste."),("The ribbed pedestal and stepped base support a pale rim and free water stream.","Gerippte Säule und gestufter Sockel tragen hellen Rand und freien Wasserstrahl."),(f"{len(ribs)} raised shaft ribs.",f"{len(ribs)} erhabene Schaftrippen."),("Small casting pits are omitted.","Kleine Gussporen entfallen."))
    f.write(ch,ch,{"en":"Push-button pedestal drinking fountain.","de":"Säulentrinkbrunnen mit Drucktaste."} if s==50 else None)

if __name__=="__main__":
    bubbler(50,[15,60,105,150,195,240,285,330],[(-.043,.131),(.043,.131),(-.043,.267),(.043,.267)],[(.063,-.014),(.045,.018)])
    bubbler(100,[15,75,135,195,255,315],[(-.043,.131),(.043,.267)],[(.060,-.012)])
    bubbler(200,[15,105,195,285],[],[])
    bubbler(500,[],[],[])
