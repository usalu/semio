"""🖋️ A gooseneck tap bends over a stainless bowl on a stepped cast-iron column."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['cast-iron', 'stainless-basin', 'chrome-brass', 'water']
NOTES=text(*["A gooseneck tap bends over a stainless bowl on a stepped cast-iron column.","Eine Schwanenhalsarmatur steht über einer Edelstahlschale auf einer abgestuften Gusssäule."])
DECISIONS=bilingual_decisions([["Basin rim, button and reflected metal strip.","Beckenrand, Druckknopf und Metallreflex."],["Stepped base below the broad basin.","Gestufter Sockel unter dem breiten Becken."],["Tap arch and radial basin lip.","Armaturenbogen und umlaufender Beckenrand."],["Pale bowl interrupts the dark column.","Helle Schale unterbricht die dunkle Säule."]],["A gooseneck tap bends over a stainless bowl on a stepped cast-iron column.","Eine Schwanenhalsarmatur steht über einer Edelstahlschale auf einer abgestuften Gusssäule."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all column pedestal K y/2 0 0,0,0,145,145 0,25,0,145,145 0,72,0,115,115 0,138,0,95,95 0,660,0,79,79 0,747,0,106,106 0,786,0,121,121
all bowl basin W y/2 1 0,750,0,95,95 0,765,0,133,133 0,797,0,182,182 0,817,0,200,200 0,830,0,199,199
all bowl-well basin K y/2 1 0,829,0,161,161 0,831,0,178,178
all riser bubbler W y/2 2 -100,805,0,17,17 -100,936,0,12,12 -91,977,0,12,12 -66,994,0,13,12
all spout bubbler W x/2 2 -67,987,0,13,12 -36,985,0,12,12 -14,971,0,11,11 -2,954,0,10,10
all button button W x/2 2 87,736,0,16,16 104,736,0,15,15
50/100 collar pedestal W y/2 0 0,110,0,100,100 0,117,0,99,99
50 flute pedestal W y/2 0 45,158,73,3,4 40,619,69,2,4
50/100/200 drain basin W y/2 1 0,831,0,13,13 0,833,0,11,11
all stream jet W y/2 3 48,831,0,3,3 45,873,0,3,3 34,912,0,3,3 19,942,0,3,3 -2,954,0,3,3
"""
def draw(a,s):
    plates(Kit("drinking-fountain",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("drinking-fountain",None,m),s,M,PLATES)
