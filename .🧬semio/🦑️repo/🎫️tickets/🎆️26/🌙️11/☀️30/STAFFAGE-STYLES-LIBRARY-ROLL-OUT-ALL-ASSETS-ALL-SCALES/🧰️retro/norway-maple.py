"""🍁 Broad mature Norway maple with large acute five-lobed autumn prints."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-23-study"
SLUG="norway-maple"
CROWN=[("1a",3.45,(4.27,6.38,1.55),(3.22,2.38,2.65)),("1b",3.60,(-.96,6.31,4.31),(2.71,2.48,2.81)),("1c",3.50,(-4.07,6.46,-1.54),(3.29,2.41,2.72)),("1d",3.70,(.99,6.43,-4.19),(2.82,2.43,2.86)),("2a",5.70,(1.86,8.94,3.88),(2.74,2.67,2.86)),("2b",5.90,(-3.52,9.16,2.13),(2.94,2.75,2.67)),("2c",5.80,(-1.74,9.06,-4.05),(2.81,2.65,2.87)),("2d",6.00,(3.56,9.23,-2.05),(2.85,2.68,2.66)),("3a",9.60,(3.28,12.79,.42),(2.72,2.45,2.60)),("3b",9.90,(-1.60,13.13,2.69),(2.61,2.54,2.53)),("3c",9.70,(-1.26,12.95,-2.97),(2.58,2.49,2.52)),("4a",12.4,(.71,15.31,2.14),(2.31,2.35,2.16)),("4b",12.6,(-2.18,15.47,-.20),(2.38,2.28,2.22)),("4c",12.5,(1.47,15.41,-1.73),(2.34,2.31,2.27)),("5a",15.0,(1.21,17.42,.69),(1.98,2.10,1.96)),("5b",15.2,(-1.18,17.56,-.58),(2.02,2.10,1.92))]
PRINT=[(-.036,-.34),(-.019,-.16),(-.40,-.20),(-.32,-.061),(-.52,.053),(-.44,.152),(-.49,.31),(-.218,.268),(-.258,.532),(-.092,.437),(.015,.75),(.116,.43),(.288,.55),(.244,.269),(.48,.34),(.446,.174),(.56,.13),(.36,-.057),(.422,-.168),(.048,-.129),(.035,-.345)]


def platanoides(s,printed,lights):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.228,100:.183,200:.128,500:.091}[s])
    f.stack("basal-ridge","root-plate",[(0,0,.70,.65,3),(.30,0,.48,.45,3)],"brown-black","maple-bark",1)
    f.stack("short-bole","stem",[(.24,0,.49,.45,3),(1.47,.014,.405,.38,3),(3.33,.034,.35,.329,3)],"brown-black","maple-bark",1.3)
    for i,(lo,hi,r0,r1) in enumerate([(3.2,9,.35,.23),(9,13.2,.23,.15),(13.2,17.68,.15,.07)],1):
        f.stack("leader-"+str(i),"leader-"+str(i),[(lo,.033,r0,r0*.93,3),(hi,-.022,r1,r1*.93,3)],"burnt-orange-flat","maple-bark-young",1.45)
    for i,(tag,h,tip,r) in enumerate(CROWN):
        x,y,z=tip;rx,ry,rz=r;stem="limb-"+tag;b=stem if s==500 else "fol-"+stem
        f.path("canopy-arm-"+tag,stem,[(.025,h,0,.236 if i<8 else .164),(.55*x,h+(y-h)*.41,.55*z,.15),(*tip,.067)],"brown-black","maple-wood",1.56,slender=True)
        f.orb("broad-maple-cloud-"+tag,b,tip,r,"mustard-flat" if i%3!=1 else "burnt-orange-flat","maple-leaf-shade",2+i*.041,steps=12 if s<=100 else 8)
        if i in lights:
            f.orb("orange-patch-"+tag,b,(x+.20*rx,y+.26*ry,z+.23*rz),(.67*rx,.61*ry,.63*rz),"burnt-orange-flat" if i%3!=1 else "mustard-flat","maple-leaf-sun",2.015+i*.041,steps=8)
        if i in printed:
            f.slab("five-point-leaf-"+tag,b,[(x+u,y+.22*ry+v) for u,v in PRINT],z+.89*rz,z+.91*rz,"cream","maple-leaf-sun",3.2)
    for k,b,y,rx,ry,rz in [("low","leader-1",7.46,3.99,3.09,3.88),("high","leader-2",12.21,3.61,3.10,3.51),("top","leader-3",17.81,2.24,2.24,2.20)]:
        fb=b if s==500 else ("fol-top" if k=="top" else "fol-core-"+k)
        f.orb("inner-"+k,fb,(.025,y,0),(rx,ry,rz),"mustard-flat","maple-leaf-sun",2.73,steps=12 if s<=100 else 8)
    ch=decisions(("Mature Norway maple with broad gold clouds and large acute leaf prints.","Alter Spitzahorn mit breiten goldenen Kronenwolken und großen spitzen Blattdrucken."),("Sixteen ascending arms fill five closely overlapping tiers.","Sechzehn aufsteigende Äste füllen fünf eng überlappende Etagen."),(f"{len(printed)} five-point leaves and {len(lights)} contrasting highlights.",f"{len(printed)} fünfspitzige Blätter und {len(lights)} abgesetzte Lichtflecken."),("Small double samaras are omitted.","Kleine Doppelflügelfrüchte entfallen."))
    f.write(ch,ch,{"en":"Mature park maple with broad golden autumn foliage.","de":"Alter Parkahorn mit breitem goldenem Herbstlaub."} if s==50 else None)


if __name__=="__main__":
    platanoides(50,list(range(16)),list(range(16)))
    platanoides(100,[0,1,3,5,6,8,10,12,14],[0,2,3,4,6,7,9,10,12,14,15])
    platanoides(200,[1,5,9,13],[0,3,5,8,11,14])
    platanoides(500,[],[1,5,9,14])
