"""🖋️ A tapered-flange INP section ends in a riveted double-angle cleat."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['steel-rusted', 'softwood-weathered']
NOTES=text(*["A tapered-flange INP section ends in a riveted double-angle cleat.","Ein INP-Profil mit geneigten Flanschen endet in zwei genieteten Anschlusswinkeln."])
DECISIONS=bilingual_decisions([["Cleat angles, rivet heads and old web holes.","Anschlusswinkel, Nietköpfe und alte Steglöcher."],["The riveted end stands apart from the flame cut.","Der genietete Anschluss hebt sich vom Brennschnitt ab."],["Tapered flanges span two timber bearers.","Geneigte Flansche liegen auf zwei Hölzern."],["Long I-section with retained cleat.","Langes I-Profil mit erhaltenem Anschluss."]],["A tapered-flange INP section ends in a riveted double-angle cleat.","Ein INP-Profil mit geneigten Flanschen endet in zwei genieteten Anschlusswinkeln."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all lower beam W y/12 0 3000,100,0,3000,53 3000,118,0,3000,38
all upper beam W y/12 0 3000,322,0,3000,38 3000,340,0,3000,53
all web beam L y/12 0 3001.5,116,0,2988.5,5 3001.5,326,0,2988.5,5
all angle2 cleat D y/12 0 5966.5,150,-13,39.5,4 5966.5,293,-13,39.5,4
all return2 cleat L y/12 0 6003,150,-39,5,26 6003,293,-39,5,26
50/100 rivet181-2 cleat K z/2 0 5963,181,-21,11,11 5963,181,-5,11,11
50/100 rivet255-2 cleat K z/2 0 5963,255,-21,11,11 5963,255,-5,11,11
all angle28 cleat D y/12 0 5966.5,150,13,39.5,4 5966.5,293,13,39.5,4
all return28 cleat L y/12 0 6003,150,39,5,26 6003,293,39,5,26
50/100 rivet181-28 cleat K z/2 0 5963,181,5,11,11 5963,181,21,11,11
50/100 rivet255-28 cleat K z/2 0 5963,255,5,11,11 5963,255,21,11,11
50/100/200 hole1264 beam K z/2 0 1264,232,4,13,13 1264,232,6,13,13
50/100/200 hole1535 beam K z/2 0 1535,232,4,13,13 1535,232,6,13,13
50/100/200 hole4200 beam K z/2 0 4200,232,4,13,13 4200,232,6,13,13
50/100/200 hole4468 beam K z/2 0 4468,232,4,13,13 4468,232,6,13,13
all bearera bearer-a W y/12 1 1200,0,0,75,300 1200,100,0,75,300
all bearerb bearer-b W y/12 1 4700,0,0,75,300 4700,100,0,75,300
"""
def draw(a,s):
    plates(Kit("reclaimed-steel-i-beam",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("reclaimed-steel-i-beam",None,m),s,M,PLATES)
