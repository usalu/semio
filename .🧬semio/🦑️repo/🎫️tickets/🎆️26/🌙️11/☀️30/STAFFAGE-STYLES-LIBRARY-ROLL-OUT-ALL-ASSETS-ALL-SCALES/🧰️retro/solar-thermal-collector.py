"""☀️ Tilted flat-plate solar collector with triangular stands and copper headers."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-78-study"
def collector(s,risers,braces):
    f=Fig("solar-thermal-collector","🏗️machinery/solar-thermal-collector",s,pen=.0013)
    def plate(t,b,xy,z,w,c,m,l):f.slab(t,b,xy,z,w,c,m,l)
    for k,z in enumerate([-.45,.425]):
        plate("foot-rail-"+str(k),"stand",[(-.75,0),(.75,0),(.75,.025),(-.75,.025)],z,z+.025,"teal-flat","galvanised-steel",1.01)
        plate("tall-leg-"+str(k),"stand",[(-.566,.018),(-.540,.018),(-.540,1.112),(-.566,1.125)],z,z+.025,"mustard-flat","galvanised-steel",1.05)
        plate("short-leg-"+str(k),"stand",[(.483,.018),(.509,.018),(.509,.368),(.483,.386)],z,z+.025,"mustard-flat","galvanised-steel",1.05)
        plate("support-rail-"+str(k),"stand",[(-.62,1.142),(.62,.27),(.62,.303),(-.62,1.175)],z,z+.025,"burnt-orange-flat","galvanised-steel",1.06)
    if braces:
        for i,sign in enumerate([-1,1]):f.path("diagonal-"+str(i),"stand",[(-.553,.19,sign*.43,.012),(-.553,1.01,-sign*.43,.012)],"burnt-orange-flat","galvanised-steel",1.07)
    outline=[(-.847,1.33),(.795,.181),(.847,.257),(-.792,1.409)]
    plate("insulated-tray","housing",outline,-.497,.497,"burnt-orange-flat","anodised-aluminium",1.12)
    plate("glass","glass",[(-.790,1.402),(.842,.259),(.844,.264),(-.788,1.407)],-.491,.491,"teal-flat","solar-glass",1.22)
    for j,z in enumerate(risers):
        f.path("collector-channel-"+str(j),"absorber",[(-.75,1.378,z,.004),(.796,.296,z,.004)],"mustard-flat","selective-absorber",1.23)
    for j,z in enumerate([-.50,.485]):plate("side-moulding-"+str(j),"housing",outline,z,z+.015,"mustard-flat","anodised-aluminium",1.25)
    for j,(x,y) in enumerate([(-.774,1.354),(.791,.259)]):f.path("header-"+str(j),"headers",[(x,y,-.50,.014),(x,y,.50,.014)],"burnt-orange-flat","copper",1.11)
    ch=decisions(("Inclined glazed collector above mismatched front and rear posts.","Geneigter verglaster Kollektor auf unterschiedlich hohen Stützen."),("Copper headers cross the tray at its upper and lower edges.","Kupfersammler queren die Wanne oben und unten."),(f"{len(risers)} absorber channels.",f"{len(risers)} Absorberkanäle."),("Foot bolts are omitted.","Fußschrauben entfallen."))
    f.write(ch,ch,{"en":"Solar thermal collector.","de":"Solarthermischer Kollektor."} if s==50 else None)
if __name__=="__main__":
    collector(50,[-.39,-.26,-.13,0,.13,.26,.39],True)
    collector(100,[-.38,-.19,0,.19,.38],True)
    collector(200,[-.36,0,.36],True)
    collector(500,[-.24,.24],False)
