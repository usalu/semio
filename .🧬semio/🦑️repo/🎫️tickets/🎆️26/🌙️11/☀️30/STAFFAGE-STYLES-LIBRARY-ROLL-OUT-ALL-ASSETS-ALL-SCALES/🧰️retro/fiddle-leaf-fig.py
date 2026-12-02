"""🪴 Pot-grown fiddle-leaf fig with waisted, undulating leaf blades."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-19-study"
SLUG="fiddle-leaf-fig"
LEAVES=[(.381,.115),(.397,.119),(.391,.117),(.381,.113),(.372,.109),(.361,.105),(.354,.102),(.348,.102),(.341,.101),(.331,.098),(.322,.096),
        (.314,.091),(.303,.09),(.297,.089),(.288,.086),(.278,.084),(.269,.081),(.259,.079),(.249,.075),(.239,.074),(.221,.068),(.202,.063)]


def fiddle(s,shown,veins,band):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    f.stack("pot-saucer","pot",[(0,0,.148,.148,2),(.009,0,.17,.17,2),(.023,0,.168,.168,2)],"mustard-flat","terracotta",1)
    f.stack("ceramic-pot","pot",[(.018,0,.115,.115,2),(.254,0,.15,.15,2),(.259,0,.163,.163,2),(.295,0,.163,.163,2)],"burnt-orange-flat","terracotta",1.3)
    f.stack("compost","pot",[(.282,0,.15,.15,2),(.29,0,.149,.149,2)],"brown-black","potting-compost",1.4)
    if band:
        f.stack("cream-glaze","pot",[(.246,0,.151,.151,2),(.261,0,.154,.154,2)],"cream","terracotta",1.6,role="detail")
    for bone,y0,y1,x0,x1,r0,r1 in [("trunk-1",.281,.758,.008,.03,.021,.015),("trunk-2",.741,1.26,.03,.019,.016,.011),("trunk-3",1.238,1.685,.02,-.015,.012,.007)]:
        f.stack("cane-"+bone,bone,[(y0,x0,r0,r0,2),(y1,x1,r1,r1,2)],"brown-black","ficus-wood",2)
    for i in shown:
        length,width=LEAVES[i-1];tag=f"{i:02}";blade="blade-"+tag
        stalk=[.051,.051,.051,.051,.049,.049,.047,.047,.046,.045,.044,.043,.042,.041,.039,.038,.037,.036,.035,.033,.031,.029][i-1]
        f.limb("petiole-"+tag,"petiole-"+tag,[(-.007,0,.009,.009,2),(stalk,0,.006,.007,2)],"mustard-flat","ficus-wood",2.5,slender=True)
        stations=[(0,0,.004,.009,3),(.16,.004,.005,.68,3),(.33,.012,.006,.83,3),(.49,.019,.006,.65,3),(.67,.023,.007,1,3),(.82,.015,.006,.88,3),(.94,.006,.005,.52,3),(1,0,.003,.035,2)]
        if s>=200:stations=[stations[j] for j in (0,2,3,4,6,7)]
        f.limb("lyre-blade-"+tag,blade,[(t*length,v,h,w*width,q) for t,v,h,w,q in stations],"mustard-flat" if i%5==1 else "teal-flat","ficus-leaf",3+i*.06)
        if i in veins:
            f.limb("cream-vein-"+tag,blade,[(0,.009,.002,.003,2),(.46*length,.027,.003,.004,3),(.7*length,.032,.003,.003,3),(length*.95,.014,.002,.001,2)],"cream","ficus-leaf",3.02+i*.06,role="detail",slender=True)
    ch=decisions(("Potted fiddle-leaf fig with broad waisted paddles and a terracotta sleeve.","Geigenfeige im Terrakottatopf mit breiten taillierten Spreiten."),("The violin-shaped blades rise from separate petioles along one slender cane.","Die geigenförmigen Blätter sitzen an einzelnen Stielen entlang eines schlanken Stamms."),(f"{len(shown)} blades and {len(veins)} raised central veins remain.",f"{len(shown)} Spreiten und {len(veins)} erhabene Mitteladern bleiben sichtbar."),("Fine secondary veins and compost granules are omitted.","Feine Seitenadern und einzelne Erdkrümel entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Interior ficus with ochre highlights in a stepped terracotta pot.","de":"Zimmerfeige mit Ockerlichtern im abgestuften Terrakottatopf."} if s==50 else None)


if __name__=="__main__":
    fiddle(50,list(range(1,23)),[1,2,3,4,6,8,9,10,12,14,16,18,20,22],True)
    fiddle(100,list(range(1,23)),[1,3,4,8,12,16,20,22],True)
    fiddle(200,[1,2,3,4,5,6,7,9,10,11,13,14,16,17,19,20,22],[1,4,14],False)
    fiddle(500,[1,2,3,4,5,6,8,9,11,14,16,18,20,22],[],False)
