"""🫐 Rowan with hanging berry corymbs and paired leaflets."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-25-study"
SLUG="rowan"
CORYMBS=[(2.22,4.59,.91,.86,1.02),(-2.14,4.53,.92,.95,1.03),(-.19,5.36,-2.11,1.03,.79),(.56,5.86,1.99,1.04,.91),(-1.49,6.63,-.98,1.12,1.07),(1.24,7.24,-.98,1.11,1.04),(-.74,8.22,.93,.97,.94),(.91,8.71,.40,.91,.89),(-.33,9.10,-.66,.86,.81)]

def berries(s,clusters,dots,sprays):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.105,100:.083,200:.061,500:.04}[s])
    f.stack("flared-foot","root-plate",[(0,0,.26,.23,3),(.22,.012,.16,.15,3),(.47,.004,.136,.128,3)],"brown-black","rowan-bark",1)
    f.stack("slender-stem","trunk",[(.36,0,.15,.142,3),(1.35,.025,.13,.126,3),(2.57,.008,.105,.097,3)],"brown-black","rowan-bark",1.3)
    f.path("main-leader","leader",[(0,2.48,0,.113),(-.037,4.56,-.014,.095),(.016,6.09,0,.082)],"burnt-orange-flat","rowan-bark-young",1.4,slender=True)
    f.path("upper-leader","leader" if s==500 else "leader-top",[(.012,5.94,0,.087),(.036,7.82,.017,.062),(-.008,9.17,0,.035)],"burnt-orange-flat","rowan-bark-young",1.5,slender=True)
    for i,(x,y,z,rx,rz) in enumerate(CORYMBS,1):
        limb="limb-"+str(i);leaf="fol-"+str(i) if s!=500 else "leader";base=f.rest[limb]["o"]
        f.path("ascending-arm-"+str(i),limb if s!=500 else "leader",[(*base,.108),(x*.59,y-.73,z*.57,.074),(x,y,z,.04)],"brown-black","rowan-wood",1.65,slender=True)
        f.orb("pinnate-cloud-"+str(i),leaf,(x,y,z),(rx,.9 if i>6 else 1.1,rz),"teal-flat" if i%3!=1 else "mustard-flat","rowan-leaf-sun",2+.05*i,steps=12 if s<=100 else 8)
        if i in clusters:
            px=x+.32*rx;pz=z+.63*rz
            f.path("fruit-stalk-"+str(i),leaf,[(x,y+.16,z,.052),(px,y-.19,pz,.042),(px+.04,y-.42,pz+.03,.027)],"brown-black","rowan-bark-young",3,slender=True)
            for k,(du,dv,dh,r) in enumerate(dots):
                f.orb(f"berry-{i}-{k}",leaf,(px+du,y-.43+dh,pz+dv),(r,r*.97,r*.98),"burnt-orange-flat","rowan-berry",3.1+k*.01,steps=8)
        if i in sprays:
            px=x-.40*rx;pz=z+.64*rz
            f.path("leaf-rachis-"+str(i),leaf,[(px,y-.27,pz,.026),(px+.51,y+.4,pz,.018)],"cream","rowan-leaf-shade",3.15,slender=True)
            for j in range(3):
                u=px+j*.14;v=y-.23+j*.17
                for side in (-1,1):
                    f.slab(f"leaflet-{i}-{j}-{int(side>0)}",leaf,[(u,v),(u+side*.13,v+.20),(u+side*.27,v+.24),(u+side*.22,v+.10)],pz-.02,pz+.035,"mustard-flat","rowan-leaf-sun",3.2)
    ch=decisions(("Rowan carries hanging berry bunches beneath pinnate foliage.","Eberesche mit hängenden Beerendolden unter gefiedertem Laub."),("Nine ascending branches surround one slender leader.","Neun ansteigende Äste umgeben einen schlanken Leittrieb."),(f"{len(clusters)} berry bunches and {len(sprays)} compound leaf prints.",f"{len(clusters)} Beerendolden und {len(sprays)} Fiederblattmotive."),("Individual fruit scars are omitted.","Einzelne Fruchtnarben entfallen."))
    f.write(ch,ch,{"en":"Rowan berries and paired leaflets in relief.","de":"Vogelbeeren und paarige Fiederblättchen im Relief."} if s==50 else None)

if __name__=="__main__":
    berries(50,[1,2,3,4,5,6,7,8,9],[(-.13,0,0,.13),(.10,.06,-.02,.16),(-.05,.10,-.17,.145),(.16,-.02,-.16,.128)], [1,2,3,4,5,6,7,8,9])
    berries(100,[1,2,3,4,5,6,7,8,9],[(-.12,0,0,.14),(.12,.05,-.03,.15),(.01,.08,-.16,.14)],[1,3,5,7,9])
    berries(200,[1,2,3,4,5,7,8],[(-.09,0,0,.17),(.11,.04,-.10,.16)],[2,5])
    berries(500,[1,2,4,7],[(.02,.02,-.05,.20)],[])
