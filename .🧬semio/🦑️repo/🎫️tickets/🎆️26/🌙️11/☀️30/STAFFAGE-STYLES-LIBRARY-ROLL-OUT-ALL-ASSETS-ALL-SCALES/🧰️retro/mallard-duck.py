"""🦆 Drake with a green head, white collar, curled tail and framed speculum."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-31-study"

def drake(s,prim,spec,web,ring):
    f=Fig("mallard-duck","🐕️animals/mallard-duck",s,pen={50:.008,100:.006,200:.004,500:.003}[s])
    f.run("boat-body","trunk",[(-.112,.001,.012,.017,2),(-.081,-.009,.030,.037,2),(-.039,-.021,.048,.052,2),(.013,-.024,.061,.061,2),(.065,-.024,.065,.063,2),(.111,-.024,.057,.055,2),(.151,-.023,.038,.042,2)],"mustard-flat","plumage",2)
    f.run("chestnut-breast","trunk",[(.102,-.019,.044,.048,2),(.124,-.023,.058,.055,2),(.147,-.023,.057,.051,2),(.166,-.021,.045,.037,2),(.182,-.020,.016,.018,2)],"burnt-orange-flat","plumage",2.13)
    for i,(a,b,r,w,color) in enumerate([((.105,-.019),(.148,.028),.036,.025,"burnt-orange-flat"),((.145,.021),(.139,.080),.027,.023,"teal-flat"),((.139,.075),(.148,.131),.022,.018,"teal-flat")]):
        f.path("neck-colour-"+str(i),"neck-"+str(i+1),[(a[0],a[1],0,r),((a[0]+b[0])*.5,(a[1]+b[1])*.5,0,(r+w)*.52),(b[0],b[1],0,w)],color,"plumage",2.22+i*.01,slender=True)
    f.path("ivory-collar","neck-2",[(.142,.044,0,ring),(.141,.051,0,ring*.96)],"cream","plumage",2.39,slender=True)
    f.run("green-head","head",[(.123,.133,.008,.009,2),(.137,.133,.025,.016,2),(.157,.133,.027,.019,2),(.179,.133,.024,.018,2),(.198,.128,.014,.013,2)],"teal-flat","plumage",2.4)
    f.run("spatulate-bill","head",[(.191,.125,.006,.009,3),(.201,.122,.009,.010,3),(.226,.114,.006,.011,3),(.244,.110,.006,.011,3),(.249,.109,.004,.008,3)],"mustard-flat","bill-keratin",2.53)
    f.orb("bill-nail","head",(.248,.109,0),(.002,.003,.006),"brown-black","bill-keratin",2.55,steps=8)
    f.run("tail-paddle","tail",[(-.168,.030,.006,.012,3),(-.144,.023,.009,.020,3),(-.111,.015,.013,.022,3),(-.073,.007,.015,.021,3)],"cream","plumage",1.82)
    f.slab("drake-curl","tail",[(-.100,.014),(-.128,.021),(-.145,.031),(-.151,.041),(-.147,.048),(-.137,.050),(-.130,.043),(-.138,.045),(-.143,.042),(-.140,.037),(-.126,.031),(-.101,.022)],-.004,.004,"brown-black","plumage",2.33)
    for side,sign in [("n",-1),("f",1)]:
        f.orb("eye-"+side,"head",(.179,.141,sign*.016),(.004,.004,.003),"brown-black","eye-tissue",2.56,steps=8)
        f.run("scapular-"+side,"humerus-"+side,[(-.118,.009,.003,.004,2),(-.073,.011,.011,.010,2),(-.010,.012,.019,.016,2),(.051,.008,.021,.015,2),(.097,.002,.013,.010,2)],"cream","wing-feathers",2.23,zc=sign*.040)
        f.run("folded-coverts-"+side,"forearm-"+side,[(-.066,.003,.004,.003,2),(-.027,-.004,.012,.006,2),(.022,-.011,.020,.011,2),(.064,-.015,.021,.011,2),(.091,-.019,.009,.007,2)],"mustard-flat","wing-feathers",2.25,zc=sign*.057)
        for i in prim:
            b=f"p{i}-{side}";L=f.rest[b]["length"]
            f.limb("flight-"+b,b,[(0,0,.003,.003,2),(.32*L,.001,.009,.005,3),(.72*L,.002,.007,.004,3),(L,0,.001,.001,2)],"brown-black","wing-feathers",2.27)
        for j,i in enumerate(spec):
            b=f"s{i}-{side}";L=f.rest[b]["length"]
            for name,start,end,col in [("mirror",.26,.78,"teal-flat"),("border",.78,.90,"cream")]:
                f.limb(name+"-"+b,b,[(start*L,.002,.005,.006,3),((start+end)*.5*L,.002,.007,.007,3),(end*L,.002,.006,.006,3)],col,"wing-feathers",2.35+j*.002)
        for tag,r in [("thigh",.013),("shank",.007),("tarsus",.005)]:
            b=tag+"-"+side;L=f.rest[b]["length"];f.limb("leg-"+b,b,[(-.003,0,r,r*.79,2),(.55*L,0,r*.8,r*.71,2),(L+.002,0,r*.6,r*.59,2)],"mustard-flat" if tag=="thigh" else "burnt-orange-flat","plumage" if tag=="thigh" else "scaled-skin",1.93)
        b="foot-"+side;x,y,z=f.rest[b]["o"]
        f.run("web-paddle-"+side,b,[(x-.005,y+.002,.003,.005,3),(x+.012,y,.004,.010,3),(x+.034,y-.002,.004,.016,3),(x+.052,y-.003,.003,.019,3),(x+.058,y-.004,.002,.012,3)],"burnt-orange-flat","scaled-skin",2.05,zc=z)
        if web:
            for j,off in enumerate([-.015,0,.015]):
                f.path(f"web-rib-{side}-{j}",b,[(x+.004,y+.001,z,.002),(x+.033,y-.001,z+off*.65,.0025),(x+.058,y-.004,z+off,.001)],"mustard-flat","scaled-skin",2.10,slender=True)
    ch=decisions(("Mallard drake with a dark green head and chestnut breast.","Stockentenerpel mit dunkelgrünem Kopf und kastanienbrauner Brust."),("A white collar, curled tail, spatulate bill and bordered speculum identify the drake.","Weißer Halsring, Erpellocke, Löffelschnabel und gesäumter Flügelspiegel kennzeichnen den Erpel."),(f"{len(prim)} primary feathers and {len(spec)} mirror feathers per wing.",f"{len(prim)} Hand- und {len(spec)} Spiegelfedern je Flügel."),("Individual feather barbs are omitted.","Einzelne Federäste entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Mallard with a teal speculum.","de":"Stockente mit petrolfarbenem Flügelspiegel."} if s==50 else None)

if __name__=="__main__":
    drake(50,[1,2,3,4,5],[1,2,3,4,5],True,.027)
    drake(100,[1,3,4,5],[1,3,5],True,.027)
    drake(200,[1,3,5],[2,4],False,.027)
    drake(500,[2,5],[3],False,.028)
