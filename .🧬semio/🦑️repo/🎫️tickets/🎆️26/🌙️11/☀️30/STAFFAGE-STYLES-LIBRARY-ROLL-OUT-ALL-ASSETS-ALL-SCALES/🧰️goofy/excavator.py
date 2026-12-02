"""🎨 A cherry bucket hangs from a honey excavator boom"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🏗️machinery/excavator",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for i,z in enumerate((-1.135,1.135)):
        k.egg("track-"+str(i),"undercarriage","shade","track-steel","x",[(-2.11,.48,.197,.256),(-1.8,.46,.46,.349),(1.79,.46,.46,.349),(2.12,.48,.199,.257)],4,cz=z)
    box("cross-carriage","undercarriage","shade","track-steel",0,.66,0,1.57,.14,1.12)
    bead("slewing-bearing","slew-ring","cherry","cast-iron",(0,.939,0),(.88,.16,.81))
    bar("scoop-link","bucket","shade","wear-steel",k.world("bucket",(0,0,0)),k.world("bucket",(.82,.22,0)),.11)
    box("deck","upper","sunflower","paint-steel",-.425,1.29,0,2.125,.24,1.26)
    bead("counterweight","counterweight","cherry","cast-iron",(-2.203,1.67,0),(.62,.54,1.18))
    box("cab","upper","sky","glass",.335,2.215,.875,.604,.718,.448)
    box("cab-roof","upper","sunflower","paint-steel",.335,2.961,.875,.653,.062,.47)
    for i,(l,r) in enumerate((((.15,1.92,0),(2.49,3.89,0)),((2.49,3.89,0),(5.505,3.87,0)))):
        bar("boom-"+str(i),"boom","sunflower","paint-steel",l,r,.258 if not i else .231,.215)
    bar("stick","stick","sunflower","paint-steel",(5.505,3.870,0),(6.009,1.013,0),.221,.165)
    bar("ram","boom-cyl","cherry","paint-steel",k.world("boom-cyl",(0,0,0)),k.world("boom-cyl",(1.23,0,0)),.12)
    bar("piston","boom-rod","cream","chrome",k.world("boom-rod",(0,0,0)),k.world("boom-rod",(1.04,0,0)),.075)
    bar("bucket-back","bucket","cherry","wear-steel",k.world("bucket",(.05,0,0)),k.world("bucket",(1.15,0,0)),.194,.127)
    bead("bucket-scoop","bucket","cherry","wear-steel",k.world("bucket",(.81,.24,0)),(.54,.42,.55))
    n=pick(6,5,4,3)
    for j in range(n):
        z=-.465+.93*j/(n-1)
        bar("tooth-"+str(j),"bucket","shade","wear-steel",k.world("bucket",(.92,.10,z)),k.world("bucket",(1.43,.04,z)),.055,.021)
    k.publish("A cherry bucket hangs from a honey excavator boom","Ein kirschroter Löffel hängt am honigfarbenen Baggerausleger",[["6 bucket teeth.","6 Löffelzähne."],["5 bucket teeth.","5 Löffelzähne."],["4 bucket teeth.","4 Löffelzähne."],["3 bucket teeth.","3 Löffelzähne."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
