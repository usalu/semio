"""🌳 Lombardy poplar with tightly ascending forked boughs and diamond leaf prints."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-22-study"
SLUG="lombardy-poplar"
TOURS=[("1e",2.3,1.27,5.80,.31,.89,3.55),("1n",4,-.18,7.22,1.18,.87,3.41),("1w",3.1,-1.30,6.81,-.34,.92,3.65),("1s",4.8,.26,8.16,-1.20,.86,3.37),("2e",5.3,.67,8.71,1.06,.87,3.56),("2n",7,-.90,10.14,.67,.85,3.47),("2w",6.1,-.63,9.72,-1.09,.86,3.60),("2s",7.8,.98,11.08,-.63,.88,3.44),("3e",8.6,.90,11.73,.51,.80,3.58),("3n",10.3,-.41,13.18,.87,.79,3.51),("3w",9.4,-.94,12.72,-.50,.79,3.66),("3s",11.1,.40,14.11,-.87,.77,3.47),("4e",12.2,.20,15.05,.77,.73,3.56),("4n",13.9,-.72,16.53,.23,.70,3.43),("4w",13,-.26,16.03,-.83,.72,3.59),("4s",14.77,.72,17.44,-.28,.69,3.46)]


def poplar(s,lit,prints):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.18,100:.14,200:.105,500:.073}[s])
    f.stack("butt-foot","root-plate",[(0,0,.49,.45,3),(.42,0,.32,.29,3)],"brown-black","poplar-bark",1)
    for i,(lo,hi,r0,r1) in enumerate([(.32,6.36,.32,.23),(6.24,12.39,.23,.164),(12.23,18.48,.165,.102),(18.25,23.44,.106,.045)],1):
        f.stack("stem-"+str(i),"trunk-"+str(i),[(lo,.014,r0,r0*.92,3),(hi,-.022,r1,r1*.93,3)],"burnt-orange-flat","poplar-bark",1.3)
    for i,(k,h,x,y,z,w,l) in enumerate(TOURS):
        b="fol-"+k
        f.path("upswept-fork-"+k,"br-"+k,[(.01,h,.014,.123),(.68*x,h+.59*(y-h),z*.63,.083),(x,y+.22,z,.047)],"brown-black","poplar-wood",1.6,slender=True)
        f.stack("lance-crown-"+k,b,[(y-.59,x*.76,.39*w,.36*w,3),(y+.21,x*.91,.78*w,.72*w,3),(y+.44*l,x,w,w,3),(y+.76*l,x*.98,.71*w,.68*w,3),(y+l,x*.86,.11*w,.10*w,3)],"mustard-flat" if i in lit else "teal-flat","poplar-leaf",2+i*.041,zc=z)
        if i in prints:
            for j,(u,v) in enumerate([(-.18,.36),(.11,.51)] if s==50 else [(.03,.46)]):
                px=x+u;py=y+v*l
                f.slab(f"diamond-leaf-{i}-{j}",b,[(px-.018,py-.13),(px-.15,py+.06),(px-.19,py+.16),(px+.01,py+.35),(px+.17,py+.13),(px+.025,py-.10)],z+.52*w,z+.88*w,"cream","poplar-leaf",3.2)
    for k,b,y,rx,ry in [("upper","trunk-4",20.32,1.18,2.52),("tip","fol-top",23.14,.87,2.66)]:
        f.stack("central-pencil-"+k,b,[(y-ry,.012,.27*rx,.27*rx,3),(y-ry*.37,.01,.89*rx,.91*rx,3),(y+.05*ry,.02,rx,.98*rx,3),(y+.63*ry,.025,.59*rx,.56*rx,3),(y+ry,.02,.061,.055,3)],"teal-flat" if k=="upper" else "mustard-flat","poplar-leaf",2.84)
    ch=decisions(("Lombardy poplar with steep ochre and teal spindles.","Säulenpappel mit steilen ockerfarbenen und petrolfarbenen Spindeln."),("Sixteen ascending forks form a narrow fastigiate crown.","Sechzehn aufsteigende Gabeln bilden die schmale Säulenkrone."),(f"{len(lit)} ochre boughs and {len(prints)} printed clusters.",f"{len(lit)} ockerfarbene Äste und {len(prints)} bedruckte Laubgruppen."),("Leaf stalk hairs are omitted.","Haare an den Blattstielen entfallen."))
    f.write(ch,ch,{"en":"Columnar poplar with diamond leaf prints.","de":"Säulenpappel mit rautenförmigen Blattdrucken."} if s==50 else None)


if __name__=="__main__":
    poplar(50,[0,3,5,7,9,12,15],list(range(16)))
    poplar(100,[0,3,5,7,9,12,15],[0,2,4,5,7,9,12,14,15])
    poplar(200,[0,3,7,9,12],[1,5,10,14])
    poplar(500,[0,7,12],[])
