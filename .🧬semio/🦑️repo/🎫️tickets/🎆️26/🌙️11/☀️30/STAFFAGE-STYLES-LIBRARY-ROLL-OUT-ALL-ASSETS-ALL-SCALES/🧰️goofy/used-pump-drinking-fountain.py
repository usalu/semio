"""🎨 A long yellow handle works the green cast pump beside a grey trough with blue water and a mossy corner."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-pump-drinking-fountain",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("bedding","footing","shade","concrete-weathered",0,-.125,0,.293,.125,.297)
    k.egg("pedestal","column","grass","cast-iron-painted","y",[(.001,0,.172,.172),(.065,0,.178,.178),(.109,0,.122,.122),(.55,0,.082,.082),(.66,0,.113,.113)])
    k.egg("head","head","grass","cast-iron-painted","y",[(.632,0,.105,.105),(.716,0,.128,.128),(.916,0,.107,.107),(1.095,0,.068,.068)])
    k.rope("spout","head","grass","cast-iron-painted",(.064,.845,0),(.30,.813,0),.052,.049)
    k.rope("lip","head","shade","cast-iron-rusted",(.30,.813,0),(.30,.740,0),.052,.048)
    k.rope("fork","head","grass","cast-iron-painted",(0,.902,0),(-.10,1.10,0),.039,.035)
    k.rope("lever-arm","lever","sunflower","cast-iron-painted",(-.10,1.10,0),(-.587,1.259,0),.027,.023)
    k.rope("polished-grip","lever","cream","cast-iron-polished",(-.57,1.254,0),(-.699,1.195,0),.026,.028)
    k.rope("piston","rod","shade","steel-rod-greased",(0,.788,0),(-.026,1.061,0),.014,.016)
    box("trough-floor","trough","shade","granite-weathered",.638,.054,0,.46,.052,.356)
    for j,z in enumerate([-.317,.317]):box("long-edge-"+str(j),"trough","cream","granite-weathered",.639,.173,z,.458,.128,.043)
    for j,x in enumerate([.203,1.063]):box("short-edge-"+str(j),"trough","cream","granite-weathered",x,.168,0,.037,.122,.317)
    box("pool","water","sky","water",.633,.239,0,.398,.006,.274)
    for j,(x,z) in enumerate([(.38,.275),(.83,-.268),(.93,-.271)][:pick(3,2,1,1)]):k.bead("algae-"+str(j),"trough","grass","algae-biofilm",(x,.248,z),(.049,.009,.021))
    for j,y in enumerate([.306,.256,.206]):k.bead("drip-"+str(j),"jet-"+str(j+1),"sky","water",(.30,y,0),(.010,.019,.010))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A long yellow handle works the green cast pump beside a grey trough with blue water and a mossy corner.","Ein langer gelber Hebel bedient die grüne Gusspumpe neben einem grauen Trog mit blauem Wasser und moosiger Ecke.")
    details=pick(text("Three algae patches and three separate droplets.","Drei Algenflecken und drei einzelne Tropfen."),text("Two algae patches and a polished handle.","Zwei Algenflecken und ein blanker Griff."),text("A mossy rim and moving piston.","Ein moosiger Rand und beweglicher Kolben."),text("A broad spout over the blue trough.","Ein breiter Auslauf über dem blauen Trog."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
