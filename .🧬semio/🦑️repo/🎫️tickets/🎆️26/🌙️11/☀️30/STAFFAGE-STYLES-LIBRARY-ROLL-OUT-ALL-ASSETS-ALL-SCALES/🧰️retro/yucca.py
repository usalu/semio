"""🗡️ Four yucca rosettes with ivory blade margins above a woody fork."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-29-study"
SLUG="yucca"
SWORDS=[(.660,.031),(.672,.034),(.683,.033),(.698,.035),(.712,.036),(.721,.037),(.731,.036),(.740,.036),(.730,.034),(.721,.035),(.712,.034),(.706,.034),(.700,.031),(.690,.030),(.678,.029),(.649,.028),(.612,.026),(.582,.024),(.541,.023),(.500,.021)]

def rosettes(s,shown,striped,scars):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.026,100:.020,200:.015,500:.0095}[s])
    f.stack("flared-yucca-foot","foot",[(0,0,.138,.133,4),(.095,.012,.124,.119,4),(.44,.003,.085,.081,4),(.53,0,.078,.073,4)],"brown-black","yucca-stem",1)
    f.stack("woody-bole","trunk",[(.49,0,.079,.075,4),(.79,-.014,.077,.071,4),(1.17,.009,.071,.068,4)],"burnt-orange-flat","yucca-stem",1.3)
    for i,y in enumerate(scars):
        f.slab("old-sheath-"+str(i),"foot" if y<.5 else "trunk",[(-.068,y+.045),(-.052,y+.062),(.058,y+.013),(.063,y-.019)],.045,.075,"mustard-flat","yucca-stem",1.4)
    for j,(tag,x,h,z) in enumerate([("a",.29,2.0,.2),("b",-.21,1.8,.08),("c",.02,1.59,-.24),("d",.04,2.19,0)]):
        stem="stem-"+tag;head="head-"+tag;origin=f.rest[stem]["o"]
        f.path("cane-"+tag,stem,[(*origin,.071),((x+origin[0])*.5,(1.11+h)*.5,(z+origin[2])*.5,.062),(x,h,z,.057)],"burnt-orange-flat","yucca-stem",1.63,slender=True)
        f.stack("rosette-core-"+tag,head,[(h-.035,x,.051,.05,3),(h+.045,x,.069,.066,3),(h+.12,x,.04,.039,3)],"mustard-flat","yucca-stem",1.7,zc=z)
        for i in shown[j]:
            leaf=f"leaf-{tag}-{i:02}";length,width=SWORDS[i-1]
            f.limb("lance-"+leaf,leaf,[(0,0,.008,.018,3),(.11*length,.007,.010,width*.85,3),(.34*length,.018,.012,width,3),(.63*length,.016,.009,width*.79,3),(.85*length,.006,.005,width*.45,3),(length,-.004,.001,.001,3)],"mustard-flat" if (i+j)%5==0 else "teal-flat","yucca-leaf",2+i*.013+j*.05)
            if i in striped:
                f.limb("ivory-margin-"+leaf,leaf,[(.10*length,.011,.002,.003,2,.63*width),(.32*length,.022,.0025,.004,2,.79*width),(.62*length,.020,.002,.003,2,.63*width),(.84*length,.009,.002,.002,2,.29*width)],"cream","yucca-leaf",2.01+i*.013+j*.05,role="detail",slender=True)
    ch=decisions(("Yucca with sword-shaped leaves on four branching cane heads.","Yucca mit schwertförmigen Blättern an vier verzweigten Stammköpfen."),("Older blades point outward and down beneath the upright new leaves.","Ältere Blätter weisen unter aufrechten jungen Blättern nach außen und unten."),(f"{sum(map(len,shown))} lances and {len(scars)} old sheath scars.",f"{sum(map(len,shown))} Blattlanzen und {len(scars)} alte Scheidennarben."),("Loose marginal fibres are omitted.","Lose Randfasern entfallen."))
    f.write(ch,ch,{"en":"Four-headed yucca with blade margins and a scarred woody fork.","de":"Vierköpfige Yucca mit Blatträndern und vernarbter holziger Gabel."} if s==50 else None)

if __name__=="__main__":
    rosettes(50,[list(range(1,21)),list(range(1,21)),list(range(1,21)),list(range(1,21))],[1,3,5,7,9,11,13,15,17,19],[.16,.27,.39,.52,.65,.78,.91,1.04])
    rosettes(100,[[1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,19],[1,2,3,4,5,6,7,8,9,10,11,12,13,15,16,18,20],[1,2,3,4,5,6,7,8,9,10,12,14,15,16,17,19],[1,2,3,4,5,6,7,8,9,11,12,13,15,16,17,18,20]],[1,4,7,10,13,16,19],[.23,.42,.61,.80,.99])
    rosettes(200,[[1,2,3,4,6,7,8,10,12,14,16,18],[1,2,4,5,7,9,10,12,14,16,18],[1,2,3,4,6,7,9,11,13,15,17],[1,3,4,5,6,8,10,12,14,16,17,19]],[2,7,12,17],[.31,.61,.94])
    rosettes(500,[[1,3,4,6,7,10,12,15,17],[1,2,5,7,9,13,16,18],[1,2,4,7,8,11,14,17],[1,3,5,6,8,12,16,17]],[],[.48,.93])
