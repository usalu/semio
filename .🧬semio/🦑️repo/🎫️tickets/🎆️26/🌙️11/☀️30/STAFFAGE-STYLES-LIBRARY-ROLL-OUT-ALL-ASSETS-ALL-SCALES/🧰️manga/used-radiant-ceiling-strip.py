"""🖋️ Folded white ceiling ribbon with four parallel heating pipes."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['coated-steel', 'steel-tube', 'mineral-wool', 'galvanised-steel', 'steel', 'softwood', 'aluminium']
NOTES=text(*["Folded white ceiling ribbon with four parallel heating pipes.","Weißes gekantetes Deckenband mit vier parallelen Heizrohren."])
DECISIONS=bilingual_decisions([["Header caps, traverse eyes and blanket","Sammlerkappen, Ösen und Dämmmatte"],["Four pipes and suspension traverses","Vier Rohre und Aufhängungen"],["Long folded tray on cross bearers","Lange Wanne auf Querhölzern"],["Strip silhouette and end headers","Bandkontur und Endsammler"]],["Folded white ceiling ribbon with four parallel heating pipes.","Weißes gekantetes Deckenband mit vier parallelen Heizrohren."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all bearer-0 bearers L y/12 5 362,0,0,50,550 362,100,0,50,550
all bearer-1 bearers L y/12 5 2892,0,0,50,550 2892,100,0,50,550
all bearer-2 bearers L y/12 5 5422,0,0,50,550 5422,100,0,50,550
all plate panel W y/12 0 3000,100,0,3000,450 3000,105,0,3000,450
all blanket panel L y/12 2 3000,107,0,2955,418 3000,146,0,2955,418
all edge-0 panel W y/12 0 3000,100,-450,3000,2 3000,150,-450,3000,2
all edge-900 panel W y/12 0 3000,100,450,3000,2 3000,150,450,3000,2
all water-0 panel D x/2 1 34,148,-337,14,14 5966,148,-337,14,14
all traverse-0 panel W y/12 3 420,154,0,22,447 420,182,0,22,447
all eye-0 panel D y/2 4 420,181,0,7,7 420,225,0,7,7
all water-1 panel D x/2 1 34,148,-112,14,14 5966,148,-112,14,14
all traverse-1 panel W y/12 3 2140,154,0,22,447 2140,182,0,22,447
all eye-1 panel D y/2 4 2140,181,0,7,7 2140,225,0,7,7
all water-2 panel D x/2 1 34,148,113,14,14 5966,148,113,14,14
all traverse-2 panel W y/12 3 3860,154,0,22,447 3860,182,0,22,447
all eye-2 panel D y/2 4 3860,181,0,7,7 3860,225,0,7,7
all water-3 panel D x/2 1 34,148,338,14,14 5966,148,338,14,14
all traverse-3 panel W y/12 3 5580,154,0,22,447 5580,182,0,22,447
all eye-3 panel D y/2 4 5580,181,0,7,7 5580,225,0,7,7
all header-0 panel D z/2 1 25,147,-436,21,21 25,147,436,21,21
50 cap-0 panel K y/12 4 25,127,439,15,14 25,162,439,15,14
all header-1 panel D z/2 1 5975,147,-436,21,21 5975,147,436,21,21
50 cap-1 panel K y/12 4 5975,127,439,15,14 5975,162,439,15,14
"""
def draw(a,s):
    plates(Kit("used-radiant-ceiling-strip",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-radiant-ceiling-strip",None,m),s,M,PLATES)
