"""🧱 Sixteen interlocking layers of reused bricks with PET bands, corner guards and lime mortar remnants."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-64-study"
def pallet(s,oddCols,oddRows,evenCols,evenRows,deck,patches):
    f=Fig("reclaimed-brick-pallet","🧱️components/reclaimed-brick-pallet",s,pen={50:.0040,100:.0033,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    for i,z in enumerate([-.350,0,.350]):
        box("bottom-board-"+str(i),"pallet",0,1.20,0,.022,z-.050,z+.050,"burnt-orange-flat","pallet-softwood",1.01)
        for j,x in enumerate([.071,.600,1.129]):
            box("support-block-"+str(i)+str(j),"pallet",x-.071,x+.071,.022,.100,z-.050,z+.050,"mustard-flat","pallet-softwood",1.02)
    for i,x in enumerate([.071,.600,1.129]):box("transverse-board-"+str(i),"pallet",x-.071,x+.071,.100,.122,-.400,.400,"burnt-orange-flat","pallet-softwood",1.03)
    for i,(l,r) in enumerate(deck):box("deck-"+str(i),"pallet",0,1.2,.122,.144,l,r,"mustard-flat","pallet-softwood",1.04)
    for layer in range(16):
        odd=layer%2==0
        countX,countZ=(oddCols,oddRows) if odd else (evenCols,evenRows)
        lo,hi=(.080,1.120) if odd else (.120,1.120)
        left,right=(-.360,.360) if odd else (-.390,.380)
        y=.144+layer*.065
        for row in range(countZ):
            if layer in [12,14]:
                rowBone=1+int(row*6/countZ)+(6 if layer==14 else 0)
                b="course-"+str(rowBone).zfill(2)
            else:b="layer-"+str(layer+1) if layer in [13,15] else "stack"
            for col in range(countX):
                x0=lo+(hi-lo)*col/countX
                x1=lo+(hi-lo)*(col+1)/countX-.007
                z0=left+(right-left)*row/countZ
                z1=left+(right-left)*(row+1)/countZ-.007
                colr="burnt-orange-flat" if (col+row+layer)%9 else "mustard-flat"
                notch=.013 if (layer+row+col)%13==0 else .002
                f.slab("brick-"+str(layer)+"-"+str(row)+"-"+str(col),b,[(x0,y),(x1,y),(x1,y+.062-notch),(x1-notch,y+.062),(x0+.002,y+.062),(x0,y+.059)],z0,z1,colr,"clay-brick-reclaimed",1.10+layer*.001)
    for i,(x,z) in enumerate([(.078,-.392),(.078,.390),(1.122,-.392),(1.122,.390)]):
        innerX=.055 if x<.2 else -.055
        innerZ=.055 if z<0 else -.055
        box("end-guard-"+str(i),"corners",x-.0015,x+.0015,.144,1.184,min(z,z+innerZ),max(z,z+innerZ),"cream","pp-corner",1.18)
        box("side-guard-"+str(i),"corners",min(x,x+innerX),max(x,x+innerX),.144,1.184,z-.0015,z+.0015,"cream","pp-corner",1.18)
    for j,y in enumerate([.404,.924]):
        for k,z in enumerate([-.394,.393]):box("strap-side-"+str(j)+str(k),"straps",.077,1.124,y,y+.019,z,z+.001,"teal-flat","pet-strap",1.21)
        for k,x in enumerate([.076,1.124]):box("strap-end-"+str(j)+str(k),"straps",x,x+.001,y,y+.019,-.394,.394,"teal-flat","pet-strap",1.21)
    for i,(x,z,w) in enumerate(patches):f.slab("mortar-remnant-"+str(i),"layer-16",[(x,1.180),(x+w,1.180),(x+w*.82,1.187),(x+w*.24,1.185)],z,z+.024,"cream","lime-mortar-remnant",1.23)
    ch=decisions(("Reclaimed clay bricks stacked crosswise in sixteen courses.","Wiedergewonnene Vollziegel in sechzehn gekreuzten Lagen."),("Two horizontal bands pass over four edge guards, with mortar scars on the top course.","Zwei horizontale Bänder laufen über vier Kantenschoner, oben sind Mörtelreste sichtbar."),(f"{oddCols*oddRows} drawn blocks in each longitudinal course.",f"{oddCols*oddRows} gezeichnete Blöcke je Längslage."),("Fine clay pores are omitted.","Einzelne Tonporen entfallen."))
    f.write(ch,ch,{"en":"Pallet of reclaimed bricks.","de":"Palette gebrauchter Vollziegel."} if s==50 else None)
if __name__=="__main__":
    pallet(50,4,6,8,3,[(-.400,-.255),(-.203,-.103),(-.072,.072),(.103,.203),(.255,.400)],[(.193,-.213,.081),(.467,.124,.103),(.918,-.052,.068)])
    pallet(100,4,4,5,3,[(-.400,-.255),(-.200,-.101),(-.072,.072),(.101,.200),(.255,.400)],[(.205,-.209,.085),(.469,.121,.106)])
    pallet(200,3,3,4,2,[(-.400,-.223),(-.138,-.015),(.041,.185),(.244,.400)],[(.480,.117,.112)])
    pallet(500,2,2,3,2,[(-.400,-.183),(-.101,.102),(.183,.400)],[(.491,.111,.117)])
