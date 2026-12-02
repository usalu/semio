"""🍲 Open stainless saucepan with paired wire ears, rolled lip and boiling water."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-41-study"

def saucepan(s,bubbles,studs,band):
    f=Fig("cooking-pot","🪑️objects/cooking-pot",s,pen={50:.0040,100:.0031,200:.0023,500:.0016}[s])
    f.turned("drawn-steel-shell","pot",[(0,0),(0,.073),(.003,.078),(.008,.080),(.013,.081),(.095,.081),(.095,.078),(.014,.078),(.009,.076),(.006,.072),(.006,0)],"burnt-orange-flat","stainless",2.01)
    f.turned("rolled-lip","pot",[(.094,.079),(.095,.083),(.097,.086),(.100,.086),(.100,.082),(.098,.079)],"mustard-flat","stainless",2.26)
    f.turned("water-fill","water",[(.002,0),(.002,.073),(.008,.074),(.046,.074),(.046,0)],"teal-flat","water",2.08)
    f.turned("water-surface","surface",[(-.005,0),(-.005,.074),(-.003,.075),(0,.074),(.001,.070),(.001,0)],"teal-flat","water",2.12)
    for k,(x,z,r) in enumerate(bubbles):
        f.orb("boil-bubble-"+str(k),"bubbles",(x,.054,z),(r,.70*r,r),"cream","water",2.15,steps=8)
    for tag,sign in [("left",-1),("right",1)]:
        f.path("ear-"+tag,"handles",[(sign*x,y,z,.0030) for x,y,z in [(.080,.080,-.020),(.092,.083,-.022),(.110,.086,-.022),(.119,.086,-.017),(.122,.086,-.009),(.122,.086,.009),(.119,.086,.017),(.110,.086,.022),(.092,.083,.022),(.080,.080,.020)]],"mustard-flat","stainless",2.24,slender=True)
        for k,z in enumerate(studs):
            f.orb("rivet-"+tag+str(k),"handles",(sign*.080,.073,z),(.003,.004,.004),"cream","stainless",2.29,steps=8)
    if band:f.turned("base-band","pot",[(.008,.079),(.009,.081),(.013,.0813),(.013,.079)],"mustard-flat","stainless",2.18)
    for view in ["elevation","front"]:
        for shape in f.views[view]:
            if shape["id"]=="drawn-steel-shell":shape["z"]=2.17
    for shape in f.views["plan"]:
        if shape["id"]=="water-surface":shape["z"]=2.28
        if shape["id"].startswith("boil-bubble-"):shape["z"]=2.31
    ch=decisions(("Open cooking pot with two projecting ears and a rolled pouring lip.","Offener Kochtopf mit zwei abstehenden Griffbügeln und eingerolltem Schüttrand."),("The visible teal water and the bubbles move independently of the steel shell.","Die sichtbare petrolfarbene Wasserfläche und die Blasen bewegen sich unabhängig vom Stahlkörper."),(f"{len(bubbles)} bubbles break the surface.",f"{len(bubbles)} Blasen durchbrechen die Oberfläche."),("Individual surface scratches are omitted.","Einzelne Oberflächenkratzer entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Open cooking pot with a visible boiling surface.","de":"Offener Kochtopf mit sichtbarer siedender Wasserfläche."} if s==50 else None)

if __name__=="__main__":
    saucepan(50,[(-.031,.020,.006),(.016,-.026,.005),(.044,.014,.004),(-.004,.045,.003),(-.049,-.021,.003),(.008,.005,.004)],[-.020,.020],True)
    saucepan(100,[(-.030,.020,.006),(.018,-.024,.005),(.039,.017,.004),(-.004,.042,.004)],[-.020,.020],True)
    saucepan(200,[(-.027,.023,.007),(.022,-.021,.006)],[],False)
    saucepan(500,[(-.021,.016,.008)],[],False)
