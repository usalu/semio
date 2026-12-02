"""🖋️ A toned match floor is divided by the centre line and paired attack lines."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['pvc-court', 'pvc-free-zone', 'line-paint', 'plywood-birch', 'pu-foam-elastic', 'brass-cover']
NOTES=text(*["A toned match floor is divided by the centre line and paired attack lines.","Mittellinie und beidseitige Angriffslinien gliedern den getönten Hallenboden."])
DECISIONS=bilingual_decisions([["Attack dashes, service marks and floor layers","Angriffslinienstriche, Aufschlagmarken und Bodenschichten"],["Service marks and attack extensions","Aufschlagmarken und Linienverlängerungen"],["Playing rectangle with five transverse lines","Spielfeld mit fünf Querlinien"],["Indoor floor and attack zones","Hallenboden und Angriffszonen"]],["A toned match floor is divided by the centre line and paired attack lines.","Mittellinie und beidseitige Angriffslinien gliedern den getönten Hallenboden."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foam floor D x/12 4 -15500,-32.5,0,7.5,9500 15500,-32.5,0,7.5,9500
all ply floor W x/12 3 -15500,-16,0,9,9500 15500,-16,0,9,9500
all apron floor W x/12 1 -15500,-3.5,0,3.5,9500 15500,-3.5,0,3.5,9500
all playing-surface floor L x/12 0 -9000,-0.925,0,1.075,4500 9000,-0.925,0,1.075,4500
all line-0 floor K x/12 2 -9000,0.55,0,0.35,4500 -8950,0.55,0,0.35,4500
all line-5975 floor K x/12 2 -3025,0.55,0,0.35,4500 -2975,0.55,0,0.35,4500
all line-8975 floor K x/12 2 -25,0.55,0,0.35,4500 25,0.55,0,0.35,4500
all line-11975 floor K x/12 2 2975,0.55,0,0.35,4500 3025,0.55,0,0.35,4500
all line-17950 floor K x/12 2 8950,0.55,0,0.35,4500 9000,0.55,0,0.35,4500
all side-0 floor K x/12 2 -9000,0.55,-4475,0.35,25 9000,0.55,-4475,0.35,25
50/100 dash-000 floor K x/12 2 -3025,0.55,-4725,0.35,75 -2975,0.55,-4725,0.35,75
50/100 dash-001 floor K x/12 2 -3025,0.55,-5075,0.35,75 -2975,0.55,-5075,0.35,75
50/100 dash-002 floor K x/12 2 -3025,0.55,-5425,0.35,75 -2975,0.55,-5425,0.35,75
50/100 dash-003 floor K x/12 2 -3025,0.55,-5775,0.35,75 -2975,0.55,-5775,0.35,75
50/100 dash-004 floor K x/12 2 -3025,0.55,-6125,0.35,75 -2975,0.55,-6125,0.35,75
50/100 dash-060000 floor K x/12 2 2975,0.55,-4725,0.35,75 3025,0.55,-4725,0.35,75
50/100 dash-060001 floor K x/12 2 2975,0.55,-5075,0.35,75 3025,0.55,-5075,0.35,75
50/100 dash-060002 floor K x/12 2 2975,0.55,-5425,0.35,75 3025,0.55,-5425,0.35,75
50/100 dash-060003 floor K x/12 2 2975,0.55,-5775,0.35,75 3025,0.55,-5775,0.35,75
50/100 dash-060004 floor K x/12 2 2975,0.55,-6125,0.35,75 3025,0.55,-6125,0.35,75
50/100 service-00 floor K x/12 2 -9350,0.55,-4475,0.35,25 -9200,0.55,-4475,0.35,25
50/100 service-20 floor K x/12 2 9200,0.55,-4475,0.35,25 9350,0.55,-4475,0.35,25
all side-2 floor K x/12 2 -9000,0.55,4475,0.35,25 9000,0.55,4475,0.35,25
50/100 dash-200 floor K x/12 2 -3025,0.55,4725,0.35,75 -2975,0.55,4725,0.35,75
50/100 dash-201 floor K x/12 2 -3025,0.55,5075,0.35,75 -2975,0.55,5075,0.35,75
50/100 dash-202 floor K x/12 2 -3025,0.55,5425,0.35,75 -2975,0.55,5425,0.35,75
50/100 dash-203 floor K x/12 2 -3025,0.55,5775,0.35,75 -2975,0.55,5775,0.35,75
50/100 dash-204 floor K x/12 2 -3025,0.55,6125,0.35,75 -2975,0.55,6125,0.35,75
50/100 dash-260000 floor K x/12 2 2975,0.55,4725,0.35,75 3025,0.55,4725,0.35,75
50/100 dash-260001 floor K x/12 2 2975,0.55,5075,0.35,75 3025,0.55,5075,0.35,75
50/100 dash-260002 floor K x/12 2 2975,0.55,5425,0.35,75 3025,0.55,5425,0.35,75
50/100 dash-260003 floor K x/12 2 2975,0.55,5775,0.35,75 3025,0.55,5775,0.35,75
50/100 dash-260004 floor K x/12 2 2975,0.55,6125,0.35,75 3025,0.55,6125,0.35,75
50/100 service-02 floor K x/12 2 -9350,0.55,4475,0.35,25 -9200,0.55,4475,0.35,25
50/100 service-22 floor K x/12 2 9200,0.55,4475,0.35,25 9350,0.55,4475,0.35,25
"""
def draw(a,s):
    plates(Kit("volleyball-court",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("volleyball-court",None,m),s,M,PLATES)
