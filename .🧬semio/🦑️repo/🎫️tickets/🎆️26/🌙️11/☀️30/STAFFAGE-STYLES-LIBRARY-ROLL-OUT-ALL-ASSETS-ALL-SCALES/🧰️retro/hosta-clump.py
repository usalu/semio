"""🌱 Folded hosta blades rising in three rings from four compact shoots."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-21-study"
SLUG="hosta-clump"
BLADES=[(.290,.111,.259),(.282,.117,.23),(.291,.121,.25),(.279,.119,.23),(.290,.114,.221),(.291,.121,.256),(.278,.112,.233),(.292,.12,.246),(.28,.116,.23),(.288,.109,.218),(.302,.112,.31),(.292,.108,.281),(.30,.117,.319),(.298,.11,.281),(.302,.111,.311),(.29,.103,.27),(.302,.113,.316),(.295,.106,.29),(.302,.102,.31),(.282,.10,.291),(.28,.101,.30),(.27,.094,.291),(.28,.096,.303),(.27,.093,.29),(.27,.092,.298)]


def plantain(s,shown,striped,fold):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.023,100:.019,200:.015,500:.01}[s])
    for i,(x,z) in enumerate([(.022,-.013),(-.012,-.015),(-.019,.021),(.018,.014)],1):
        f.stack("neck-"+str(i),"shoot-"+str(i),[(0,x,.011,.014,3),(.032,x,.021,.022,3),(.065,x,.011,.013,3)],"burnt-orange-flat","hosta-petiole",1,zc=z)
    for i in shown:
        length,width,pet=BLADES[i-1];k=f"{i:02}";blade="blade-"+k
        pet=f.rest["petiole-"+k]["length"]+.002
        f.limb("leaf-stalk-"+k,"petiole-"+k,[(0,0,.009,.009,3),(.64*pet,.003,.008,.01,3),(pet,.002,.006,.009,3)],"mustard-flat","hosta-petiole",1.3,slender=True)
        stations=[(0,0,.004,.058),(.11,.009,.011,.68),(.24,.027,.014,.99),(.42,.039,.017,1.),(.64,.031,.013,.78),(.80,.013,.01,.51),(1,-.016,.002,.018)]
        if s>=200:stations=[stations[j] for j in (0,1,3,4,6)]
        f.limb("corded-blade-"+k,blade,[(t*length,v*fold,h,w*width,3) for t,v,h,w in stations],"mustard-flat" if i in (3,8,13,16,19,23) else "teal-flat","hosta-blade",2+i*.031)
        if i in striped:
            f.limb("variegated-stripe-"+k,blade,[(0,.006,.002,.003,2),(length*.26,.045,.003,.010,3),(length*.47,.055,.003,.014,3),(length*.72,.033,.003,.008,3),(length*.95,-.004,.002,.001,2)],"cream","hosta-blade",2.011+i*.031,role="detail",slender=True)
    ch=decisions(("Cream-striped plantain lily with broad folded hearts.","Cremegestreifte Funkie mit breit gefalteten Herzblättern."),("Overlapping low and upright ranks grow from four necks.","Flache und aufrechte Blattkränze wachsen aus vier Triebhälsen."),(f"{len(shown)} stalked blades and {len(striped)} pale midstripes.",f"{len(shown)} gestielte Spreiten und {len(striped)} helle Mittelstreifen."),("Secondary veins are omitted.","Sekundäradern entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Folded variegated hosta foliage.","de":"Gefaltetes panaschiertes Funkienlaub."} if s==50 else None)


if __name__=="__main__":
    plantain(50,list(range(1,26)),[1,2,4,5,6,8,10,11,13,14,16,18,19,21,23,25],1)
    plantain(100,list(range(1,26)),[1,4,6,9,13,16,18,21,24],.94)
    plantain(200,[1,2,3,4,5,6,7,8,9,10,11,13,15,16,18,19,21,23,25],[1,8,16,21],.85)
    plantain(500,[1,3,4,5,6,8,9,10,11,13,16,19,21,23,25],[],.77)
