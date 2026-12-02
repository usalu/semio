"""🌿 Upright rosemary shrub with needle pairs and tiny two-lipped flowers."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-25-study"
SLUG="rosemary-bush"
SPRIGS=[("c",(.02,.40,0),(.03,1.20,.015)),("1",(.11,.36,.05),(.296,1.07,.15)),("2",(.05,.38,.12),(.16,1.12,.315)),("3",(-.05,.35,.11),(-.14,1.05,.303)),("4",(-.12,.37,.05),(-.33,1.04,.14)),("5",(-.11,.36,-.05),(-.314,1.12,-.16)),("6",(-.05,.38,-.12),(-.15,1.06,-.322)),("7",(.05,.37,-.12),(.15,1.09,-.31)),("8",(.12,.35,-.05),(.33,1.03,-.15))]


def rosmarin(s,nodes,blossoms):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.015,100:.012,200:.009,500:.006}[s])
    f.stack("woody-crown","root-crown" if s!=500 else "stem-c",[(0,-.015,.104,.089,3),(.044,0,.101,.082,3),(.104,.005,.054,.049,3)],"brown-black","rosemary-bark",1)
    for i,(tag,base,tip) in enumerate(SPRIGS):
        x,y,z=base;u,v,w=tip;stem="stem-"+tag;shoot="shoot-"+tag if s!=500 or i==0 else stem
        f.path("stiff-wood-"+tag,stem,[(x*.12,.028,z*.12,.029),(x*.64,y*.68,z*.67,.020),(*base,.015)],"burnt-orange-flat","rosemary-wood",1.3,slender=True)
        f.path("flowering-stem-"+tag,shoot,[(*base,.015),(x+.46*(u-x),y+.45*(v-y),z+.46*(w-z),.011),(*tip,.005)],"mustard-flat","rosemary-wood",1.6,slender=True)
        for j,t in enumerate(nodes):
            px=x+(u-x)*t;py=y+(v-y)*t;pz=z+(w-z)*t
            for sign in (-1,1):
                f.path(f"needle-{i}-{j}-{int(sign>0)}",shoot,[(px,py,pz,.007),(px+sign*.046,py+.034,pz+sign*.034,.014),(px+sign*.094,py+.085,pz+sign*.072,.003)],"teal-flat" if (j+i)%4 else "mustard-flat","rosemary-leaf",1.8+i*.026,slender=True)
        for j,t in enumerate(blossoms):
            px=x+(u-x)*t+.038;py=y+(v-y)*t;pz=z+(w-z)*t+.035
            f.slab(f"lip-flower-{i}-{j}",shoot,[(px-.018,py-.013),(px-.028,py+.005),(px-.016,py+.021),(px-.002,py+.008),(px+.007,py+.025),(px+.021,py+.016),(px+.012,py+.002),(px+.031,py-.003),(px+.027,py-.018),(px+.006,py-.015)],pz-.007,pz+.006,"cream","rosemary-flower",2.4)
    ch=decisions(("Rosemary branches with opposed needle leaves and cream lip flowers.","Rosmarinzweige mit gegenständigen Nadelblättern und cremefarbenen Lippenblüten."),("Nine woody shoots rise from a compact crown.","Neun holzige Triebe wachsen aus einem kompakten Wurzelstock."),(f"{len(nodes)} pairs of leaves and {len(blossoms)} flower prints per sprig.",f"{len(nodes)} Blattpaare und {len(blossoms)} Blütendrucke je Trieb."),("Fine hairs below the leaves are omitted.","Feine Haare unter den Blättern entfallen."))
    f.write(ch,ch,{"en":"Upright rosemary with tiny pale lip flowers.","de":"Aufrechter Rosmarin mit winzigen hellen Lippenblüten."} if s==50 else None)


if __name__=="__main__":
    rosmarin(50,[.015,.13,.245,.36,.475,.59,.705,.82,.92],[.36,.59,.82])
    rosmarin(100,[.03,.18,.33,.48,.63,.78,.92],[.48,.78])
    rosmarin(200,[.06,.27,.48,.69,.9],[.69])
    rosmarin(500,[.09,.37,.65,.90],[])
