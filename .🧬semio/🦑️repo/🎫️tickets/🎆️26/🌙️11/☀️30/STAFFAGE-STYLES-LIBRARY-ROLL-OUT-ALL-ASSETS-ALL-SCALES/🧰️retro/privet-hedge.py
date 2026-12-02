"""🌿 Close-clipped privet with paired oval leaves on an eight-stool hedge."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-25-study"
SLUG="privet-hedge"


def ligustrum(s,stems,prints):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.026,100:.020,200:.015,500:.010}[s])
    f.stack("mulch-bed","root-plate",[(0,0,2,.366,14),(.034,0,1.98,.361,14)],"brown-black","bark-mulch",1)
    for i,(x,dy) in enumerate([(-1.75,-.027),(-1.25,-.016),(-.75,-.008),(-.25,0),(.25,-.012),(.75,-.005),(1.25,-.014),(1.75,-.024)],1):
        k=str(i);lo="stem-"+k;b=lo if s==500 else "block-"+k
        f.stack("low-stem-"+k,lo,[(.021,x,.035,.032,3),(.22,x+.006,.021,.020,3),(.29,x+.006,.021,.018,3)],"burnt-orange-flat","privet-bark",1.3)
        f.stack("evergreen-wall-"+k,b,[(.182,x,.232,.311,12),(.28,x,.249,.368,12),(1.72+dy,x,.25,.374,12),(1.92+dy,x,.241,.347,12),(2+dy,x,.214,.292,12)],"teal-flat","privet-leaf",2.0+i*.019)
        if i in stems:
            f.slab("trimmed-top-"+k,b,[(x-.24,1.69+dy),(x-.24,1.88+dy),(x-.209,1.98+dy),(x+.207,1.98+dy),(x+.233,1.91+dy),(x+.22,1.81+dy),(x+.05,1.83+dy),(x-.071,1.75+dy)],.314,.348,"mustard-flat","privet-leaf",2.25)
        for j,(u,v) in enumerate(prints):
            px=x+u;py=v+dy
            for sign in (-1,1):
                f.slab(f"opposite-leaf-{i}-{j}-{int(sign>0)}",b,[(px,py),(px+sign*.025,py+.058),(px+sign*.078,py+.086),(px+sign*.107,py+.089),(px+sign*.098,py+.052),(px+sign*.055,py+.018)],.371,.376,"mustard-flat" if j%2 else "cream","privet-leaf",2.71,role="detail")
    ch=decisions(("Close-clipped privet wall with paired oval leaf prints.","Dicht geschnittene Ligusterwand mit paarweisen ovalen Blattdrucken."),("Eight stools support a flat continuous top and a short open base.","Acht Stöcke tragen eine durchgehende flache Oberkante über dem kurzen offenen Fuß."),(f"{len(stems)} highlighted bays with {len(prints)} printed leaf pairs per bay.",f"{len(stems)} belichtete Abschnitte mit je {len(prints)} gedruckten Blattpaaren."),("Small berries are omitted.","Kleine Beeren entfallen."))
    f.write(ch,ch,{"en":"Eight-stool privet hedge with paired leaf markings.","de":"Achtstöckige Ligusterhecke mit paarigen Blattzeichen."} if s==50 else None)


if __name__=="__main__":
    ligustrum(50,[1,2,3,4,5,6,7,8],[(-.10,.58),(.09,.88),(-.05,1.17),(.11,1.47)])
    ligustrum(100,[1,3,4,5,7,8],[(-.074,.75),(.07,1.35)])
    ligustrum(200,[1,3,5,7],[(.011,1.07)])
    ligustrum(500,[2,6],[])
