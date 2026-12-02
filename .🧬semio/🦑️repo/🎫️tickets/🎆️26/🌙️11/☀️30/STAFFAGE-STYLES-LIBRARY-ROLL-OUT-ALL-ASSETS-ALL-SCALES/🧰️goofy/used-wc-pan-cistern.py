"""🎨 A cream WC with a yellowed lid sits on a half-pallet."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🪑️objects/used-wc-pan-cistern",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for j,z in enumerate([-.244,.244]):box("runner-"+str(j),"pallet","shade","spruce-pallet",0,.055,z,.40,.055,.05)
    for j in range(pick(5,4,3,2)):
        x=(.40-.385/pick(5,4,3,2))*(2*j/(pick(5,4,3,2)-1)-1)
        box("board-"+str(j),"pallet","sunflower","spruce-pallet",x,.128,0,.385/pick(5,4,3,2),.019,.3)
    box("cardboard","pallet","shade","corrugated-board",0,.15,0,.371,.004,.279)
    k.egg("pedestal","pan","cream","vitreous-china-pan","y",[(.154,-.021,.17,.110),(.185,-.018,.183,.118),(.326,-.039,.12,.099),(.407,-.008,.164,.132),(.514,.043,.236,.174),(.561,.056,.251,.182)],exponent=2.5)
    bead("bowl","pan","sky","vitreous-china-pan",(.078,.560,0),(.167,.005,.131))
    k.egg("seat","seat","cream","duroplast-seat","y",[(.561,.065,.222,.166),(.574,.066,.234,.173),(.586,.066,.221,.162)])
    k.egg("cover","lid","sunflower","duroplast-seat","y",[(.585,.068,.228,.167),(.604,.067,.226,.166),(.613,.063,.193,.14)])
    box("tank","cistern","cream","vitreous-china-cistern",-.252,.733,0,.084,.184,.183)
    box("tank-lid","cistern-lid","cream","vitreous-china-cistern",-.254,.922,0,.089,.014,.19)
    bead("button","button","sky","chromed-zinc",(-.254,.938,0),(.021,.006,.034))
    bar("outlet","pan","cherry","pe-cap",(-.197,.319,0),(-.266,.319,0),.049)
    k.publish("A cream WC with a yellowed lid sits on a half-pallet.","Ein helles WC mit vergilbtem Deckel steht auf einer Halbpalette.",[["Five deck planks.","Fünf Deckbretter."],["Four planks.","Vier Bretter."],["Three planks.","Drei Bretter."],["Two broad planks.","Zwei breite Bretter."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
