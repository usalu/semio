"""🏗 Six-metre rolled joist, with one cropped flange and a pair of riveted angle cleats."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-68-study"
def joist(s,weather,corner,heads):
    f=Fig("reclaimed-steel-i-beam","🧱️components/reclaimed-steel-i-beam",s,pen={50:.0040,100:.0035,200:.0027,500:.0019}[s])
    steel="steel-rusted"
    def plate(tag,b,points,z,w,col,l):f.slab(tag,b,points,z,w,col,steel,l)
    for b,x in [("bearer-a",1.20),("bearer-b",4.70)]:f.slab(b,b,[(x,0),(x+.10,0),(x+.10,.10),(x,.10)],-.30,.30,"mustard-flat","softwood-weathered",1.02)
    plate("heel","beam",[(0,.100),(6,.100),(6,.114),(5.996,.1241),(.004,.1241),(0,.121)],-.053,.053,"burnt-orange-flat",1.1)
    plate("web","beam",[(0,.1241),(6,.1241),(6,.3159),(.010,.3159),(0,.309)],-.00435,.00435,"burnt-orange-flat",1.12)
    plate("crown","beam",[(.010,.3159),(6,.3159),(6,.34),(.010+corner,.34)],-.053,.053,"mustard-flat",1.16)
    for j,z in enumerate([-.01235,.00435]):
        plate("cleat-web-"+str(j),"cleat",[(5.93,.14),(6,.14),(6,.30),(5.93+corner,.30)],z,z+.008,"teal-flat",1.17)
        z0,z1=(-.08435,-.00435) if j==0 else (.00435,.08435)
        plate("cleat-return-"+str(j),"cleat",[(6,.14),(6.008,.14),(6.008,.30),(6,.30)],z0,z1,"teal-flat",1.18)
        if heads:
            for i,y in enumerate([.185,.255]):plate("rivet-"+str(j)+str(i),"cleat",[(5.951,y),(5.958,y-.012),(5.973,y-.012),(5.979,y),(5.973,y+.012),(5.958,y+.012)],-.02335 if j==0 else .01235,-.01235 if j==0 else .02335,"mustard-flat",1.19)
    for i,(x,u,y) in enumerate(weather):
        plate("weather-"+str(i),"beam",[(x,y),(x+.06,y-.012),(u,y+.005),(u-.045,y+.021),(x+.11,y+.014)],.00435,.005,"mustard-flat",1.13)
    ch=decisions(("Rolled joist with slightly cropped crown and a double-angle riveted end connection.","Walzträger mit leicht beschnittenem Obergurt und genietetem Doppelwinkelanschluss."),("Two transverse timber bearers stay on the ground during the lift.","Zwei querliegende Kanthölzer bleiben beim Hub am Boden."),(f"{len(weather)} mill-scale scars interrupt the web.",f"{len(weather)} Walzhautspuren gliedern den Steg."),("Surface pitting is omitted.","Rostnarben entfallen."))
    f.write(ch,ch,{"en":"Reclaimed rolled steel I-beam.","de":"Wiedergewonnener gewalzter Stahlträger."} if s==50 else None)
if __name__=="__main__":
    joist(50,[(.32,.68,.236),(1.4,1.98,.171),(2.14,2.52,.27),(3.3,3.83,.21),(4.87,5.51,.25)],.006,True)
    joist(100,[(.4,.85,.23),(2.22,2.7,.26),(4.76,5.48,.21)],.009,True)
    joist(200,[(1.39,2.06,.20),(4.64,5.44,.24)],.013,True)
    joist(500,[],.019,False)
