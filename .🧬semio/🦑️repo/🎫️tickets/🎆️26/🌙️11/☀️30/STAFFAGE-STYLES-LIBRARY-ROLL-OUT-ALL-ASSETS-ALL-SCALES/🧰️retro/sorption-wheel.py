"""🌀 Rotary desiccant wheel with sector matrix, stationary divider and belt guard."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-78-study"
def wheel(s,n,sectors,spokes):
    f=Fig("sorption-wheel","🏗️machinery/sorption-wheel",s,pen=.0007)
    def plate(t,b,xy,z,w,c,m,l):f.slab(t,b,xy,z,w,c,m,l)
    def annulus(t,b,r0,r1,z,w,c,m,l):
        sections=[]
        for i in range(n+1):
            a=i*2*math.pi/n;dx=math.cos(a);dy=math.sin(a);r=(r0+r1)/2
            sections.append(f.section(b,(r*dx,.31+r*dy,(z+w)/2),(r1-r0)/2,(w-z)/2,4,(dx,dy,0),(0,0,1)))
        f._loft(t,b,sections,c,m,l,"body",kit.VIEWS,True,{})
    annulus("casing-band","casing",.290,.310,-.11,.11,"teal-flat","galvanised-steel",1.14)
    disc=[(.283*math.cos(2*math.pi*i/n),.31+.283*math.sin(2*math.pi*i/n)) for i in range(n)]
    plate("adsorption-matrix","rotor",disc,-.100,.100,"mustard-flat","silica-gel",1.05)
    for k in range(sectors):
        a=k*2*math.pi/sectors
        sect=[(.044*math.cos(a),.31+.044*math.sin(a))]
        for j in range(5):
            th=a+.45*math.pi/sectors*j/4
            sect.append((.28*math.cos(th),.31+.28*math.sin(th)))
        sect.append((.044*math.cos(th),.31+.044*math.sin(th)))
        plate("matrix-sector-"+str(k),"rotor",sect,-.101,.101,"burnt-orange-flat","silica-gel",1.07)
    for k in range(spokes):
        a=2*math.pi*k/spokes
        for j,z in enumerate([-.104,.104]):f.path(f"spoke-{k}-{j}","rotor",[(0,.31,z,.004),(.284*math.cos(a),.31+.284*math.sin(a),z,.004)],"cream","galvanised-steel",1.09)
    f.path("axle","rotor",[(0,.31,-.11,.044),(0,.31,.11,.044)],"teal-flat","painted-steel",1.13)
    for j,z in enumerate([-.109,.101]):plate("divider-"+str(j),"seal",[(-.019,.02),(.019,.02),(.019,.60),(-.019,.60)],z,z+.008,"teal-flat","galvanised-steel",1.15)
    for j,x in enumerate([-.17,.08]):plate("mounting-foot-"+str(j),"casing",[(x,0),(x+.09,0),(x+.09,.009),(x,.009)],-.09,.09,"burnt-orange-flat","galvanised-steel",1.16)
    plate("drive-guard","casing",[(.08,.008),(.293,.008),(.302,.046),(.287,.22),(.27,.235),(.25,.155)],.014,.078,"burnt-orange-flat","painted-steel",1.18)
    f.path("motor","casing",[(.255,.043,-.080,.035),(.255,.043,-.024,.035)],"teal-flat","painted-steel",1.19)
    for shape in f.views["elevation"]:
        if shape["id"]=="casing-band":shape["z"]=1.03
    ch=decisions(("Circular desiccant matrix with two stationary face seals.","Runde Sorptionsmatrix mit zwei feststehenden Flächendichtungen."),("Contrasting sectors turn behind the divider beam.","Farbige Sektoren drehen sich hinter dem Trennsteg."),(f"{sectors} colored sectors.",f"{sectors} farbige Sektoren."),("Honeycomb cells are omitted.","Einzelne Wabenzellen entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Rotary sorption wheel.","de":"Sorptionsrad."} if s==50 else None)
if __name__=="__main__":
    wheel(50,40,12,8)
    wheel(100,32,8,6)
    wheel(200,24,6,4)
    wheel(500,20,4,3)
