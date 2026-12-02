"""🖋️ A tall boiler case carries a burner eye above its recessed controls and five tails."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['painted-steel', 'polycarbonate', 'sight-glass', 'burner-mesh', 'flue-pipe', 'brass', 'galvanised-steel', 'stainless-steel', 'die-cast-aluminium']
NOTES=text(*["A tall boiler case carries a burner eye above its recessed controls and five tails.","Ein hohes Kesselgehäuse trägt ein Brennerauge über dem Bedienfeld und fünf Anschlüssen."])
DECISIONS=bilingual_decisions([["Five unions, display and burner glass.","Fünf Verschraubungen, Anzeige und Brennerglas."],["Separate flue and valve tails.","Getrennte Abgasleitung und Anschlussenden."],["Control band breaks the white face.","Ein Bedienband gliedert die helle Front."],["A tall shell below a flue collar.","Hohes Gehäuse unter Abgaskragen."]],["A tall boiler case carries a burner eye above its recessed controls and five tails.","Ein hohes Kesselgehäuse trägt ein Brennerauge über dem Bedienfeld und fünf Anschlüssen."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all shell casing W y/9 0 0,65,-3,220,172 0,770,-3,220,172
all control-strip casing L y/12 1 0,91,169.5,168,3.5 0,187,169.5,168,3.5
all display casing K y/12 1 -59,127,174,50,2 -59,164,174,50,2
all dial mode-knob W z/2 1 40,140,176,23,23 40,140,171,23,23
all sight casing K z/2 2 0,541,175,27,27 0,541,167,27,27
all flue collar L y/2 4 0,770,-0,65,65 0,783,-0,63,63 0,783.5,-0,46,46 0,820,-0,46,46
all tail2 connections L y/2 5 -148,0,-0,12,12 -148,70,-0,12,12
50/100 union2 connections K y/5 5 -148,28,-0,18,18 -148,42,-0,18,18
all tail75 connections L y/2 5 -75,0,-0,12,12 -75,70,-0,12,12
50/100 union75 connections K y/5 5 -75,28,-0,18,18 -75,42,-0,18,18
all tail150 connections L y/2 5 0,0,-0,12,12 0,70,-0,12,12
50/100 union150 connections K y/5 5 0,28,-0,18,18 0,42,-0,18,18
all tail225 connections L y/2 5 75,0,-0,12,12 75,70,-0,12,12
50/100 union225 connections K y/5 5 75,28,-0,18,18 75,42,-0,18,18
all tail298 connections L y/2 5 148,0,-0,12,12 148,70,-0,12,12
50/100 union298 connections K y/5 5 148,28,-0,18,18 148,42,-0,18,18
50 pointer mode-knob K y/2 1 40,141,176,2,2 40,156,176,2,2
"""
def draw(a,s):
    plates(Kit("gas-boiler",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("gas-boiler",None,m),s,M,PLATES)
