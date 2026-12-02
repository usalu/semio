"""🎨 A blue mirror cabinet and cream basin stand side by side on a timber pallet."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🪑️objects/used-washbasin-vanity",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for j,z in enumerate([-.34,0,.34]):box("runner-"+str(j),"pallet","shade","pallet-spruce",0,.054,z,.593,.054,.047)
    for j in range(pick(6,5,4,3)):
        x=(.60-.49/pick(6,5,4,3))*(2*j/(pick(6,5,4,3)-1)-1)
        box("deck-"+str(j),"pallet","sunflower","pallet-spruce",x,.126,0,.49/pick(6,5,4,3),.018,.397)
    box("mirror-case","mirror","cream","melamine-chipboard",-.354,.469,0,.083,.324,.291)
    for j,z in enumerate([-.145,.145]):box("mirror-"+str(j),"mirror","sky","mirror-glass",-.264,.470,z,.008,.305,.141)
    box("bar-light","mirror","cream","opal-acrylic",-.255,.803,0,.027,.024,.287)
    box("vanity","vanity","cream","melamine-chipboard",.065,.391,0,.225,.245,.298)
    box("drawer","drawer","sky","mdf-gloss",.296,.391,0,.011,.217,.289)
    bar("pull","drawer","ink","aluminium-anodised",(.319,.529,-.100),(.319,.529,.100),.012)
    k.egg("china","basin","cream","vitreous-china","y",[(.629,.061,.159,.217),(.675,.073,.207,.28),(.710,.082,.232,.304)],exponent=4)
    bead("bowl","basin","sky","vitreous-china",(.101,.709,0),(.153,.006,.207))
    bead("waste","basin","ink","chrome-brass",(.106,.715,0),(.021,.003,.021))
    bar("tap","basin","cream","chrome-brass",(-.091,.717,0),(-.091,.872,0),.021)
    bar("spout","basin","cream","chrome-brass",(-.091,.864,0),(-.008,.846,0),.014)
    bar("lever","lever","sky","chrome-brass",(-.108,.879,0),(-.059,.894,0),.010)
    k.publish("A blue mirror cabinet and cream basin stand side by side on a timber pallet.","Ein blauer Spiegelschrank und ein helles Becken stehen nebeneinander auf einer Holzpalette.",[["Six pallet deck boards.","Sechs Palettenbretter."],["Five deck boards.","Fünf Bretter."],["Four deck boards.","Vier Bretter."],["Three deck boards.","Drei Bretter."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
