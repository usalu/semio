"""🖋️ Two glass plies stand in a bolted clamping shoe beneath a slender continuous handrail."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['glass', 'steel', 'elastomer', 'pvb']
NOTES=text(*["Two glass plies stand in a bolted clamping shoe beneath a slender continuous handrail.","Zwei Glasscheiben stehen im verschraubten Klemmschuh unter einem durchgehenden Handlauf."])
DECISIONS=bilingual_decisions([["Bolts, elastomer and laminated glass edge.","Bolzen, Elastomer und Verbundglaskante."],["Continuous handrail and shoe remain separate.","Handlauf und Fußprofil bleiben getrennt."],["Thin glass beside the dark clamp.","Dünnes Glas neben dunkler Klemmung."],["One tall pane on an anchored shoe.","Hohe Scheibe auf verankertem Schuh."]],["Two glass plies stand in a bolted clamping shoe beneath a slender continuous handrail.","Zwei Glasscheiben stehen im verschraubten Klemmschuh unter einem durchgehenden Handlauf."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all base shoe W y/12 1 0,0,0,150,1000 0,15,0,150,1000
all plate2 shoe L y/12 1 -23,15,0,7.5,998 -23,118,0,7.5,998
all strip2 shoe K y/12 2 -12.65,20,0,2,994 -12.65,115,0,2,994
all plate48 shoe L y/12 1 23,15,0,7.5,998 23,118,0,7.5,998
all strip48 shoe K y/12 2 12.65,20,0,2,994 12.65,115,0,2,994
all rear-ply panel W y/12 0 -5.75,28,0,5,998 -5.75,1083,0,5,998
all interlayer panel L y/12 3 0,28,0,0.75,998 0,1083,0,0.75,998
all face-ply panel L y/12 0 5.75,28,0,5,998 5.75,1083,0,5,998
all tube panel W z/2 1 0,1079,-1000,21.2,21.2 0,1079,1000,21.2,21.2
50/100 bolt5 shoe K x/5 1 -35,67,-900,9,9 35,67,-900,9,9
50/100 bolt305 shoe K x/5 1 -35,67,-600,9,9 35,67,-600,9,9
50/100 bolt605 shoe K x/5 1 -35,67,-300,9,9 35,67,-300,9,9
50/100 bolt905 shoe K x/5 1 -35,67,0,9,9 35,67,0,9,9
50/100 bolt1205 shoe K x/5 1 -35,67,300,9,9 35,67,300,9,9
50/100 bolt1505 shoe K x/5 1 -35,67,600,9,9 35,67,600,9,9
50/100 bolt1805 shoe K x/5 1 -35,67,900,9,9 35,67,900,9,9
50 shine10 panel W y/2 0 11,331,-610,5,5 11,791,-434,5,5
50 shine654 panel W y/2 0 11,331,34,5,5 11,791,210,5,5
50 shine1106 panel W y/2 0 11,331,486,5,5 11,791,662,5,5
"""
def draw(a,s):
    plates(Kit("glass-balustrade",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("glass-balustrade",None,m),s,M,PLATES)
