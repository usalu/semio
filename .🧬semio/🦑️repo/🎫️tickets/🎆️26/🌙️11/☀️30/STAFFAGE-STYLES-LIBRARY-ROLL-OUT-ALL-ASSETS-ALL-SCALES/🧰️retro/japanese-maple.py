"""🍁 Compact layered Japanese maple with fine-cut reddish palmate leaf prints."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-22-study"
SLUG="japanese-maple"
SHELVES=[("t1w",(-.52,1.41,.27),(-1.48,1.56,.36),(1.34,.42,1.52)),("t1e",(.65,1.57,-.2),(1.50,1.70,-.34),(1.37,.43,1.49)),("t2w",(-.78,2.05,.43),(-1.43,2.20,.86),(1.27,.46,1.83)),("t2e",(.93,2.21,-.31),(1.44,2.35,-.84),(1.27,.45,1.89)),("t3w",(.09,2.75,-.10),(-.74,2.99,-.53),(1.24,.46,1.53)),("t3e",(.09,2.85,-.11),(.81,3.10,.53),(1.20,.47,1.48))]
LEAF=[(-.008,-.15),(-.008,-.043),(-.18,-.055),(-.102,.003),(-.244,.074),(-.084,.055),(-.172,.219),(-.036,.108),(-.006,.30),(.026,.11),(.166,.23),(.082,.068),(.24,.097),(.104,.013),(.19,-.038),(.018,-.042),(.019,-.15)]


def palmatum(s,marks,upper):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.070,100:.052,200:.038,500:.027}[s])
    f.stack("flared-stool","root-plate",[(0,0,.224,.19,3),(.25,.008,.157,.14,3)],"brown-black","maple-bark",1)
    for k,m,t,ra in [("c",(.046,1.52,-.041),(.09,2.97,-.11),.105),("w",(-.52,1.41,.27),(-.98,2.61,.53),.086),("e",(.65,1.57,-.2),(1.17,2.66,-.42),.096)]:
        f.path("stem-"+k,"stem-"+k,[(0,.2,0,ra),(*m,ra*.75),(*t,ra*.48)],"brown-black","maple-bark",1.3,slender=True)
    f.path("top-fork","stem-c-top",[(.09,2.9,-.11,.056),(.043,3.42,-.19,.037),(.12,3.98,-.10,.022)],"burnt-orange-flat","maple-bark-young",1.5,slender=True)
    for i,(tag,base,tip,r) in enumerate(SHELVES):
        x,y,z=tip;rx,ry,rz=r;b="fol-"+tag
        f.path("horizontal-arm-"+tag,tag,[(*base,.067),(x,y-.055,z,.044),(x+(-.46 if tag[-1]=="w" else .45),y+.025,z+.06,.02)],"brown-black","maple-wood",1.6,slender=True)
        f.orb("lacquer-shelf-"+tag,b,tip,r,"burnt-orange-flat" if i%3!=1 else "mustard-flat","maple-leaf-shade",2+i*.09,steps=12 if s<=100 else 8)
        if i in upper:
            f.orb("sun-band-"+tag,b,(x-.14*rx,y+.28*ry,z+.16*rz),(.67*rx,.61*ry,.67*rz),"mustard-flat","maple-leaf-sun",2.04+i*.09,steps=8)
        for j,(u,v) in enumerate(marks):
            px=x+u*rx;py=y+v*ry
            f.slab(f"seven-lobe-{tag}-{j}",b,[(px+a,py+c) for a,c in LEAF],z+.89*rz,z+.91*rz,"cream" if j%2==0 else "brown-black","maple-leaf-sun",3.1)
    for k,b,y,rx,ry,rz in [("low","fol-core-low",1.97,.91,.40,1.10),("inner","fol-core-up",3.09,1.10,.49,1.16),("upper","fol-top",3.94,1.07,.56,1.11)]:
        f.orb("central-shelf-"+k,b,(.09,y,-.09),(rx,ry,rz),"burnt-orange-flat","maple-leaf-shade",2.71,steps=12 if s<=100 else 8)
    ch=decisions(("Low Japanese maple with rust-red shelves and finely cut cream leaves.","Niedriger Fächerahorn mit rostroten Etagen und fein geschlitzten cremefarbenen Blättern."),("Six horizontal branch pads open around three dark stems.","Sechs waagerechte Laubpolster öffnen sich um drei dunkle Stämme."),(f"{len(marks)} fine-cut prints per shelf and {len(upper)} sun bands.",f"{len(marks)} geschlitzte Blattdrucke je Etage und {len(upper)} Lichtbänder."),("Fine vein networks are omitted.","Feine Adernetze entfallen."))
    f.write(ch,ch,{"en":"Tiered red maple with seven-lobed printed leaves.","de":"Etagenförmiger roter Ahorn mit siebenlappigen Blattdrucken."} if s==50 else None)


if __name__=="__main__":
    palmatum(50,[(-.33,.13),(.15,.16),(.38,-.16)],[0,1,2,3,4,5])
    palmatum(100,[(-.25,.04),(.22,.15)],[0,2,3,5])
    palmatum(200,[(.06,.08)],[1,3,5])
    palmatum(500,[],[1,4])
