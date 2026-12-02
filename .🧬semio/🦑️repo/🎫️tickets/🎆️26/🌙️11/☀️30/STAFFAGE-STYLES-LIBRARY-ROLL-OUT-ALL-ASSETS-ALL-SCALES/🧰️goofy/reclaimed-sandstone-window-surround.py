"""🎨 Salvaged sandstone mouldings ride beside a cherry lifting fork"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/reclaimed-sandstone-window-surround",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("pallet","pallet","shade","softwood-weathered",.9,.096,-.48,.9,.096,.403)
    for i,(b,z,y,rx) in enumerate((("sill",-.675,.286,.80),("lintel",-.277,.319,.80),("jamb-left",-.675,.506,.748),("jamb-right",-.277,.642,.748))):
        box("stone-"+str(i),b,"sunflower" if i<2 else "cream","sandstone-weathered",.90,y,z,rx,.083,.167)
        if scale<=200:
            bar("moulding-"+str(i),b,"cream","sandstone-weathered",(.925-rx,y+.053,z+.151),(.875+rx,y+.053,z+.151),.025)
    for i,z in enumerate((.29,.825)):
        box("tine-"+str(i),"fork","shade","steel-painted",.90,.046,z,.68,.045,.055)
        box("upright-"+str(i),"fork","cherry","steel-painted",.275,.60,z,.065,.60,.052)
    n=pick(4,3,2,1)
    for j in range(n):
        bead("weather-pit-"+str(j),"jamb-left","shade","lime-mortar",(.35+j*.30,.561,-.845),(.032,.016,.005))
    k.publish("Salvaged sandstone mouldings ride beside a cherry lifting fork","Alte Sandsteinprofile liegen neben einer kirschroten Gabel",[["4 weathering marks.","4 Verwitterungsspuren."],["3 weathering marks.","3 Verwitterungsspuren."],["2 weathering marks.","2 Verwitterungsspuren."],["1 weathering marks.","1 Verwitterungsspuren."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
