"""🖋️ A tapering iron shaft lies between a moulded foot and a bell capital in two timber saddles."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['cast-iron-painted', 'cast-iron-rusted', 'steel-rusted', 'mortar', 'softwood', 'polyester-sling']
NOTES=text(*["A tapering iron shaft lies between a moulded foot and a bell capital in two timber saddles.","Ein konischer Eisenschaft liegt mit profiliertem Fuß und Glockenkapitell in zwei Holzsätteln."])
DECISIONS=bilingual_decisions([["Bolt stubs, mouldings, bearing notches and slings.","Bolzenreste, Wülste, Kerben und Schlingen."],["Bell capital and plinth carry distinct bands.","Glockenkapitell und Sockel tragen eigene Wülste."],["Tapered shaft between haunched ends.","Konischer Schaft zwischen ausladenden Enden."],["Long column between timber cradles.","Lange Stütze zwischen Holzlagern."]],["A tapering iron shaft lies between a moulded foot and a bell capital in two timber saddles.","Ein konischer Eisenschaft liegt mit profiliertem Fuß und Glockenkapitell in zwei Holzsätteln."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all shaft column W x/2 0 248,216,0,81,81 2650,216,0,72,72 3197,216,0,69,69
all plate column-base L y/12 0 19,36,0,19,180 19,396,0,19,180
all plinth column-base D x/4 0 36,216,0,148,148 62,216,0,140,140 87,216,0,111,111
all foot column-base W x/2 0 82,216,0,112,112 114,216,0,123,123 148,216,0,101,101 212,216,0,93,93 253,216,0,83,83
all bell column-capital W x/2 0 3150,216,0,71,71 3197,216,0,91,91 3235,216,0,85,85 3285,216,0,132,132 3327,216,0,145,145
all head column-capital L y/12 1 3335.5,46,0,15.5,170 3335.5,386,0,15.5,170
all lug5 column-capital K y/12 2 3375,158,-85,25,12 3375,262,-85,25,12
all lug175 column-capital K y/12 2 3375,158,85,25,12 3375,262,85,25,12
all timber551 cradle-a L y/12 4 551,0,0,101,350 551,118,0,101,350
all cheek551-2 cradle-a W y/12 4 551,117,-133,101,55 551,166,-133,101,55
all cheek551-268 cradle-a W y/12 4 551,117,133,101,55 551,166,133,101,55
all timber2851 cradle-b L y/12 4 2851,0,0,101,350 2851,118,0,101,350
all cheek2851-2 cradle-b W y/12 4 2851,117,-133,101,55 2851,166,-133,101,55
all cheek2851-268 cradle-b W y/12 4 2851,117,133,101,55 2851,166,133,101,55
all sling878-0 column K z/2 5 878,301,0,5,5 878,276.104,60.104,5,5
all hitch-sling-aleft sling-a K x/3 5 878,309,-10,5,4 1661,309,-10,5,4
all hitch-sling-aright sling-a K x/3 5 878,309,10,5,4 1661,309,10,5,4
all sling878-1 column K y/2 5 878,216,85,5,5 878,276.104,60.104,5,5
all sling878-2 column K y/2 5 878,155.896,60.104,5,5 878,216,85,5,5
all sling878-3 column K z/2 5 878,131,0,5,5 878,155.896,60.104,5,5
all sling878-4 column K z/2 5 878,155.896,-60.104,5,5 878,131,0,5,5
all sling878-5 column K y/2 5 878,155.896,-60.104,5,5 878,216,-85,5,5
all sling878-6 column K y/2 5 878,216,-85,5,5 878,276.104,-60.104,5,5
all sling878-7 column K z/2 5 878,276.104,-60.104,5,5 878,301,0,5,5
all sling2525-0 column K z/2 5 2525,293,0,5,5 2525,270.447,54.447,5,5
all hitch-sling-bleft sling-b K x/3 5 1742,303,-10,5,4 2525,303,-10,5,4
all hitch-sling-bright sling-b K x/3 5 1742,303,10,5,4 2525,303,10,5,4
all sling2525-1 column K y/2 5 2525,216,77,5,5 2525,270.447,54.447,5,5
all sling2525-2 column K y/2 5 2525,161.553,54.447,5,5 2525,216,77,5,5
all sling2525-3 column K z/2 5 2525,139,0,5,5 2525,161.553,54.447,5,5
all sling2525-4 column K z/2 5 2525,161.553,-54.447,5,5 2525,139,0,5,5
all sling2525-5 column K y/2 5 2525,161.553,-54.447,5,5 2525,216,-77,5,5
all sling2525-6 column K y/2 5 2525,216,-77,5,5 2525,270.447,-54.447,5,5
all sling2525-7 column K z/2 5 2525,270.447,-54.447,5,5 2525,293,0,5,5
50/100 flake column L x/2 1 1804,259,66,5,5 1930,248,69,5,5
50/100 mortar column-base D y/12 3 -3,69,-12,5,85 -3,146,-12,5,85
"""
def draw(a,s):
    plates(Kit("reclaimed-cast-iron-column",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("reclaimed-cast-iron-column",None,m),s,M,PLATES)
