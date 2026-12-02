"""🖋️ A low grip deck and inclined folding column lead to a slim crossbar."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['anodised', 'rubber', 'griptape', 'plastic', 'steel-disc', 'motor-alloy']
NOTES=text(*["A low grip deck and inclined folding column lead to a slim crossbar.","Ein flaches Trittbrett und die geneigte Klappsäule führen zum schmalen Lenker."])
DECISIONS=bilingual_decisions([["Brake disc, motor hub and deck grip.","Bremsscheibe, Motornabe und Trittfläche."],["Hub and fork read separately.","Nabe und Gabel sind getrennt lesbar."],["Dark tyres frame the low deck.","Dunkle Reifen rahmen das niedrige Brett."],["Column and grips define the folded volume.","Säule und Griffe definieren das Klappvolumen."]],["A low grip deck and inclined folding column lead to a slim crossbar.","Ein flaches Trittbrett und die geneigte Klappsäule führen zum schmalen Lenker."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all platform deck W x/8 0 -390,110,0,19,63 -300,94,0,32,78 214,94,0,32,78 325,169,0,27,42
all grip deck K y/12 2 -66.5,124,0,277.5,70 -66.5,132,0,277.5,70
all neck deck W y/5 0 228,109,0,33,33 365,377,0,33,33
all column stem W y/4 0 365,378,0,24,24 281,1074,0,24,24
all bar stem K z/2 1 280,1080,-215,17,17 280,1080,215,17,17
all display stem D y/12 3 275.5,1082,0,27.5,34 275.5,1112,0,27.5,34
all fork3 fork L y/2 0 430,108,-37,14,14 389,379,-37,14,14
all fork77 fork L y/2 0 430,108,37,14,14 389,379,37,14,14
all rubber-fore wheel-f K z/2 1 430,108,-34,108,108 430,108,34,108,108
50/100/200 hub-fore wheel-f L z/2 5 430,108,-38,55,55 430,108,38,55,55
all rubber-aft wheel-r K z/2 1 -430,108,-34,108,108 -430,108,34,108,108
50/100/200 hub-aft wheel-r L z/2 5 -430,108,-38,55,55 -430,108,38,55,55
all rear-guard deck W x/5 3 -550,173,0,6,36 -490,212,0,9,38 -425,229,0,8,39 -350,199,0,8,35
50/100 lever stem W z/2 0 265,1073,98,7,7 231,1062,180,7,7
"""
def draw(a,s):
    plates(Kit("electric-kick-scooter",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("electric-kick-scooter",None,m),s,M,PLATES)
