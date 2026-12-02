"""🖋️ Five granite blocks and their scissor clamp wait beside a stepped concrete bed."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['granite', 'old-mortar', 'softwood', 'foundation-concrete', 'clamp-steel', 'grip-rubber']
NOTES=text(*["Five granite blocks and their scissor clamp wait beside a stepped concrete bed.","Fünf Granitblöcke mit Scherenzange liegen neben dem abgestuften Betonbett."])
DECISIONS=bilingual_decisions([["Footwear hollows, worn noses and pintle sockets.","Trittmulden, rundgelaufene Kanten und Pfostenlöcher."],["Separate courses follow the installation rig.","Einzelne Stufen folgen dem Versetzvorgang."],["Wide bearing surfaces and rounded noses.","Breite Trittflächen und runde Vorderkanten."],["Stack, clamp and stepped foundation.","Stapel, Zange und gestufte Gründung."]],["Five granite blocks and their scissor clamp wait beside a stepped concrete bed.","Fünf Granitblöcke mit Scherenzange liegen neben dem abgestuften Betonbett."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all stone0 step-1 W x/12 0 0,169,0,66,599 22,176,0,74,600 350,175,0,75,600
all stone1 step-2 W x/12 0 400,169,0,66,599 422,176,0,74,600 750,175,0,75,600
all stone2 step-3 W x/12 0 800,169,0,66,599 822,176,0,74,600 1150,175,0,75,600
all stone3 step-4 W z/12 0 575,404,-415,600,74 575,405,-95,600,75 575,396,-65,600,66
50/100 plug3 step-4 D y/2 1 172,480,-240,15,15 172,481,-240,14,14
all stone4 step-5 W z/12 0 575,404,70,600,74 575,405,390,600,75 575,396,420,600,66
50/100 plug4 step-5 D y/2 1 172,480,245,15,15 172,481,245,14,14
all bearer68 bearers L y/12 2 68,0,0,65,620 68,100,0,65,620
all bearer1045 bearers L y/12 2 1045,0,0,65,620 1045,100,0,65,620
all batten5 battens L y/12 2 575,250,-240,615,36 575,330,-240,615,36
all batten490 battens L y/12 2 575,250,245,615,36 575,330,245,615,36
all bed0 foundation L y/12 3 1725,0,0,175,609 1725,55,0,175,609
all bed1 foundation L y/12 3 2025,0,0,175,609 2025,205,0,175,609
all bed2 foundation L y/12 3 2325,0,0,175,609 2325,355,0,175,609
all bed3 foundation L y/12 3 2625,0,0,175,609 2625,505,0,175,609
all bed4 foundation L y/12 3 2925,0,0,175,609 2925,655,0,175,609
all jawa clamp K z/2 4 575,421,235,16,16 575,729,568,16,16
all uppera clamp W y/2 4 575,729,568,12,12 575,1024,426,12,12
all pada clamp D y/12 5 575.5,399,235,53.5,10 575.5,461,235,53.5,10
all jawb clamp K z/2 4 575,729,283,16,16 575,421,596,16,16
all upperb clamp W y/2 4 575,729,283,12,12 575,1024,426,12,12
all padb clamp D y/12 5 575.5,399,596,53.5,10 575.5,461,596,53.5,10
all link clamp K y/2 4 575,1016,425,12,12 575,1199,425,12,12
50/100 mortar step-1 L y/12 1 110.5,113,618.5,80.5,24.5 110.5,179,618.5,80.5,24.5
"""
def draw(a,s):
    plates(Kit("reclaimed-stone-steps",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("reclaimed-stone-steps",None,m),s,M,PLATES)
