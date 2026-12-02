"""🖋️ Twin continuous rails follow two concrete runs and a middle landing."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['concrete', 'steel']
NOTES=text(*["Twin continuous rails follow two concrete runs and a middle landing.","Zwei durchgehende Geländer folgen zwei Betonläufen und einem Zwischenpodest."])
DECISIONS=bilingual_decisions([["Kerb lips and handrail posts","Radabweiser und Geländerpfosten"],["Handrails and level rest landing","Handläufe und Ruhepodest"],["Two graded runs and kerbs","Zwei Gefälleläufe und Borde"],["Continuous ramp profile","Durchgehendes Rampenprofil"]],["Twin continuous rails follow two concrete runs and a middle landing.","Zwei durchgehende Geländer folgen zwei Betonläufen und einem Zwischenpodest."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all slab-0 body W x/12 0 1200,2.5,0,2.5,699 1500,2.5,0,2.5,699
all kerb-00 body L x/10 0 1200,55,-665,50,35 1500,55,-665,50,35
all handrail-00 handrail D x/2 1 1200,855,-665,21,21 1500,855,-665,21,21
all post-000 handrail D y/2 1 1350,93,-665,15,15 1350,855,-665,15,15
all kerb-02 body L x/10 0 1200,55,665,50,35 1500,55,665,50,35
all handrail-02 handrail D x/2 1 1200,855,665,21,21 1500,855,665,21,21
all post-020 handrail D y/2 1 1350,93,665,15,15 1350,855,665,15,15
all slab-1 body W x/12 0 1500,2.5,0,2.5,699 5100,150,0,150,699
all kerb-10 body L x/10 0 1500,55,-665,50,35 5100,350,-665,50,35
all handrail-10 handrail D x/2 1 1500,855,-665,21,21 5100,1150,-665,21,21
all post-100 handrail D y/2 1 2100,142.167,-665,15,15 2100,904.167,-665,15,15
all post-101 handrail D y/2 1 3300,240.5,-665,15,15 3300,1002.5,-665,15,15
all post-102 handrail D y/2 1 4500,338.833,-665,15,15 4500,1100.833,-665,15,15
all kerb-12 body L x/10 0 1500,55,665,50,35 5100,350,665,50,35
all handrail-12 handrail D x/2 1 1500,855,665,21,21 5100,1150,665,21,21
all post-120 handrail D y/2 1 2100,142.167,665,15,15 2100,904.167,665,15,15
all post-121 handrail D y/2 1 3300,240.5,665,15,15 3300,1002.5,665,15,15
all post-122 handrail D y/2 1 4500,338.833,665,15,15 4500,1100.833,665,15,15
all slab-2 body W x/12 0 5100,150,0,150,699 6600,150,0,150,699
all kerb-20 body L x/10 0 5100,350,-665,50,35 6600,350,-665,50,35
all handrail-20 handrail D x/2 1 5100,1150,-665,21,21 6600,1150,-665,21,21
all post-200 handrail D y/2 1 5850,388,-665,15,15 5850,1150,-665,15,15
all kerb-22 body L x/10 0 5100,350,665,50,35 6600,350,665,50,35
all handrail-22 handrail D x/2 1 5100,1150,665,21,21 6600,1150,665,21,21
all post-220 handrail D y/2 1 5850,388,665,15,15 5850,1150,665,15,15
all slab-3 body W x/12 0 6600,150,0,150,699 10200,300,0,300,699
all kerb-30 body L x/10 0 6600,350,-665,50,35 10200,650,-665,50,35
all handrail-30 handrail D x/2 1 6600,1150,-665,21,21 10200,1450,-665,21,21
all post-300 handrail D y/2 1 7200,438,-665,15,15 7200,1200,-665,15,15
all post-301 handrail D y/2 1 8400,538,-665,15,15 8400,1300,-665,15,15
all post-302 handrail D y/2 1 9600,638,-665,15,15 9600,1400,-665,15,15
all kerb-32 body L x/10 0 6600,350,665,50,35 10200,650,665,50,35
all handrail-32 handrail D x/2 1 6600,1150,665,21,21 10200,1450,665,21,21
all post-320 handrail D y/2 1 7200,438,665,15,15 7200,1200,665,15,15
all post-321 handrail D y/2 1 8400,538,665,15,15 8400,1300,665,15,15
all post-322 handrail D y/2 1 9600,638,665,15,15 9600,1400,665,15,15
all slab-4 body W x/12 0 10200,300,0,300,699 11700,300,0,300,699
all kerb-40 body L x/10 0 10200,650,-665,50,35 11700,650,-665,50,35
all handrail-40 handrail D x/2 1 10200,1450,-665,21,21 11700,1450,-665,21,21
all post-400 handrail D y/2 1 10950,688,-665,15,15 10950,1450,-665,15,15
all kerb-42 body L x/10 0 10200,650,665,50,35 11700,650,665,50,35
all handrail-42 handrail D x/2 1 10200,1450,665,21,21 11700,1450,665,21,21
all post-420 handrail D y/2 1 10950,688,665,15,15 10950,1450,665,15,15
"""
def draw(a,s):
    plates(Kit("wheelchair-ramp",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("wheelchair-ramp",None,m),s,M,PLATES)
