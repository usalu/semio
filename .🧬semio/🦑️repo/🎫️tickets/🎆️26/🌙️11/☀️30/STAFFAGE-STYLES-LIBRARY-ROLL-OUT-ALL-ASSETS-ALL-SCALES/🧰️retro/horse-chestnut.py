"""🌰 Park horse chestnut with a great domed crown and upright blossom candles."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-21-study"
SLUG="horse-chestnut"
TIERS=[("t1-1-b",3.55,(3.67,5.15,.69),(7.30,7.2,1.3),(2.62,2.1,2.38)),("t1-2-b",3.77,(-.59,5.43,3.74),(1.8,8.1,7.13),(2.20,2.31,1.76)),("t1-3-b",3.99,(-3.40,5.54,-.86),(-6.9,7.8,-1.9),(2.16,2.21,2.36)),("t1-4-b",4.21,(1.02,5.81,-3.57),(1.4,8.7,-7.2),(2.41,2.35,1.94)),("t2-1-b",5.70,(1.94,8.10,2.73),(4.8,10.5,6.1),(2.47,2.49,2.29)),("t2-2-b",5.92,(-2.87,8.40,1.74),(-5.9,11.2,4.1),(2.55,2.60,2.52)),("t2-3-b",6.14,(-1.51,8.46,-2.75),(-5.2,11.6,-5.8),(2.53,2.66,2.58)),("t2-4-b",6.36,(2.80,8.76,-1.85),(6.5,11.2,-4.9),(2.42,2.58,2.38)),("t3-1-b",8.6,(2.88,11.48,.38),(7.4,14.1,2.4),(2.53,2.79,2.41)),("t3-2-b",8.82,(.71,11.8,2.92),(1.1,15.4,6.7),(2.64,2.72,2.15)),("t3-3-b",9.04,(-2.31,11.82,1.48),(-6.2,15.2,2.9),(2.65,2.71,2.52)),("t3-4-b",9.26,(-2.13,12.14,-1.83),(-6.1,15.6,-4.6),(2.57,2.70,2.56)),("t3-5-b",9.48,(1.25,12.45,-2.64),(3.2,15.3,-6.3),(2.56,2.69,2.48)),("t4-1",12.4,(2.45,15.81,1.15),(5.4,18.75,2.7),(2.57,2.49,2.44)),("t4-2",12.62,(-1.31,15.72,2.39),(-2.6,18.9,4.8),(2.67,2.57,2.51)),("t4-3",12.84,(-2.46,15.91,-2.05),(-4.8,19.1,-3.9),(2.44,2.45,2.41)),("t4-4",13.06,(2.28,16.05,-1.84),(4.7,19.2,-3.6),(2.53,2.52,2.43)),("t5-1",16.5,(.01,18.98,2.2),(.0,21.6,4.0),(2.06,2.32,2.10)),("t5-2",16.8,(-2.18,19.49,-.9),(-4.1,21.55,-1.8),(2.25,2.45,2.13)),("t5-3",17.1,(1.75,19.72,-1.12),(3.45,21.80,-2.33),(2.22,2.33,2.14))]
COARSE={"t1-1-b","t1-3-b","t2-1-b","t2-3-b","t3-2-b","t3-5-b","t4-1","t4-2","t5-2"}


def conker(s,candles,thumbs):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.24,100:.20,200:.15,500:.105}[s])
    f.stack("basal-flare","root-plate",[(0,0,.91,.86,3),(.46,.01,.59,.56,3)],"brown-black","chestnut-bark",1)
    f.stack("massive-trunk","trunk",[(.36,0,.61,.58,3),(1.65,-.04,.52,.50,3),(3.51,.05,.48,.44,3)],"burnt-orange-flat","chestnut-bark",1.3)
    for k,a,b,ra,rb in [("s1",3.4,7.5,.46,.36),("s2",7.5,12,.36,.25),("s3",12,16.5,.25,.16),("leader",16.5,22,.16,.07)]:
        f.stack("central-"+k,k,[(a,.034,ra,ra,3),(b,-.033,rb,rb,3)],"brown-black","chestnut-bark",1.45)
    for i,(tag,h,kn,tip,r) in enumerate(TIERS):
        x,y,z=tip;rx,ry,rz=r;stem=tag.removesuffix("-b");head="flowers-"+tag if s!=500 or tag in COARSE else tag
        f.path("ascending-"+tag,stem,[(.03,h,.01,.25 if i<8 else .18),(*kn,.148)],"burnt-orange-flat","chestnut-wood",1.56,slender=True)
        f.path("arching-"+tag,tag,[(*kn,.148),(*tip,.059)],"brown-black","chestnut-bark-young",1.58,slender=True)
        f.orb("palmate-crown-"+tag,tag,tip,r,"teal-flat" if i%4!=3 else "mustard-flat","chestnut-leaf-shade",2+i*.031,steps=12 if s<=100 else 8)
        if i in thumbs:
            f.orb("light-foliage-"+tag,tag,(x-.24*rx,y+.26*ry,z+.22*rz),(.67*rx,.67*ry,.67*rz),"mustard-flat","chestnut-leaf-sun",2.015+i*.031,steps=8)
        for j,(u,v) in enumerate(candles):
            px=x+u*rx;py=y+v*ry
            f.stack(f"blossom-candle-{i}-{j}",head,[(py,px,.046,.054,3),(py+.15,px,.128,.113,3),(py+.32,px,.12,.099,3),(py+.46,px,.062,.060,3),(py+.56,px,.018,.022,3)],"cream","chestnut-candle",3.2,zc=z+.86*rz)
    for k,b,y,r in [("heart","s2",12.61,4.47),("dome","s3",17.31,4.32),("summit","leader",21.54,2.62)]:
        f.orb("inner-"+k,b,(0,y,0),(r*1.04,r,r),"teal-flat" if k!="summit" else "mustard-flat","chestnut-leaf-sun",2.65,steps=12 if s<=100 else 8)
    ch=decisions(("Monumental horse chestnut in upright cream candles.","Mächtige Rosskastanie mit aufrechten cremefarbenen Blütenkerzen."),("Five radial tiers rise into a round park-tree crown.","Fünf radiale Etagen bilden die gerundete Parkbaumkrone."),(f"{len(candles)} candles per branch crown and {len(thumbs)} lit lobes.",f"{len(candles)} Kerzen je Astkrone und {len(thumbs)} helle Lappen."),("Spiny fruit husks are omitted during flowering.","Stachelige Fruchthüllen entfallen während der Blüte."))
    f.write(ch,ch,{"en":"Flowering chestnut with ochre highlights and cream candles.","de":"Blühende Kastanie mit Ockerlichtern und cremefarbenen Kerzen."} if s==50 else None)


if __name__=="__main__":
    conker(50,[(-.29,.17),(.11,.35),(.34,.08)],list(range(20)))
    conker(100,[(-.24,.19),(.20,.31)],[0,2,3,5,6,8,10,12,13,15,16,18])
    conker(200,[(.04,.29)],[0,3,5,8,12,14,18])
    conker(500,[],[1,5,9,13,17])
