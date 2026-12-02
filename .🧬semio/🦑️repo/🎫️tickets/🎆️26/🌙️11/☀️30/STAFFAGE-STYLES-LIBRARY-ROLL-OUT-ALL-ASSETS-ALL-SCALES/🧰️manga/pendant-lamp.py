"""🖋️ A long textile drop carries a domed enamel shade and exposed bulb tip."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['bulb-glass', 'brass-lacquered', 'enamel-white', 'textile-cord', 'rose-polymer']
NOTES=text(*["A long textile drop carries a domed enamel shade and exposed bulb tip.","Eine lange Textilzuleitung trägt Emailleschirm und sichtbare Glaskuppe."])
DECISIONS=bilingual_decisions([["Socket, rolled lip and glass bulb.","Fassung, Rollrand und Glaskolben."],["Separate brass neck above shade.","Abgesetzter Messinghals über dem Schirm."],["Dark cord and white dome.","Dunkle Schnur und helle Kuppel."],["Ceiling rose and suspended shade.","Baldachin und Hängeschirm."]],["A long textile drop carries a domed enamel shade and exposed bulb tip.","Eine lange Textilzuleitung trägt Emailleschirm und sichtbare Glaskuppe."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all rose rose W y/2 4 0,775,0,36,36 0,797,0,46,46 0,800,0,47,47
all cord cord K y/2 3 0,175,0,3,3 0,778,0,3,3
all socket holder L y/2 1 0,94,0,18,18 0,173,0,19,19 0,178,0,12,12
all shade shade W y/2 2 0,30,0,133,133 0,46,0,130,130 0,81,0,111,111 0,121,0,73,73 0,148,0,24,24
50/100 rim shade K y/2 2 0,28,0,133,133 0,32,0,133,133
all bulb bulb W y/2 0 0,0,0,7,7 0,9,0,22,22 0,34,0,31,31 0,61,0,26,26 0,95,0,13,13
"""
def draw(a,s):
    plates(Kit("pendant-lamp",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("pendant-lamp",None,m),s,M,PLATES)
