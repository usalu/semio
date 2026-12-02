"""🌿 A row of corn has bent ribbon blades, yellow tassels and plump ears in green jackets."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/maize-row",scale,pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    k.egg("ridge","ridge","shade","ridge-soil","y",[(0,0,.68,.155),(.045,0,.67,.15),(.087,0,.61,.11)])
    for i in [1,4,6,3,2,5][:pick(6,6,5,3)]:
        s="stalk-"+str(i);t="tassel-"+str(i)
        loft(s+"-lo",s+"-lo","grass","maize-stalk",[(0,0,.042,.041),(.57,0,.038,.038),(1.21,0,.031,.032)])
        loft(s+"-hi",s+"-hi","grass","maize-stalk",[(0,0,.033,.031),(.47,0,.029,.03),(.97,0,.026,.025)])
        b(t,t,"sunflower","maize-tassel",(.18,0,0),(.178,pick(.069,.076,.10,.138),pick(.061,.070,.104,.139)))
        ear="ear-"+str(i)
        b(ear,ear,"grass","maize-husk",(.14,0,0),(.231,.094,.084))
        b(ear+"-kernels",ear,"sunflower","maize-husk",(.26,.021,.014),(.14,pick(.071,.077,.102,.136),pick(.061,.073,.102,.135)))
        for j,length in [(1,.55),(3,.8),(4,.85),(6,.75),(7,.62),(8,.48),(2,.70),(5,.82)][:pick(8,7,5,4)]:
            leaf="leaf-"+str(i)+"-"+str(j)
            loft(leaf,leaf,"grass","maize-leaf",[(0,0,.022,.028),(.29*length,.039,pick(.037,.045,.065,.09),pick(.083,.090,.120,.15)),(.56*length,.062,pick(.047,.054,.084,.129),pick(.108,.116,.153,.195)),(.79*length,.043,pick(.038,.044,.061,.092),pick(.085,.091,.119,.153)),(length,-.024,.012,.020)])
            if scale==50 and j in (3,6):
                k.own_rope(leaf+"-fold",leaf,"sky","maize-leaf",(.16,.069,0),(.46,.104,0),.014)
    details=pick(text("Eight folded blades and a yellow ear on each stem.","Acht gefaltete Blätter und ein gelber Kolben je Halm."),text("Seven ribbon blades per stem.","Sieben Blattbänder je Halm."),text("Five strong blades on five stalks.","Fünf kräftige Blätter an fünf Halmen."),text("Three corn stalks with swollen yellow tassels.","Drei Maisstängel mit verdickten gelben Rispen."))
    k.carried()
    k.finish()
    story = text("A row of corn has bent ribbon blades, yellow tassels and plump ears in green jackets.","Eine Maisreihe trägt gebogene Blattbänder, gelbe Rispen und dicke Kolben in grünen Hüllen.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
