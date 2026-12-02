"""🐚 Vertical hermetic scroll compressor with a welded dome, side sight glass and two copper tubes."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-77-study"
def compressor(s,steps,turns,ribs):
    f=Fig("scroll-compressor","🏗️machinery/scroll-compressor",s,pen=.00048)
    def box(t,b,x,u,y,v,z,w,c,m,l):f.slab(t,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    def can(t,b,yr,c,m,l):f.stack(t,b,[(y,0,r,r,2) for y,r in yr],c,m,l)
    for k,(x,z) in enumerate([(-.096,-.096),(-.096,.096),(.096,-.096),(.096,.096)]):
        f.path("mount-"+str(k),"shell",[(x,0,z,.019),(x,.034,z,.019)],"teal-flat","epdm-rubber",1.01)
    f.board("base","shell",[(-.116,-.103),(-.103,-.116),(.103,-.116),(.116,-.103),(.116,.103),(.103,.116),(-.103,.116),(-.116,.103)],.022,.03,"burnt-orange-flat","steel-shell",1.02)
    can("shell","shell",[(.0295,.083),(.034,.098),(.048,.112),(.072,.1205),(.308,.1205),(.317,.117)],"mustard-flat","steel-shell",1.09)
    can("weld-seam","shell",[(.306,.1205),(.309,.1245),(.3175,.1245),(.321,.119)],"burnt-orange-flat","steel-shell",1.13)
    can("pressed-dome","dome",[(.3175,.1245),(.332,.122),(.355,.109),(.377,.078),(.389,.041),(.392,.018)],"teal-flat","steel-shell",1.15)
    f.path("discharge","dome",[(0,.39,0,.013),(0,.400,0,.013),(0,.401,0,.00635),(0,.43,0,.00635)],"burnt-orange-flat","copper",1.16)
    f.path("suction","shell",[(-.116,.18,0,.016),(-.129,.18,0,.016),(-.13,.18,0,.0111),(-.185,.18,0,.0111)],"burnt-orange-flat","copper",1.11)
    box("terminal","terminal",.112,.160,.220,.298,-.036,.036,"teal-flat","pa-plastic",1.16)
    f.path("cable-gland","terminal",[(.138,.22,0,.0095),(.138,.204,0,.0095)],"burnt-orange-flat","pa-plastic",1.16)
    f.path("window-bezel","shell",[(0,.26,-.109,.047),(0,.26,-.133,.047)],"burnt-orange-flat","cast-aluminium",1.18)
    f.path("sight-glass","shell",[(0,.26,-.133,.040),(0,.26,-.1365,.040)],"teal-flat","borosilicate-glass",1.19)
    for k in range(ribs):
        a=k*2*math.pi/ribs
        f.path("bezel-stud-"+str(k),"shell",[(.043*math.cos(a),.26+.043*math.sin(a),-.132,.003),(.043*math.cos(a),.26+.043*math.sin(a),-.144,.003)],"cream","cast-aluminium",1.20)
    f.turned("rotor","crank",[(0,0),(0,.041),(.106,.041),(.106,.012),(.181,.012),(.181,0)],"teal-flat","electrical-steel",1.04)
    f.turned("orbiting-plate","orbiter",[(0,0),(0,.068),(.009,.068),(.009,0)],"burnt-orange-flat","cast-aluminium",1.05)
    for k,b in enumerate(["dome","orbiter"]):
        p=[]
        for i in range(steps+1):
            t=i/steps;r=.009+.050*t;a=2*math.pi*turns*t+k*math.pi
            p.append((r*math.cos(a),.263,r*math.sin(a),.0035))
        f.path("scroll-wrap-"+str(k),b,p,"cream" if k else "burnt-orange-flat","cast-aluminium",1.06)
    for shape in f.views["plan"]:
        if shape["id"]=="weld-seam":shape["z"]=1.12
        if shape["id"] in ["pressed-dome","discharge"]:shape["z"]+=.15
    ch=decisions(("Welded vertical can with raised sight glass and side terminal.","Geschweißter stehender Behälter mit aufgesetztem Schauglas und Anschlusskasten."),("Copper suction inlet and discharge tube project from side and crown.","Kupferne Saug- und Druckrohre ragen aus Seite und Kuppel."),(f"{ribs} bezel studs.",f"{ribs} Schrauben am Schauglas."),("Internal winding turns are omitted.","Einzelne Wicklungsgänge entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Hermetic scroll compressor.","de":"Hermetischer Scrollverdichter."} if s==50 else None)
if __name__=="__main__":
    compressor(50,42,2.1,8)
    compressor(100,30,1.8,6)
    compressor(200,20,1.5,4)
    compressor(500,14,1.2,2)
