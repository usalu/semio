"""🌳 Cast-steel park bench with curved shoes and six oak seat slats."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-34-study"

def promenade(s,bolts,ribs,grain):
    f=Fig("park-bench","🛋️furniture/park-bench",s,pen={50:.035,100:.027,200:.020,500:.014}[s])
    oak="oak-timber";steel="steel-painted"
    for side,x in [("left",.12),("right",1.68)]:
        b="end-"+side
        for tag,profile in [("front-foot",[(0,-.292),(0,-.210),(.023,-.209),(.100,-.193),(.344,-.145),(.395,-.110),(.424,-.132),(.412,-.178),(.222,-.225),(.047,-.263),(.025,-.292)]),("rear-standard",[(0,.195),(0,.286),(.025,.295),(.052,.274),(.365,.181),(.411,.184),(.802,.289),(.832,.285),(.830,.261),(.530,.177),(.419,.146),(.361,.145),(.091,.204),(.028,.205)]),("seat-truss",[(.367,-.205),(.403,-.219),(.434,-.211),(.416,-.143),(.402,-.054),(.402,.053),(.419,.172),(.393,.198),(.371,.182),(.366,.097),(.354,0),(.354,-.116)]),("arm-scroll",[(.401,-.166),(.405,-.138),(.469,-.164),(.533,-.195),(.578,-.242),(.596,-.265),(.600,-.241),(.589,-.170),(.593,.157),(.607,.200),(.605,.238),(.627,.242),(.630,.204),(.619,.170),(.622,-.226),(.629,-.267),(.626,-.293),(.609,-.303),(.588,-.300),(.549,-.256),(.501,-.213)])]:
            f.board(tag+"-"+side,b,profile,-.018,.018,"teal-flat",steel,2.13)
        for tag,z in [("front",-.253),("rear",.245)]:
            f.stack("shoe-"+tag+"-"+side,b,[(0,x,.038,.045,4),(.018,x,.036,.047,4),(.026,x,.026,.034,3)],"brown-black",steel,2.18,zc=z)
        if ribs:
            f.path("casting-rib-"+side,b,[(x-.019,.053,-.247,.004),(x-.019,.217,-.214,.005),(x-.019,.377,-.163,.005)],"mustard-flat",steel,2.24,slender=True)
    slats=[(-.239,-.175,.432,.449),(-.166,-.100,.403,.426),(-.090,-.023,.387,.408),(-.014,.054,.381,.402),(.064,.127,.382,.406),(.137,.192,.395,.421)]
    for j,(lo,hi,yl,yh) in enumerate(slats):
        f.slab("oak-seat-"+str(j),"seat",[(0,yl+.004),(.007,yl),(1.793,yl),(1.8,yl+.004),(1.8,yh-.004),(1.793,yh),(.007,yh),(0,yh-.004)],lo,hi,"mustard-flat" if j not in [1,4] else "burnt-orange-flat",oak,2.30+j*.005)
        if j in bolts:
            for tag,x in [("left",.12),("right",1.68)]:f.orb(f"seat-bolt-{j}-{tag}","seat",(x,yh,(lo+hi)*.5),(.006,.002,.006),"brown-black",steel,2.42,steps=8)
    for j,(lo,hi,y0,y1) in enumerate([(.183,.226,.491,.572),(.203,.245,.628,.709),(.222,.265,.765,.847)]):
        f.slab("oak-back-"+str(j),"backrest",[(0,y0+.008),(.008,y0),(1.792,y0),(1.8,y0+.008),(1.8,y1-.008),(1.792,y1),(.008,y1),(0,y1-.008)],lo,hi,"burnt-orange-flat" if j==1 else "mustard-flat",oak,2.39+j*.01)
        if j in grain:
            f.path("oak-grain-"+str(j),"backrest",[(.181,y0+.030,lo-.001,.002),(.315,y0+.035,lo-.001,.003),(.520,y0+.031,lo-.001,.002),(.631,y0+.034,lo-.001,.001)],"burnt-orange-flat" if j!=1 else "mustard-flat",oak,2.48,slender=True)
        if bolts:
            for tag,x in [("left",.12),("right",1.68)]:f.orb(f"back-bolt-{j}-{tag}","backrest",(x,(y0+y1)*.5,lo),(.006,.006,.003),"brown-black",steel,2.51,steps=8)
    ch=decisions(("Promenade bench with painted cast ends and slatted oak seat and back.","Promenadenbank mit lackierten Gusswangen und Eichenlatten an Sitz und Rücken."),("Two curved arm loops and six distinct seat boards span the cast feet.","Zwei geschwungene Armlehnen und sechs einzelne Sitzbretter überspannen die Gussfüße."),(f"Fasteners on {len(bolts)} seat boards.",f"Schraubenköpfe auf {len(bolts)} Sitzbrettern."),("Coarse cast-metal surface texture is omitted.","Grobe Gussstruktur entfällt."))
    f.write(ch,ch,{"en":"Oak park bench with teal castings.","de":"Eichenparkbank mit petrolfarbenen Gussteilen."} if s==50 else None)

if __name__=="__main__":
    promenade(50,[0,1,2,3,4,5],True,[0,1,2])
    promenade(100,[0,2,4,5],False,[0,2])
    promenade(200,[0,5],False,[2])
    promenade(500,[],False,[])
