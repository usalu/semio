"""🪴 Upright banded Sansevieria swords planted in glazed stoneware."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-27-study"
SLUG="snake-plant"
BLADES=[(.141,-.128,.66,.029),(.257,.103,.52,.034),(-.066,-.142,.60,.031),(.035,-.060,.43,.027),(-.195,.112,.62,.032),(-.145,.273,.48,.034),(-.126,-.059,.56,.030),(.098,.184,.60,.030),(.239,.168,.46,.032),(-.075,.096,.50,.029)]

def swords(s,shown,bands,edge):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.009,100:.007,200:.005,500:.0035}[s])
    f.stack("stoneware","pot",[(0,0,.088,.087,3),(.013,0,.093,.092,3),(.187,0,.110,.109,3),(.222,0,.110,.109,3),(.228,0,.104,.104,3)],"burnt-orange-flat","glazed-stoneware",1)
    f.stack("glazed-lip","pot",[(.202,0,.109,.109,3),(.205,0,.115,.114,3),(.224,0,.115,.114,3),(.229,0,.107,.106,3)],"mustard-flat","glazed-stoneware",1.3)
    f.orb("soil","pot",(0,.226,0),(.103,.011,.102),"brown-black","potting-compost",1.5,steps=12 if s<=100 else 8)
    for i in shown:
        dx,dz,h,w=BLADES[i-1];leaf=f"leaf-{i:02}";rig=f.rest[leaf];bone=leaf if s<=100 else "pot"
        x,y,z=rig["o"];ux,uy,uz=rig["u"];sx,sy,sz=rig["w"];vx,vy,vz=rig["v"]
        def centre(t):
            bow=.042*t*(1-t)
            return (x+dx*h*t+vx*bow,y+uy*h*t,z+dz*h*t+vz*bow)
        sections=[f.section(bone,centre(t),ww*w,th,3,rig["w"],rig["v"]) for t,ww,th in [(0,.25,.006),(.12,.78,.009),(.34,1,.010),(.63,.91,.008),(.81,.64,.006),(.94,.26,.004),(1,.028,.001)]]
        f._loft("sword-"+str(i),bone,sections,"teal-flat" if i%4!=3 else "mustard-flat","sansevieria-leaf",2+i*.05,"body",kit.VIEWS,True,{})
        if i in edge:
            stations=[]
            for t,ww in [(.10,.71),(.34,.95),(.63,.85),(.83,.56),(.96,.15)]:
                px,py,pz=centre(t);stations.append((px+sx*w*ww,py+sy*w*ww,pz+sz*w*ww,.0028))
            f.path("gold-edge-"+str(i),bone,stations,"mustard-flat","sansevieria-leaf",2.01+i*.05,slender=True)
        for j,t in enumerate(bands):
            px,py,pz=centre(t)
            f.path(f"mottle-{i}-{j}",bone,[(px-.55*w*sx+.008*vx,py-.005,pz-.55*w*sz+.008*vz,.0032),(px+.007*vx,py+.005,pz+.007*vz,.0042),(px+.54*w*sx+.008*vx,py+.006,pz+.54*w*sz+.008*vz,.0028)],"cream" if j%3==0 else "mustard-flat","sansevieria-leaf",2.03+i*.05,slender=True)
    ch=decisions(("Potted snake plant with variegated sword-shaped leaves.","Getopfter Bogenhanf mit panaschierten schwertförmigen Blättern."),("Three upright fans emerge from one glazed pot.","Drei aufrechte Fächer wachsen aus einem glasierten Topf."),(f"{len(shown)} distinct swords with {len(bands)} transverse bands each.",f"{len(shown)} einzelne Schwerter mit je {len(bands)} Querstreifen."),("The fine wax bloom is omitted.","Der feine Wachsüberzug entfällt."))
    f.write(ch if s!=500 else None,ch,{"en":"Striped snake plant in ochre-rimmed stoneware.","de":"Gestreifter Bogenhanf in Steinzeug mit ockergelbem Rand."} if s==50 else None)

if __name__=="__main__":
    swords(50,list(range(1,11)),[.24,.35,.47,.59,.72],[1,2,3,4,5,6,7,8,9,10])
    swords(100,list(range(1,11)),[.30,.48,.68],[1,2,3,5,6,8,9])
    swords(200,[1,2,3,5,6,7,8,9,10],[.39,.63],[1,3,5,8])
    swords(500,[1,2,3,5,6,8,9],[],[1,5])
