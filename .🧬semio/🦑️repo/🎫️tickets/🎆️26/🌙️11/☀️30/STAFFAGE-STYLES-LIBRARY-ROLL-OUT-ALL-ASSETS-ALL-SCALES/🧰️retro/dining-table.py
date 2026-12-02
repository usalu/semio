"""🍽️ Extending oak dining table with tapered brass-shod legs and bookmatched veneer."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-33-study"

def extension(s,parquet,bolts,shoes):
    f=Fig("dining-table","🛋️furniture/dining-table",s,pen={50:.035,100:.027,200:.020,500:.014}[s])
    oak="oak-timber"
    for side,bone,xa,xb,legx,endx,direction in [("left","top-left",0,.799,.135,.159,1),("right","top-right",.801,1.600,1.465,1.441,-1)]:
        cap=[(xa,.729),(xa+.014,.721),(xb-.010,.721),(xb,.728),(xb,.748),(xa+.007,.750),(xa,.746)]
        f.slab("oak-top-"+side,bone,cap,-.450,.450,"mustard-flat",oak,2.50)
        for edge,z0,z1 in [("front",-.450,-.447),("rear",.447,.450)]:
            f.slab("dark-edge-"+side+"-"+edge,bone,[(xa+.002,.725),(xb-.002,.725),(xb-.002,.733),(xa+.002,.733)],z0,z1,"burnt-orange-flat",oak,2.52)
        f.slab("end-apron-"+side,bone,[(endx-.015,.614),(endx+.015,.614),(endx+.015,.706),(endx-.015,.706)],-.377,.377,"burnt-orange-flat",oak,2.15)
        for tag,z in [("near",-.374),("far",.374)]:
            sol=sorted((endx,endx+direction*.631));x0,x1=sol
            f.slab("side-apron-"+side+"-"+tag,bone,[(x0,.614),(x1,.614),(x1,.698),(x0,.698)],z-.015,z+.015,"burnt-orange-flat",oak,2.21)
            f.stack("taper-leg-"+side+"-"+tag,bone,[(.002,legx-.010*direction,.022,.023,6),(.100,legx-.008*direction,.024,.024,6),(.602,legx,.034,.034,6),(.718,legx,.035,.035,6)],"teal-flat",oak,2.23,zc=z)
            if shoes:f.stack("shoe-"+side+"-"+tag,bone,[(0,legx-.010*direction,.022,.023,6),(.056,legx-.009*direction,.024,.024,6)],"mustard-flat",oak,2.29,zc=z)
            f.slab("slide-"+side+"-"+tag,bone,[(x0,.643),(x1,.643),(x1,.669),(x0,.669)],z-.005,z+.005,"brown-black","steel-slides",2.18)
            if bolts:f.orb("fixing-"+side+"-"+tag,bone,(endx+.042*direction,.653,z+(-.016 if z<0 else .016)),(.005,.005,.003),"mustard-flat","steel-slides",2.31,steps=8)
        for j,offset in enumerate(parquet):
            x=(xa+.084+offset) if direction==1 else (xb-.084-offset)
            for tag,sign in [("near",-1),("far",1)]:
                f.path(f"chevron-{side}-{tag}-{j}",bone,[(x,.749,0,.0020),(x+.062*direction,.749,sign*.172,.0022),(x+.132*direction,.749,sign*.373,.0017)],"burnt-orange-flat",oak,2.59,slender=True)
    f.slab("stored-leaf","leaf",[(.501,.705),(1.099,.705),(1.099,.720),(.501,.720)],-.449,.449,"mustard-flat",oak,2.36)
    f.slab("centre-carriage","frame",[(.297,.654),(1.302,.654),(1.302,.682),(.297,.682)],-.031,.031,"brown-black","steel-slides",2.13)
    for j,x in enumerate([.599,.999]):
        f.slab("lift-saddle-"+str(j),"leaf",[(x-.019,.679),(x+.019,.679),(x+.028,.690),(x+.028,.706),(x-.028,.706),(x-.028,.690)],-.116,.116,"brown-black","steel-slides",2.20)
    ch=decisions(("Extending oak table with two moving half tops and a stored central leaf.","Ausziehbarer Eichentisch mit zwei beweglichen Plattenhälften und eingelegter Mittelplatte."),("Tapered teal legs, rust aprons and mustard veneer retain the closed and extended silhouettes.","Petrolfarbene konische Beine, rostrote Zargen und ockerfarbenes Furnier prägen geschlossene und ausgezogene Form."),(f"{len(parquet)} matched grain chevrons per top half.",f"{len(parquet)} gespiegelte Furnierwinkel pro Plattenhälfte."),("Concealed screw threads are omitted.","Verdeckte Gewindegänge entfallen."))
    f.write(ch,ch,{"en":"Bookmatched timber extension table.","de":"Ausziehtisch mit gespiegeltem Furnierbild."} if s==50 else None)

if __name__=="__main__":
    extension(50,[.012,.105,.198,.291,.384,.477,.570],True,True)
    extension(100,[.041,.173,.305,.437,.569],True,True)
    extension(200,[.095,.291,.487],False,True)
    extension(500,[.210],False,False)
