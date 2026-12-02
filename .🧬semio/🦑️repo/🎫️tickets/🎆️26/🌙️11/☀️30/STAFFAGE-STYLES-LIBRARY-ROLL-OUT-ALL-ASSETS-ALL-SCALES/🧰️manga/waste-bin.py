"""🖋️ A hinged lid covers the square bin on a narrow pedestal."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['hdpe-plastic', 'ldpe-film']
NOTES=text(*["A hinged lid covers the square bin on a narrow pedestal.","Ein Klappdeckel schließt den eckigen Behälter auf seinem schmalen Sockel."])
DECISIONS=bilingual_decisions([["Liner collar, hinge knuckles and grab recess.","Sackkragen, Scharnierrollen und Griffmulde."],["Pedestal, raised lip and lid hinge.","Sockel, erhöhter Rand und Deckelscharnier."],["Tapered shell and pivoting lid.","Konische Wand und schwenkbarer Deckel."],["Open bin cavity and lid.","Offener Behälter und Deckel."]],["A hinged lid covers the square bin on a narrow pedestal.","Ein Klappdeckel schließt den eckigen Behälter auf seinem schmalen Sockel."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot base-plate K y/12 0 0,0,0,200,194 0,50,0,200,194
all pedestal body W y/8 0 0,45,0,143,141 0,183,0,150,146 0,222,0,185,181
all floor body L y/7 0 0,207,0,181,178 0,244,0,192,185
all wall-1 body W y/9 0 -182,234,0,11,186 -229,795,0,11,224 -240,967,0,11,236
all side-1 body W y/9 0 0,234,-180,189,11 0,795,-222,233,11 0,967,-235,245,11
50/100 liner-side-1 body K y/8 1 0,935,-225,226,5 0,964,-225,226,5
all wall1 body W y/9 0 182,234,0,11,186 229,795,0,11,224 240,967,0,11,236
all side1 body W y/9 0 0,234,180,189,11 0,795,222,233,11 0,967,235,245,11
50/100 liner-side1 body K y/8 1 0,935,225,226,5 0,964,225,226,5
all hood lid W y/7 0 0,967,0,264,250 0,993,0,265,251 -7,1020,0,240,229 -12,1033,0,187,178
all pivot lid K z/2 0 -256,981,-170,12,12 -256,981,170,12,12
50/100/200 handhold lid K y/12 0 246.5,988,0,7.5,65 246.5,1004,0,7.5,65
"""
def draw(a,s):
    plates(Kit("waste-bin",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("waste-bin",None,m),s,M,PLATES)
