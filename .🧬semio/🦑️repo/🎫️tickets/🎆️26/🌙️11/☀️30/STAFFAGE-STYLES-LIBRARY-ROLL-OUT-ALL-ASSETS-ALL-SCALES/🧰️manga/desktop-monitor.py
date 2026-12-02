"""🖋️ A gently raked panel balances on a narrow pedestal and shallow foot."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['bezel-plastic', 'housing-plastic', 'stand-plastic', 'display-glass', 'rubber-foot']
NOTES=text(*["A gently raked panel balances on a narrow pedestal and shallow foot.","Ein leicht geneigtes Panel steht auf schlankem Hals und flachem Fuß."])
DECISIONS=bilingual_decisions([["Screen gasket, vents and switch.","Bildschirmdichtung, Schlitze und Schalter."],["A shallow bezel surrounds the glass.","Ein schmaler Rahmen fasst das Glas."],["The neck meets a broad base.","Ein schmaler Hals sitzt auf breitem Fuß."],["Separate screen and foot volumes.","Getrennte Bildschirm- und Fußkörper."]],["A gently raked panel balances on a narrow pedestal and shallow foot.","Ein leicht geneigtes Panel steht auf schlankem Hals und flachem Fuß."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot base D y/6 2 9,0,0,105,117 9,9,0,105,117 7,15,0,93,105
all pedestal neck W y/5 2 -38,13,0,32,49 -46,120,0,23,35 -53,238,0,18,42
all rear panel W y/9 1 -45,103,0,13,263 -46,159,0,24,269 -62,354,0,23,270 -72,410,0,10,262
all bezel panel K y/14 0 -26,101,0,4,270 -53,410,0,4,270
all screen panel L y/16 3 -20,112,0,2,262 -46,400,0,2,262
50/100 grille8 panel K y/2 1 -82,300,-72,2,2 -84,333,-72,2,2
50/100 grille26 panel K y/2 1 -82,300,-54,2,2 -84,333,-54,2,2
50/100 grille44 panel K y/2 1 -82,300,-36,2,2 -84,333,-36,2,2
50/100 grille62 panel K y/2 1 -82,300,-18,2,2 -84,333,-18,2,2
50/100 grille80 panel K y/2 1 -82,300,0,2,2 -84,333,0,2,2
50/100 grille98 panel K y/2 1 -82,300,18,2,2 -84,333,18,2,2
50/100 grille116 panel K y/2 1 -82,300,36,2,2 -84,333,36,2,2
50/100 grille134 panel K y/2 1 -82,300,54,2,2 -84,333,54,2,2
50/100 grille152 panel K y/2 1 -82,300,72,2,2 -84,333,72,2,2
50 switch panel W y/12 0 -21,103,244,2,7 -21,106,244,2,7
"""
def draw(a,s):
    plates(Kit("desktop-monitor",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("desktop-monitor",None,m),s,M,PLATES)
