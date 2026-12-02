"""🌳 Honey locust with open boughs, divided sprays and hanging ribbon pods."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-20-study"
SLUG="honey-locust"
BOUGHS=[((1.44,5.96,.77),(3.04,7.94,1.94),(4.43,8.94,3.31),(2.22,9.78,2.11)),((-.82,5.85,1.49),(-1.6,7.70,3.31),(-2.19,8.62,5.02),(-1.86,9.49,2.3)),((-1.44,5.96,-.73),(-3.16,7.94,-1.84),(-4.52,8.98,-3.18),(-2.2,9.76,-2.0)),((.76,5.77,-1.49),(1.37,7.55,-3.37),(1.82,8.52,-5.01),(1.86,9.22,-2.42))]


def gleditsia(s,sprays,pods,leaflets):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.161,100:.134,200:.092,500:.065}[s])
    f.stack("basal-ribs","root-plate",[(0,0,.47,.42,3),(.46,.005,.30,.29,3)],"brown-black","honey-locust-bark",1)
    f.stack("dark-stem","trunk",[(.36,0,.30,.29,3),(1.47,-.035,.25,.246,3),(3.12,.03,.225,.213,3)],"brown-black","honey-locust-bark",1.3)
    for i,(a,b,ra,rb) in enumerate([((.03,3,.02),(-.12,6.5,.08),.227,.17),((-.12,6.5,.08),(-.05,10,-.06),.17,.109),((-.05,10,-.06),(.08,14.18,.06),.109,.041)],1):
        f.path("leader-"+str(i),"leader-"+str(i),[(*a,ra),(*b,rb)],"burnt-orange-flat","honey-locust-bark-young",1.45,slender=True)
    for i,(a,b,tip,high) in enumerate(BOUGHS,1):
        k=str(i);x,y,z=tip;u,v,w=high
        for j,(start,end,ra,rb) in enumerate([((.025,3.12,.02),a,.18,.137),(a,b,.137,.084),(b,tip,.084,.041)],1):
            limb="main-"+k+("" if j==1 else "-"+str(j))
            f.path("branch-"+k+"-"+str(j),limb,[(*start,ra),(*end,rb)],"burnt-orange-flat","honey-locust-wood",1.52,slender=True)
        f.path("riser-"+k,"riser-"+k,[(*a,.115),((u+a[0])*.5,v-1.42,(w+a[2])*.5,.087),(*high,.044)],"brown-black","honey-locust-wood",1.64,slender=True)
        fol="main-"+k+"-3" if s==500 else "fol-main-"+k
        f.orb("outer-spray-"+k,fol,tip,(1.02,1.10,1.11),"mustard-flat" if i%2 else "teal-flat","honey-locust-leaf-shade",2+i*.08,steps=12 if s<=100 else 8)
        f.orb("airy-cluster-"+k,"fol-riser-"+k,(u,v+.49,w),(1.49,1.55,1.41),"teal-flat","honey-locust-leaf-shade",2.3+i*.085,steps=12 if s<=100 else 8)
        if i in sprays:
            for j in range(leaflets):
                px=x+(j-(leaflets-1)/2)*.24;py=y+.35+(j%2)*.16
                f.slab(f"leaflet-{i}-{j}",fol,[(px-.12,py-.10),(px-.08,py+.065),(px+.13,py+.22),(px+.14,py+.057),(px+.02,py-.07)],z+.91,z+.945,"cream" if j%3==0 else "mustard-flat","honey-locust-leaf-sun",3.3)
        if i in pods:
            f.slab("ribbon-pod-"+k,fol,[(x-.22,y-.66),(x-.12,y-.81),(x-.16,y-1.13),(x+.052,y-1.29),(x+.135,y-1.22),(x-.057,y-1.06),(x-.027,y-.80),(x-.16,y-.62)],z+.27,z+.32,"burnt-orange-flat","honey-locust-wood",2.94)
    for i,(x,y,z,rx,ry,rz) in enumerate([(2.17,10.48,-.43,1.73,1.61,1.67),(-2.09,11.67,.51,1.75,1.60,1.59)],1):
        k=str(i);bone="upper-"+k if s==500 else "fol-upper-"+k
        f.orb("inner-spray-"+k,bone,(x,y,z),(rx,ry,rz),"mustard-flat","honey-locust-leaf-sun",2.8,steps=12 if s<=100 else 8)
    f.orb("central-spray","leader-3",(.15,12.76,.10),(1.84,1.49,1.65),"teal-flat","honey-locust-leaf-shade",2.96,steps=12 if s<=100 else 8)
    f.orb("high-crown","leader-3",(-.15,13.89,-.42),(1.18,1.11,1.21),"mustard-flat","honey-locust-leaf-sun",2.98,steps=12 if s<=100 else 8)
    ch=decisions(("Open honey locust carrying flat spiral pods.","Locker verzweigte Gleditschie mit flachen gedrehten Hülsen."),("Four arched scaffold limbs leave gaps below the small sprays.","Vier gewölbte Gerüstäste lassen Lücken unter den kleinen Laubgruppen."),(f"{len(sprays)} printed sprays and {len(pods)} hanging pods.",f"{len(sprays)} bedruckte Laubgruppen und {len(pods)} hängende Hülsen."),("Finer leaf serrations are omitted.","Feine Blattzähnung entfällt."))
    f.write(ch,ch,{"en":"Open honey locust, divided foliage and hanging ribbon pods.","de":"Lockere Gleditschie mit geteiltem Laub und hängenden Bandhülsen."} if s==50 else None)


if __name__=="__main__":
    gleditsia(50,[1,2,3,4],[1,2,3,4],5)
    gleditsia(100,[1,2,4],[1,3],3)
    gleditsia(200,[1,3],[2],2)
    gleditsia(500,[],[],0)
