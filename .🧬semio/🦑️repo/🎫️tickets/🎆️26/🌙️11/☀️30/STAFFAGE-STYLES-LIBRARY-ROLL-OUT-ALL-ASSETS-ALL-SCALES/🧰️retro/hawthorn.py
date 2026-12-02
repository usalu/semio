"""🌸 Thorn spurs and flecked blossom over a low, seven-way hawthorn fork."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-20-study"
SLUG="hawthorn"
FORK=[((1.06,2.38,.22),(2.43,3.38,.79),(.77,1.08,.94)),((.76,2.18,.88),(1.13,3.52,1.92),(1.24,1.27,1.07)),((-.71,2.28,.69),(-1.91,3.37,1.56),(1.14,1.2,1.25)),((-1.03,2.09,-.42),(-2.31,3.73,-.28),(.88,1.24,1.06)),((-.33,2.37,-.91),(-.12,3.45,-2.16),(1.14,1.18,.84)),((.66,2.52,-.72),(1.45,3.77,-1.58),(1.27,1.22,1.20)),((-.28,3.28,.37),(-.17,4.81,1.02),(1.48,1.19,1.33))]


def maytree(s,spurs,blossoms):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.105,100:.081,200:.061,500:.04}[s])
    f.stack("basal-foot","root-plate",[(0,.02,.28,.25,3),(.32,.04,.18,.17,3)],"brown-black","hawthorn-bark",1)
    f.stack("twisted-stool","trunk",[(.24,.04,.19,.175,3),(.52,-.045,.17,.16,3),(.96,.06,.147,.14,3),(1.42,.14,.12,.124,3)],"burnt-orange-flat","hawthorn-bark",1.3)
    for i,(elbow,tip,r) in enumerate(FORK,1):
        bone="trunk" if s==500 else "limb-"+str(i); leaf="trunk" if s==500 else "fol-"+str(i)
        x,y,z=tip;u,v,w=elbow;rx,ry,rz=r
        f.path("thorn-bough-"+str(i),bone,[(.10,1.18,0,.115),(*elbow,.092),(x*.91,y-.29,z*.94,.061),(*tip,.032)],"brown-black","hawthorn-wood",1.42,slender=True)
        if i in spurs:
            f.path("thorn-spur-"+str(i),bone,[(u,v,w,.036),(u+.33,v+.14,w-.12,.023),(u+.43,v+.38,w-.18,.004)],"burnt-orange-flat","hawthorn-bark-young",1.6,slender=True)
        f.orb("thorn-crown-"+str(i),leaf,tip,r,"teal-flat" if i%3 else "mustard-flat","hawthorn-leaf-shade",2+i*.055,steps=12 if s<=100 else 8)
        f.orb("scallop-"+str(i),leaf,(x-.19*rx,y+.27*ry,z+.23*rz),(.71*rx,.67*ry,.72*rz),"mustard-flat" if i%2 else "teal-flat","hawthorn-leaf-sun",2.05+i*.055,steps=8)
        for j,(a,b) in enumerate(blossoms):
            f.orb(f"may-flower-{i}-{j}",leaf,(x+a*rx,y+b*ry,z+.86*rz),(.075,.067,.039),"cream","hawthorn-leaf-sun",3.1,steps=8)
    f.orb("dense-inner-crown","trunk" if s==500 else "fol-core",(.13,3.73,-.24),(1.66,1.55,1.59),"teal-flat","hawthorn-leaf-shade",2.2,steps=12 if s==50 else 8)
    ch=decisions(("Gnarled hawthorn in cream mayflower flecks.","Knorriger Weißdorn mit cremefarbenen Blütentupfen."),("Seven crooked forks carry the uneven domed outline.","Sieben krumme Gabeläste tragen die unregelmäßige Kuppel."),(f"{len(spurs)} visible thorns and {len(blossoms)} bloom flecks per crown.",f"{len(spurs)} sichtbare Dornen und {len(blossoms)} Blütentupfen pro Kronenteil."),("Individual flower stamens are omitted.","Einzelne Staubblätter entfallen."))
    f.write(ch,ch,{"en":"Blossoming thorn at the edge of a hedge.","de":"Blühender Weißdorn am Heckenrand."} if s==50 else None)


if __name__=="__main__":
    maytree(50,[1,2,3,4,5,6,7],[(-.26,.32),(-.14,.42),(.18,.22),(.27,.30)])
    maytree(100,[1,3,5,6],[(-.2,.31),(.20,.25)])
    maytree(200,[1,4,6],[(.16,.27)])
    maytree(500,[],[])
