"""🍇 Trained vines carrying pendulous fruit beneath a gapped trellis wall."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-20-study"
SLUG="grapevine-row"


def vineyard(s,wires,shoots,berries):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.031,100:.024,200:.018,500:.012}[s])
    for end,x in [("l",-1.95),("r",1.95)]:
        f.stack("square-post-"+end,"post-"+end,[(0,x,.05,.05,12),(1.72,x,.05,.05,12),(1.8,x,.042,.044,12)],"burnt-orange-flat","pine-post",1)
    for j,h in enumerate(wires):
        f.path("training-wire-"+str(j),"wires",[(-1.95,h,.018,.009),(0,h-.012,.018,.009),(1.95,h,.018,.009)],"brown-black","trellis-wire",1.1,slender=True)
    for i,(x,lean,rt) in enumerate([(-1.5,.055,.013),(-.5,-.05,-.015),(.5,.018,.014),(1.5,-.026,-.019)],1):
        k=str(i);tr="trunk-"+k;co="cordon-"+k;ca="canopy-"+k
        f.path("stock-"+k,tr,[(x,0,rt,.057),(x+lean,.21,.01,.054),(x-lean,.49,-.012,.042),(x+.018,.82,0,.03)],"brown-black","vine-wood",1.3,slender=True)
        f.path("trained-arm-"+k,co,[(x-.48,.84,0,.018),(x-.24,.79,0,.02),(x,.82,0,.035),(x+.25,.86,0,.024),(x+.47,.83,0,.015)],"burnt-orange-flat","vine-wood",1.45,slender=True)
        for j,(offset,h,w) in enumerate(shoots):
            px=x+offset; h+=lean*(1 if j%2 else -1)
            f.stack("leaf-wall-"+k+"-"+str(j),ca,[(.84,px,w*.75,.13,4),(1.02,px,w,.26,4),(h-.15,px+lean,w*.88,.245,4),(h,px+lean,w*.57,.185,4)],"teal-flat" if (i+j)%3 else "mustard-flat","vine-leaf",2.0+j*.04)
            if s<=100:
                f.slab("three-lobe-print-"+k+"-"+str(j),ca,[(px-.12,1.14),(px-.15,1.29),(px-.066,1.27),(px-.055,1.40),(px+.01,1.30),(px+.11,1.36),(px+.096,1.23),(px+.16,1.22),(px+.076,1.13),(px+.014,1.09)],.215,.227,"mustard-flat","vine-leaf",2.6)
        for side,offset in [("a",-.28),("b",.22)]:
            px=x+offset;b="bunch-"+k+side if s<=100 else ca
            f.stack("grape-bunch-"+k+side,b,[(.59,px,.014,.017,3),(.64,px,.053,.045,3),(.745,px,.085,.064,3),(.795,px,.052,.044,3),(.82,px,.014,.016,3)],"brown-black","grape-berry",2.8,zc=.102)
            for j,(u,v) in enumerate(berries):
                f.orb(f"berry-{k}{side}-{j}",b,(px+u,v,.157),(.025,.027,.02),"burnt-orange-flat","grape-berry",2.83,steps=8)
    ch=decisions(("Four knotted stocks carry rust and ink grapes on a wired row.","Vier knorrige Rebstöcke tragen rostfarbene und dunkle Trauben am Drahtrahmen."),("Open space beneath the cordons separates the stocks.","Der Freiraum unter den Kordons trennt die Stöcke."),(f"{len(wires)} training wires and {len(shoots)} foliage blocks per vine.",f"{len(wires)} Drähte und {len(shoots)} Laubblöcke je Rebe."),("Detached tendrils are omitted.","Einzelne Ranken entfallen."))
    f.write(ch,ch,{"en":"Vineyard row with lobed leaves and stippled bunches.","de":"Rebzeile mit gelappten Blättern und getupften Trauben."} if s==50 else None)


if __name__=="__main__":
    vineyard(50,[.8,1.14,1.49,1.72],[(-.337,1.63,.151),(-.105,1.76,.147),(.116,1.60,.14),(.34,1.72,.151)],[(-.035,.752),(.027,.728),(-.014,.683)])
    vineyard(100,[.8,1.16,1.64],[(-.30,1.69,.195),(0,1.76,.18),(.31,1.65,.183)],[(-.025,.741),(.008,.684)])
    vineyard(200,[.82,1.59],[(-.224,1.73,.246),(.23,1.65,.245)],[])
    vineyard(500,[.82],[(0,1.73,.48)],[])
