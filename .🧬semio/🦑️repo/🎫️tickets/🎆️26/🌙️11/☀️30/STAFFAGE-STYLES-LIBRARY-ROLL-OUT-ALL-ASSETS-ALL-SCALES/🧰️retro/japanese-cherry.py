"""🌸 Flowering cherry with five outward vase limbs and notched blossom clusters."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-22-study"
SLUG="japanese-cherry"
FORK=[((1.50,4.34,.32),(2.93,5.81,.89),(1.36,1.08,1.28)),((.17,4.41,1.52),(.57,6.03,2.77),(1.29,1.13,1.24)),((-1.4,4.45,.57),(-2.51,5.93,.74),(1.23,1.18,1.36)),((-1.04,4.49,-1.09),(-2.24,5.93,-1.83),(1.37,1.17,1.48)),((.73,4.53,-1.34),(1.60,6.01,-2.39),(1.42,1.19,1.48))]
FLOWER=[(-.025,.10),(-.082,.16),(-.16,.14),(-.163,.086),(-.205,.075),(-.153,.014),(-.072,.002),(-.142,-.047),(-.148,-.105),(-.101,-.11),(-.082,-.15),(-.015,-.10),(.003,-.042),(.065,-.122),(.115,-.139),(.131,-.096),(.165,-.078),(.117,-.016),(.064,.002),(.16,.022),(.19,.084),(.15,.102),(.132,.137),(.064,.105),(.041,.062),(.03,.16),(-.016,.205),(-.038,.169),(-.067,.168)]


def sakura(s,prints,shade):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.106,100:.083,200:.061,500:.045}[s])
    f.stack("buttress","root-plate",[(0,0,.37,.31,3),(.35,.015,.25,.225,3)],"brown-black","cherry-bark",1)
    f.stack("single-trunk","trunk",[(.24,0,.245,.224,3),(.98,-.015,.203,.18,3),(1.96,.025,.173,.155,3)],"burnt-orange-flat","cherry-bark",1.3)
    f.path("middle-upright","up-c",[(.02,1.92,0,.147),(.34,4.90,.13,.099),(.64,7.35,.27,.046)],"brown-black","cherry-wood",1.51,slender=True)
    for i,(elbow,tip,r) in enumerate(FORK,1):
        k=str(i);x,y,z=tip;rx,ry,rz=r;stem="sc-"+k+"a";leaf=stem if s==500 else "fol-"+k
        f.path("vase-arm-"+k,stem,[(.02,1.77+i*.037,0,.137),(*elbow,.094)],"brown-black","cherry-wood",1.6,slender=True)
        f.path("flowering-tip-"+k,stem if s==500 else "sc-"+k+"b",[(*elbow,.095),(*tip,.046)],"burnt-orange-flat","cherry-bark-young",1.64,slender=True)
        f.orb("petal-mass-"+k,leaf,tip,r,"cream","cherry-blossom",2+i*.075,steps=12 if s<=100 else 8)
        f.orb("rust-petal-shadow-"+k,leaf,(x+.17*rx,y-.17*ry,z-.10*rz),(.78*rx,.76*ry,.82*rz),"burnt-orange-flat","cherry-blossom",2.01+i*.075,steps=8)
        if i in shade:
            f.orb("leaf-sprig-"+k,leaf,(x-.28*rx,y-.45*ry,z+.13*rz),(.45*rx,.37*ry,.46*rz),"teal-flat","cherry-leaf-shade",2.06+i*.075,steps=8)
        for j,(u,v) in enumerate(prints):
            px=x+u*rx;py=y+v*ry
            f.slab(f"notched-flower-{k}-{j}",leaf,[(px+a,py+b) for a,b in FLOWER],z+.89*rz,z+.91*rz,"mustard-flat","cherry-blossom",3.1)
    f.orb("heart-cluster","up-c" if s==500 else "fol-core",(.38,5.42,.19),(1.74,1.32,1.62),"burnt-orange-flat","cherry-blossom",2.43,steps=12 if s<=100 else 8)
    f.orb("top-flowering-spray","up-c" if s==500 else "fol-top",(.63,7.17,.26),(1.28,.9,1.31),"cream","cherry-blossom",2.68,steps=12 if s<=100 else 8)
    ch=decisions(("Flowering cherry with ivory petal masses and notched gold blooms.","Blütenkirsche mit elfenbeinfarbenen Wolken und eingekerbten goldenen Blüten."),("Five ascending vase limbs frame the open trunk.","Fünf vasenförmig aufsteigende Äste rahmen den offenen Stamm."),(f"{len(prints)} blossoms per crown and {len(shade)} visible leaf sprigs.",f"{len(prints)} Blütendrucke je Krone und {len(shade)} sichtbare Laubtriebe."),("Fine stamens are omitted.","Feine Staubblätter entfallen."))
    f.write(ch,ch,{"en":"Vase-shaped flowering cherry with ivory clusters.","de":"Vasenförmige Blütenkirsche mit elfenbeinfarbenen Blütengruppen."} if s==50 else None)


if __name__=="__main__":
    sakura(50,[(-.33,.26),(.02,.42),(.27,.19)],[1,2,3,4,5])
    sakura(100,[(-.24,.26),(.20,.31)],[1,3,4,5])
    sakura(200,[(.04,.38)],[1,3,5])
    sakura(500,[],[2,4])
