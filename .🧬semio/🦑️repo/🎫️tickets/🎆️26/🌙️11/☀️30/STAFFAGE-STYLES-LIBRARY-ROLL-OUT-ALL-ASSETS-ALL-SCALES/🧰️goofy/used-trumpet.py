"""🎨 A coiled gold trumpet and its two mutes sit in a green-lined case."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🪑️objects/used-trumpet",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("case","case","shade","case-ply-tolex",0,.025,-.014,.320,.025,.184)
    box("lining","case","grass","plush-foam",0,.048,-.015,.306,.005,.169)
    for j,z in enumerate([-.188,.164]):box("rim-"+str(j),"case","shade","case-ply-tolex",0,.078,z,.320,.044,.009)
    box("lid","lid","shade","case-ply-tolex",0,.283,.220,.319,.165,.030)
    box("lid-felt","lid","grass","plush-foam",0,.282,.192,.300,.147,.006)
    k.egg("flare","bell","sunflower","brass-lacquer","x",[(-.162,.082,.009,.009),(.079,.082,.012,.012),(.166,.082,.022,.022),(.208,.082,.036,.036),(.242,.082,.061,.061)],cz=-.087)
    bead("bell-mouth","bell","shade","brass-worn",(.242,.082,-.087),(.002,.05,.05))
    pts=[(-.182,.041,-.09),(.185,.041,-.09),(.221,.040,-.068),(.225,.040,-.041),(.20,.040,-.022),(-.068,.040,-.022),(-.093,.055,-.032),(-.090,.078,-.069),(-.063,.081,-.087)]
    for j,(p,q) in enumerate(zip(pts,pts[1:])):bar("loop-"+str(j),"trumpet","sunflower","brass-lacquer",p,q,.009)
    bar("mouthpiece","mouthpiece","cream","silver-plate",(-.242,.042,-.09),(-.179,.042,-.09),.014,.007)
    for j,x in enumerate([.019,.046,.073],1):
        bar("valve-"+str(j),"casing-"+str(j),"sunflower","brass-worn",(x,.061,-.121),(x,.061,-.032),.011)
        bead("pearl-"+str(j),"piston-"+str(j),"cream","button-pearl",(x,.061,-.138),(.011,.011,.006))
    for j,(b,x,r) in enumerate([("straight-mute",-.26,.034),("cup-mute",-.14,.043)]):
        k.egg(b,b,"cream" if j==0 else "cherry","aluminium-spun" if j==0 else "fibre-painted","x",[(x-.044,.071,.012,.012),(x+.035,.071,r,r)],cz=.095)
    bead("oil","oil-bottle","sky","pe-bottle",(-.013,.071,.106),(.020,.028,.021))
    for j in range(pick(3,2,1,0)):bead("scuff-"+str(j),"case","cream","tolex-torn",(.313,.063,-.075+j*.035),(.004,.008,.015))
    k.publish("A coiled gold trumpet and its two mutes sit in a green-lined case.","Eine goldene Trompete und zwei Dämpfer liegen im grün gefütterten Koffer.",[["Three case scuffs and separate buttons.","Drei Kofferspuren und einzelne Knöpfe."],["Two case scuffs.","Zwei Kofferspuren."],["One case scuff.","Eine Kofferspur."],["Three valves and paired mutes.","Drei Ventile und zwei Dämpfer."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
