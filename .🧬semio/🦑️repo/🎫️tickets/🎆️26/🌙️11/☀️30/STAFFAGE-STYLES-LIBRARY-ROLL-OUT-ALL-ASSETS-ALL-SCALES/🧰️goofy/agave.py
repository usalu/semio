"""🎨 A low blue-green rosette curls outward in fleshy paddles around a cluster of upright spears."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/agave", scale, pen=.04 if scale==500 else None)
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    b("button-caudex","caudex","shade","agave-caudex",(pick(.1205,.123,.123,.123),0,0),(.123,.193,.173))
    loft("rolled-heart","spear","grass","agave-leaf",[(0,0,.081,.083),(.314,.004,.094,.091),(.652,.003,.073,.071),(.913,.006,.043,.039),(1.146,.008,.008,.009)])
    leaves=[(1,.59,.594,.137),(2,.583,.581,.13),(3,.562,.561,.12),(4,.572,.57,.126),(5,.592,.589,.139),(6,.598,.591,.134),(7,.575,.572,.127),(8,.578,.572,.13),(9,.58,.576,.117),(10,.575,.572,.121),(11,.574,.57,.119),(12,.585,.581,.122),(13,.565,.561,.114),(14,.56,.556,.112),(15,.555,.551,.11),(16,.55,.548,.105),(17,.54,.538,.101),(18,.535,.533,.098),(19,.529,.527,.095),(20,.525,.523,.091),(21,.519,.518,.088),(22,.515,.514,.085),(23,.51,.51,.083),(24,.5,.5,.079),(25,.49,.489,.073),(26,.48,.479,.07),(27,.47,.47,.066),(28,.46,.46,.064)]
    kept=pick(set(range(1,29)),{1,2,3,4,5,6,7,8,9,10,12,13,15,16,18,19,21,24,26,28},{1,2,3,4,5,6,7,8,10,12,14,16,19,23,26,28},{1,2,3,4,5,6,7,8,12,16,21,27})
    for i,base,tip,width in leaves:
        if i not in kept: continue
        tag="leaf-%02d"%i
        colour="sky" if i in (1,4,7,10,13,16,19,22,25,28) else "grass"
        girth=width*pick(1,1.08,1.17,1.29)
        loft("paddle-"+str(i),tag+"-a",colour,"agave-leaf",[(-.012,0,.026,girth*.48),(.12,.008,.036,girth*.88),(base*.57,.013,.043,girth),(base+.012,.004,.03,girth*.85)])
        loft("point-"+str(i),tag+"-b",colour,"agave-leaf",[(-.023,.003,.031,girth*.85),(tip*.28,.012,.029,girth*.74),(tip*.66,.019,.021,girth*.42),(tip,.029,.006,.008)])
        if scale<=100 and i in (1,3,5,7,9,11,14,17,20,23,26):
            rod("rib-"+str(i),tag+"-a","grass" if colour=="sky" else "sky","agave-leaf",(.09,.043,0),(base*.86,.048,0),.012)
        if scale==50 and i in (2,4,6,8,10,12):
            b("terminal-spine-"+str(i),tag+"-b","shade","agave-leaf",(tip-.018,.03,0),(.043,.011,.011))
    details=pick(text("Twenty-eight paddles with ribs and terminal spines.","Achtundzwanzig Blätter mit Rippen und Enddornen."),text("Twenty leaves retain selected ribs.","Zwanzig Blätter mit einzelnen Rippen."),text("Sixteen broader leaves surround the heart.","Sechzehn breite Blätter umgeben das Herz."),text("Twelve thick blue and green spears.","Zwölf dicke blaugrüne Speere."))
    k.carried()
    k.finish()
    story = text("A low blue-green rosette curls outward in fleshy paddles around a cluster of upright spears.","Eine niedrige blaugrüne Rosette rollt fleischige Blätter um ein Büschel aufrechter Speere aus.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
