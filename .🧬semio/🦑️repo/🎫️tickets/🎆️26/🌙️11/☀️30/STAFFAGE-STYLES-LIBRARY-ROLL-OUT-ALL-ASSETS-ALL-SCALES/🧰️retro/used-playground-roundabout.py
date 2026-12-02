"""🎠 Flush steel playground spinner on a buried tray and a point foundation."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-48-study"
def carousel(s,tread,segments,bolts):
    f=Fig("used-playground-roundabout","🪑️objects/used-playground-roundabout",s,pen={50:.016,100:.012,200:.009,500:.006}[s])
    f.stack("concrete-foot","footing",[(-.90,0,.30,.30,14),(-.30,0,.30,.30,14)],"cream","concrete",1.01)
    f.stack("pit-tray","footing",[(-.30,0,.902,.902,2),(-.266,0,.973,.973,2),(-.012,0,.98,.98,2)],"burnt-orange-flat","steel-galv-weathered",1.04)
    for i in range(8):
        a,b=i*math.tau/8,(i+1)*math.tau/8
        outer=[(1.40*math.cos(a+(b-a)*j/4),1.40*math.sin(a+(b-a)*j/4)) for j in range(5)]
        inner=[(.981*math.cos(b-(b-a)*j/4),.981*math.sin(b-(b-a)*j/4)) for j in range(5)]
        f.board("rubber-apron-"+str(i),"ground",outer+inner,-.040,0,"mustard-flat","epdm-surfacing",1.07)
    f.turned("hub","rotor",[(-.15,0),(-.15,.084),(-.11,.099),(.102,.075),(.116,0)],"brown-black","cast-iron",1.11)
    for i in range(8):
        a=i*math.tau/8
        f.path("steel-spoke-"+str(i),"platform",[(.055*math.cos(a),.008,.055*math.sin(a),.017),(.880*math.cos(a),.010,.880*math.sin(a),.017)],"mustard-flat","steel-galv-weathered",1.13)
    f.stack("tread-plate","platform",[(.016,0,.892,.892,2),(.030,0,.900,.900,2),(.035,0,.900,.900,2)],"teal-flat","steel-galv-weathered",1.18)
    for i in range(tread):
        a=math.tau*i/tread
        for j,r in enumerate([.31,.74]):
            x,z=r*math.cos(a),r*math.sin(a)
            f.path(f"chequer-{i}-{j}","platform",[(x-.013,.036,z-.008,.0025),(x+.013,.036,z+.008,.0025)],"cream","steel-galv-weathered",1.20)
    f.turned("centre-post","column",[(0,0),(0,.064),(.024,.064),(.033,.057),(.695,.057),(.712,.051),(.715,0)],"burnt-orange-flat","steel-powder-red",1.24)
    f.path("circular-handrail","column",[(.45*math.cos(j*math.tau/segments),.62,.45*math.sin(j*math.tau/segments),.017) for j in range(segments+1)],"mustard-flat","steel-galv-weathered",1.28)
    for j,b in enumerate(["rail-a","rail-b","rail-c","rail-d"]):
        a=j*math.pi/2
        def at(r,h,t=0):return (r*math.cos(a)-t*math.sin(a),h,r*math.sin(a)+t*math.cos(a),.017)
        lean=.026 if j==2 else 0
        f.path(b,b,[at(.03,.62),at(.68,.62,lean),at(.741,.611,lean),at(.784,.565,lean),at(.80,.515,lean),at(.80,.043)],"burnt-orange-flat" if j!=3 else "mustard-flat","steel-galv-new" if j==3 else "steel-powder-red",1.31)
        f.stack(b+"-foot",b,[(.035,.80*math.cos(a),.040,.040,2),(.044,.80*math.cos(a),.040,.040,2)],"brown-black","steel-galv-weathered",1.33,zc=.80*math.sin(a))
        if bolts:
            f.orb(b+"-fixing",b,(.82*math.cos(a),.046,.82*math.sin(a)),(.005,.004,.005),"mustard-flat","steel-galv-new",1.34)
    f.path("lifting-eye","eyebolt",[(.031*math.cos(j*math.tau/16),.708+.031*math.sin(j*math.tau/16),0,.005) for j in range(17)],"mustard-flat","steel-c45",1.36)
    ch=decisions(("Flush roundabout with four bent handrails and a raised central ring.","Bodenbündiges Karussell mit vier gebogenen Handläufen und erhöhtem Mittelring."),("A teal tread plate rotates inside the still rubber apron. One replacement rail retains its gold finish.","Eine petrolfarbene Riffelplatte dreht sich innerhalb des feststehenden Gummirings. Ein ausgetauschter Handlauf ist goldfarben."),(f"{2*tread} raised tread marks.",f"{2*tread} sichtbare Riffelmarken."),("Fine galvanised spangle is omitted.","Feine Zinkblumen entfallen."))
    f.write(ch,ch,{"en":"Used flush-mounted playground roundabout.","de":"Gebrauchtes bodenbündiges Spielplatzkarussell."} if s==50 else None)
if __name__=="__main__":
    carousel(50,24,36,True)
    carousel(100,14,28,True)
    carousel(200,7,24,False)
    carousel(500,0,20,False)
