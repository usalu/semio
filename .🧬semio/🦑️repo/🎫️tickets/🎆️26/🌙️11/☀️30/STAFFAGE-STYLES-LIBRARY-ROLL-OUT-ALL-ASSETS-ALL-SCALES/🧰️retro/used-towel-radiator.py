"""♨ Eighteen chrome towel rails in three spaced groups leaning against a timber-lined A-frame."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-73-study"
def ladder(s,radius,mounts,shine):
    f=Fig("used-towel-radiator","🧱️components/used-towel-radiator",s,pen={50:.0036,100:.0031,200:.0025,500:.0018}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for i,z in enumerate([-.42,.38]):
        box("trestle-foot-"+str(i),"rack",-.45,.45,0,.04,z,z+.04,"burnt-orange-flat","painted-steel",1.01)
        for j,sign in enumerate([-1,1]):
            f.slab("rack-leg-"+str(i)+str(j),"rack",[(sign*.196,.04),(sign*.236,.04),(sign*.020,1.26),(-sign*.020,1.26)],z,z+.04,"teal-flat","painted-steel",1.03)
    box("ridge","rack",-.02,.02,1.26,1.30,-.42,.42,"teal-flat","painted-steel",1.04)
    for j,x in enumerate([-.098,.058]):box("transverse-rest-"+str(j),"rack",x,x+.04,.78,.82,-.38,.38,"mustard-flat","softwood",1.05)
    for j,x in enumerate([-.267,.207]):box("sill-"+str(j),"rack",x,x+.06,.04,.185,-.18,.18,"mustard-flat","softwood",1.05)
    for j,z in enumerate([-.2325,.2325]):
        f.path("upright-"+str(j),"radiator",[(.246,.151,z,.0175),(.039,1.324,z,.0175)],"teal-flat","chrome-steel",1.12,n=4)
        f.path("blind-cap-"+str(j),"radiator",[(.039,1.318,z,.016),(.037,1.334,z,.014)],"mustard-flat","chrome-brass",1.15)
    for g in range(3):
        for j in range(6):
            i=g*6+j;y=.2108+g*.39885+j*.05416;x=.23554-(y-.2108)*.176327
            f.path("ladder-rail-"+str(i),"rails",[(x,y,-.2325,radius),(x,y,.2325,radius)],"mustard-flat" if i in shine else "teal-flat","chrome-steel",1.14)
    for j,y in enumerate(mounts):
        x=.23554-(y-.2108)*.176327
        for k,z in enumerate([-.2325,.2325]):
            f.path("wall-pin-"+str(j)+str(k),"radiator",[(x-.068,y-.012,z,.012),(x,y,z,.014)],"mustard-flat","chrome-brass",1.09)
            f.run("rosette-"+str(j)+str(k),"radiator",[(x-.073,y-.013,.025,.025,2),(x-.065,y-.013,.025,.025,2)],"mustard-flat","chrome-brass",1.10,zc=z)
    f.path("angle-valve","radiator",[(.253,.138,.2325,.014),(.255,.103,.2325,.014),(.255,.102,.277,.014)],"burnt-orange-flat","chrome-brass",1.16)
    ch=decisions(("Eighteen chrome rails in three groups span two leaning D-section uprights.","Achtzehn Chromrohre in drei Gruppen überspannen zwei schräg gelagerte D-Profile."),("The old brackets and capped angle valve travel with the radiator when it clears the A-frame.","Alte Halter und verschlossenes Eckventil folgen dem Heizkörper beim Abheben vom A-Bock."),(f"{len(shine)} rails have a contrasting chrome highlight.",f"{len(shine)} Rohre tragen einen abgesetzten Chromreflex."),("Thread detail is omitted.","Gewindedetails entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Used chrome towel radiator.","de":"Gebrauchter verchromter Handtuchheizkörper."} if s==50 else None)
if __name__=="__main__":
    ladder(50,.011,[.38,1.19],[2,8,14])
    ladder(100,.0112,[.38,1.19],[5,11,17])
    ladder(200,.0114,[1.19],[5,11])
    ladder(500,.0115,[],[11])
