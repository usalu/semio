"""💡 Segmented surgical table and a separate wheeled examination lamp."""
from math import sin,cos,pi
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-34-study"

def theatre(s,lenses,rails,pedals):
    f=Fig("operating-table","🛋️furniture/operating-table",s,pen={50:.035,100:.026,200:.020,500:.014}[s])
    steel="stainless-steel";paint="powder-coated-steel"
    f.slab("base-spine","base",[(-.403,.077),(-.341,.050),(.341,.050),(.405,.077),(.390,.140),(-.390,.140)],-.146,.146,"teal-flat",paint,2)
    for i,x in enumerate([-.400,.400]):
        f.stack("base-crossbar-"+str(i),"base",[(.053,x,.069,.244,5),(.069,x,.070,.268,5),(.130,x,.063,.268,5),(.141,x,.053,.249,5)],"teal-flat",paint,2.09)
        for j,z in enumerate([-.218,.218]):
            f.orb(f"table-castor-{i}-{j}","base",(x,.034,z),(.041,.034,.027),"brown-black","rubber-castor",2.12,steps=8)
    f.stack("three-stage-plinth","column",[(.140,0,.177,.138,4),(.169,0,.172,.131,4),(.171,0,.150,.130,4),(.413,0,.149,.129,4),(.423,0,.136,.116,4)],"teal-flat",paint,2.13)
    f.stack("elevator","column",[(.397,0,.112,.102,4),(.432,0,.115,.105,4),(.581,0,.113,.103,4),(.588,0,.094,.084,4),(.707,0,.093,.083,4),(.739,0,.111,.094,4)],"mustard-flat",steel,2.20)
    if pedals:
        for i,z in enumerate([-.187,.187]):f.path("foot-control-"+str(i),"base",[(-.130,.103,z*.71,.010),(-.171,.094,z,.012),(-.212,.092,z,.016)],"burnt-orange-flat",steel,2.20,slender=True)
    f.slab("tilt-saddle","top",[(-.235,.776),(-.134,.730),(-.092,.716),(.099,.716),(.224,.779),(.223,.818),(-.234,.818)],-.116,.116,"brown-black",steel,2.25)
    sections=[("head",-.999,-.735,-.150,.150),("back",-.700,-.225,-.250,.250),("seat",-.214,.255,-.250,.250),("near-leg",.265,1,-.250,-.008),("far-leg",.265,1,.008,.250)]
    for tag,a,b,lo,hi in sections:
        f.slab("baseplate-"+tag,"top",[(a+.013,.796),(b-.012,.796),(b-.006,.819),(a+.007,.819)],lo+.008,hi-.008,"mustard-flat",steel,2.38)
        f.slab("padded-"+tag,"top",[(a,.828),(a+.010,.819),(b-.012,.819),(b,.829),(b,.882),(b-.014,.899),(a+.015,.899),(a,.882)],lo,hi,"teal-flat","pad-foam",2.49)
    for k,(a,b) in enumerate(rails):
        for j,z in enumerate([-.271,.271]):
            for h,x in enumerate([a+.024,b-.024]):f.path(f"standoff-{k}-{j}-{h}","top",[(x,.797,z*.83,.007),(x,.797,z,.007)],"mustard-flat",steel,2.42,slender=True)
            f.path(f"side-rail-{k}-{j}","top",[(a,.799,z,.008),(b,.799,z,.008)],"cream",steel,2.44,slender=True)
    for i,x in enumerate([.922,1.418]):
        f.slab("lamp-base-leg-"+str(i),"stand-base",[(x-.030,.087),(x+.030,.087),(x+.030,.114),(x-.030,.114)],-.242,.242,"mustard-flat",paint,2.10)
        for j,z in enumerate([-.208,.208]):
            f.orb(f"lamp-wheel-{i}-{j}","stand-base",(x,.045,z),(.030,.045,.023),"brown-black","rubber-castor",2.13,steps=8)
    f.slab("lamp-chassis","stand-base",[(.922,.085),(1.418,.085),(1.418,.116),(.922,.116)],-.038,.038,"mustard-flat",paint,2.13)
    f.stack("mains-socket","stand-base",[(.114,1.170,.084,.063,3),(.137,1.170,.074,.061,3),(.185,1.170,.061,.053,3),(.235,1.170,.035,.034,3)],"teal-flat",paint,2.17)
    f.path("lamp-mast","stand-column",[(1.170,.179,0,.028),(1.170,1.020,0,.025),(1.170,1.848,0,.023),(1.170,1.922,0,.025)],"mustard-flat","light-aluminium",2.21,slender=True)
    f.slab("lamp-boom","stand-arm",[(.343,1.894),(1.144,1.894),(1.192,1.902),(1.192,1.946),(1.157,1.958),(.365,1.948),(.335,1.934)],-.026,.026,"teal-flat","light-aluminium",2.28)
    f.path("curved-yoke","stand-arm",[(.370,1.918,0,.019),(.370,1.858,0,.017),(.374,1.823,.112,.017),(.374,1.775,.215,.014),(.374,1.701,.232,.014)],"mustard-flat","light-aluminium",2.34,slender=True)
    f.stack("lamp-dome","light-head",[(1.662,.370,.248,.248,2),(1.681,.370,.250,.250,2),(1.711,.370,.220,.220,2),(1.746,.370,.141,.141,2),(1.765,.370,.070,.070,2)],"teal-flat","light-aluminium",2.41)
    f.stack("diffuser","light-head",[(1.659,.370,.229,.229,2),(1.669,.370,.237,.237,2)],"cream","light-lens-glass",2.49)
    for j in range(lenses):
        t=2*pi*j/lenses
        f.orb("reflector-"+str(j),"light-head",(.370+.139*cos(t),1.661,.139*sin(t)),(.049,.005,.049),"mustard-flat","light-lens-glass",2.52,steps=8)
    f.path("sterile-handle","light-head",[(.370,1.662,0,.015),(.370,1.582,0,.015),(.370,1.555,0,.023)],"burnt-orange-flat","light-aluminium",2.55,slender=True)
    ch=decisions(("Mobile surgical table and free-standing examination lamp.","Mobiler Operationstisch mit frei stehender Untersuchungsleuchte."),("Head, back, seat and split leg pads tilt together on the lift saddle.","Kopf-, Rücken-, Sitz- und geteilte Beinpolster neigen sich gemeinsam auf der Hubsäule."),(f"{lenses} lamp reflectors and {len(rails)} pairs of equipment rails.",f"{lenses} Leuchtenreflektoren und {len(rails)} Paar Zubehörschienen."),("Concealed drive parts are omitted.","Verdeckte Antriebsteile entfallen."))
    f.write(ch,ch,{"en":"Teal operation table and examination light.","de":"Petrolfarbener Operationstisch mit Untersuchungsleuchte."} if s==50 else None)

if __name__=="__main__":
    theatre(50,7,[(-.655,-.262),(-.176,.214),(.310,.918)],True)
    theatre(100,5,[(-.645,-.266),(-.168,.213),(.316,.911)],True)
    theatre(200,3,[(-.642,-.264),(.309,.910)],False)
    theatre(500,0,[(-.618,-.267),(.337,.898)],False)
