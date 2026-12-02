"""🎨 A honey viola and long bow nest in a tapered, grass-green case."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🪑️objects/used-viola",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    k.egg("dart-case","case","shade","case-shell","x",[(.001,.045,.045,.079),(.06,.046,.046,.123),(.24,.048,.048,.138),(.46,.045,.045,.109),(.78,.041,.041,.060),(.799,.040,.039,.037)],exponent=4)
    k.egg("plush","case","grass","velour","x",[(.013,.088,.004,.066),(.08,.091,.005,.115),(.25,.094,.005,.125),(.47,.088,.005,.097),(.782,.080,.005,.046)],exponent=3)
    k.egg("lid","lid","sky","case-fabric","x",[(.001,.115,.029,.076),(.06,.12,.031,.124),(.26,.12,.031,.132),(.48,.118,.03,.105),(.797,.111,.030,.041)],exponent=3)
    k.egg("bouts","viola","sunflower","spruce","x",[(.038,.086,.02,.048),(.088,.09,.029,.108),(.164,.091,.031,.120),(.219,.09,.028,.073),(.269,.09,.026,.057),(.328,.092,.03,.091),(.399,.093,.027,.077),(.447,.092,.02,.029)])
    bar("neck","viola","shade","maple",(.395,.10,0),(.66,.121,0),.026,.018)
    bar("board","viola","ink","ebony",(.254,.127,0),(.644,.14,0),.022,.012)
    bead("scroll","viola","sunflower","maple",(.682,.123,.002),(.030,.024,.023))
    for j in range(pick(4,3,2,1)):
        z=(j-(pick(4,3,2,1)-1)/2)*.005
        bar("wire-"+str(j),"viola","cream","string-steel",(.166,.13,z),(.641,.146,z*.64),.0014)
    bar("stick","bow","shade","pernambuco",(.041,.104,-.055),(.772,.11,-.016),.005)
    bar("hair","bow","cream","horsehair",(.046,.098,-.055),(.771,.109,-.016),.0025)
    bead("rosin","case","sunflower","rosin",(.655,.075,.056),(.024,.014,.021))
    k.publish("A honey viola and long bow nest in a tapered, grass-green case.","Eine honigfarbene Bratsche und ein langer Bogen liegen im grünen Formkoffer.",[["Four strings cross the waisted top.","Vier Saiten kreuzen die taillierte Decke."],["Three grouped strings.","Drei gruppierte Saiten."],["Two strings.","Zwei Saiten."],["One string in the volume.","Eine Saite im Volumen."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
