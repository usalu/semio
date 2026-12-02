"""🍺 Folding festival table and two weathered spruce benches with painted trestles."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-35-study"

def festbank(s,wear,locks,feet):
    f=Fig("used-beer-garden-set","🛋️furniture/used-beer-garden-set",s,pen={50:.035,100:.027,200:.020,500:.014}[s])
    steel="steel-painted";weather="spruce-weathered"
    for j,(lo,hi) in enumerate([(-.250,-.086),(-.082,.082),(.086,.250)]):
        f.slab("long-table-board-"+str(j),"table",[(lo,.749),(lo+.004,.745),(hi-.004,.745),(hi,.750),(hi,.766),(hi-.003,.770),(lo+.003,.770),(lo,.767)],-1.10,1.10,"mustard-flat" if j!=1 else "burnt-orange-flat",weather,2.50)
    for k,z in enumerate([-.800,.800]):
        side="r" if z<0 else "l";b="table-trestle-"+side;brace="table-brace-"+side
        f.slab("table-batten-"+side,"table",[(-.225,.711),(.225,.711),(.225,.745),(-.225,.745)],z-.038,z+.038,"burnt-orange-flat",weather,2.35)
        for tag,sign in [("near",-1),("far",1)]:
            f.path("table-leg-"+side+"-"+tag,b,[(sign*.148,.717,z,.012),(sign*.157,.624,z,.012),(sign*.177,.188,z,.012),(sign*.183,.061,z,.012)],"teal-flat",steel,2.19,slender=True)
            if feet:f.stack(f"table-cap-{side}-{tag}",b,[(0,sign*.182,.016,.012,4),(.008,sign*.183,.020,.013,4),(.064,sign*.179,.018,.012,4)],"brown-black","polyethylene-black",2.29,zc=z)
        f.path("table-foot-"+side,b,[(-.183,.060,z,.014),(-.181,.012,z,.012),(0,.012,z,.012),(.181,.012,z,.012),(.183,.060,z,.014)],"teal-flat",steel,2.22,slender=True)
        f.path("table-brace-"+side,brace,[(0,.728,z*.666,.009),(0,.495,z*.787,.010),(0,.226,z*.927,.010),(0,.106,z,.010)],"mustard-flat","steel-galvanised",2.20,slender=True)
        if locks:f.orb("trestle-lock-"+side,b,(0,.716,z),(.032,.015,.013),"brown-black","steel-rusted",2.29,steps=8)
    for tag,x,sign in [("front",.430,1),("rear",-.430,-1)]:
        bench="bench-"+tag
        f.slab(bench+"-plank",bench,[(x-.125,.469),(x-.121,.465),(x+.120,.465),(x+.125,.470),(x+.125,.487),(x+.121,.490),(x-.121,.490),(x-.125,.486)],-1.10,1.10,"mustard-flat" if sign>0 else "burnt-orange-flat","spruce-fresh" if sign>0 else weather,2.42)
        for j,z in enumerate([-.850,.850]):
            side="r" if z<0 else "l";b=bench+"-trestle-"+side;brace=bench+"-brace-"+side
            f.slab(bench+"-batten-"+side,bench,[(x-.109,.434),(x+.109,.434),(x+.109,.465),(x-.109,.465)],z-.034,z+.034,"burnt-orange-flat",weather,2.33)
            for k,off in enumerate([-.064,.064]):
                f.path(f"leg-{b}-{k}",b,[(x+off,.446,z,.010),(x+off*.95,.395,z,.011),(x+off*1.06,.112,z,.010),(x+off*1.12,.052,z,.011)],"teal-flat",steel,2.21,slender=True)
            f.path("shoe-"+b,b,[(x-.071,.061,z,.010),(x-.071,.010,z,.010),(x+.071,.010,z,.010),(x+.071,.061,z,.010)],"teal-flat",steel,2.22,slender=True)
            f.path("brace-"+b,brace,[(x,.448,z*.747,.008),(x,.290,z*.821,.009),(x,.109,z*.968,.009),(x,.078,z,.009)],"mustard-flat","steel-galvanised",2.24,slender=True)
            if locks:f.orb("lock-"+b,b,(x,.439,z),(.018,.014,.010),"brown-black","steel-rusted",2.30,steps=8)
    for j,(x,z) in enumerate(wear):
        f.path("sun-bleached-scratch-"+str(j),"table",[(x,.769,z-.084,.002),(x+.006,.770,z-.034,.003),(x+.002,.770,z+.061,.002),(x+.005,.769,z+.113,.001)],"cream",weather,2.55,slender=True)
    ch=decisions(("Weathered beer-garden table with independent folding benches.","Verwitterte Bierzeltgarnitur mit unabhängig klappbaren Bänken."),("Long spruce boards sit on six separately hinged trestles with diagonal locking braces.","Lange Fichtenbretter ruhen auf sechs einzeln klappbaren Gestellen mit diagonalen Sicherungsstreben."),(f"{len(wear)} bleached scratches on the table boards.",f"{len(wear)} ausgeblichene Kratzer auf den Tischbrettern."),("Small hinge rivets are omitted.","Kleine Scharnierniete entfallen."))
    f.write(ch,ch,{"en":"Worn spruce beer garden set with teal trestles.","de":"Abgenutzte Bierzeltgarnitur aus Fichte mit petrolfarbenen Gestellen."} if s==50 else None)

if __name__=="__main__":
    festbank(50,[(-.197,-.780),(-.129,-.335),(-.012,.059),(.057,.684),(.149,-.580),(.201,.230)],True,True)
    festbank(100,[(-.191,-.745),(-.026,.082),(.152,-.538),(.198,.264)],True,True)
    festbank(200,[(-.182,-.685),(.169,.248)],False,True)
    festbank(500,[],False,False)
