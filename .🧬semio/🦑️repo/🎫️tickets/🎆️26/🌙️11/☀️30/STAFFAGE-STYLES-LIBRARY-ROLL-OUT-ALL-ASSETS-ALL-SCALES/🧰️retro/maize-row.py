"""🌽 Six maize stalks with folded strap leaves, ochre ears and forked tassels."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-23-study"
SLUG="maize-row"
LEAVES=[(.55,.044),(.70,.051),(.80,.062),(.85,.068),(.82,.064),(.75,.061),(.62,.052),(.48,.044)]


def corn(s,blades,tines,veins):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.023,100:.018,200:.013,500:.009}[s])
    f.stack("earth-ridge","ridge",[(0,0,.70,.16,7),(.042,0,.67,.149,7),(.084,0,.61,.104,6)],"brown-black","ridge-soil",1)
    for i,x in enumerate([-.50,-.30,-.10,.10,.30,.50],1):
        k=str(i);lo="stalk-"+k+"-lo";hi="stalk-"+k+"-hi"
        f.stack("lower-cane-"+k,lo,[(.039,x,.021,.022,2),(.46,x,.017,.018,2),(1.21,x,.014,.014,2)],"mustard-flat","maize-stalk",1.3)
        f.stack("upper-cane-"+k,hi,[(1.19,x,.015,.015,2),(1.71,x,.013,.012,2),(2.21,x,.008,.008,2)],"mustard-flat","maize-stalk",1.4)
        for n in blades:
            tag=f"{i}-{n}";b="leaf-"+tag;length,width=LEAVES[n-1]
            f.limb("folded-leaf-"+tag,b,[(0,0,.005,.009,3),(.22*length,.055,.009,width*.85,3),(.47*length,.081,.013,width,3),(.72*length,.055,.009,width*.76,3),(.88*length,.001,.005,width*.37,3),(length,-.071,.002,.003,2)],"teal-flat" if n%4 else "mustard-flat","maize-leaf",1.8+i*.034+n*.012)
            if n in veins:
                f.limb("raised-rib-"+tag,b,[(0,.006,.003,.003,2),(.46*length,.096,.003,.005,3),(.72*length,.066,.002,.003,3),(length*.95,-.036,.001,.001,2)],"cream","maize-leaf",2.4,role="detail",slender=True)
        f.limb("corn-ear-"+k,"ear-"+k,[(0,0,.014,.014,3),(.055,.007,.035,.034,3),(.159,.011,.043,.039,3),(.228,.012,.034,.029,3),(.277,.016,.005,.005,2)],"burnt-orange-flat","maize-husk",2.61)
        if s<=100:
            f.limb("peeled-tip-"+k,"ear-"+k,[(.15,.031,.009,.014,3),(.208,.039,.014,.023,3),(.267,.020,.006,.006,2)],"mustard-flat","maize-husk",2.66)
        for j,(u,v,h) in enumerate(tines):
            f.path(f"tassel-{i}-{j}","tassel-"+k,[(x,2.15,0,.009),(x+.36*u,2.32,.36*v,.009),(x+u,h,v,.0035)],"burnt-orange-flat" if j%2 else "mustard-flat","maize-tassel",2.8,slender=True)
    ch=decisions(("Six sweetcorn stems with drooping strap leaves and forked tassels.","Sechs Maisstängel mit überhängenden Bandblättern und verzweigten Rispen."),("Separate ears sit at the waist of each upright cane.","Einzelne Kolben sitzen auf halber Höhe jedes aufrechten Stängels."),(f"{len(blades)} leaves and {len(tines)} tassel branches per stem.",f"{len(blades)} Blätter und {len(tines)} Rispenäste je Stängel."),("Individual silk threads are omitted.","Einzelne Seidenfäden entfallen."))
    f.write(ch,ch,{"en":"Closely spaced field maize with lobed husks and tassels.","de":"Dicht stehender Feldmais mit Kolbenhüllen und Rispen."} if s==50 else None)


if __name__=="__main__":
    corn(50,[1,2,3,4,5,6,7,8],[(-.115,.044,2.39),(-.048,-.068,2.46),(.01,.015,2.50),(.067,.07,2.43),(.12,-.029,2.39)],[2,4,5,7])
    corn(100,[1,2,3,4,5,6,7,8],[(-.09,.04,2.39),(-.039,-.05,2.46),(.016,0,2.5),(.10,.018,2.40)],[3,6])
    corn(200,[1,2,3,4,5,6,7],[(-.084,.034,2.4),(.008,.003,2.5),(.091,-.025,2.41)],[])
    corn(500,[2,3,4,5,6,7],[(-.066,.018,2.41),(.017,.004,2.50)],[])
