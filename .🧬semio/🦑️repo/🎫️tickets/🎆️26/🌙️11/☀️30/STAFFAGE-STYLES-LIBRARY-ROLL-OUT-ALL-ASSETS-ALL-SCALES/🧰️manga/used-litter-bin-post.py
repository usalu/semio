"""🖋️ A galvanized liner tips from its carrier under a fixed conical rain cap."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['zinc-weathered', 'steel-rusted', 'concrete-weathered', 'paperboard']
NOTES=text(*["A galvanized liner tips from its carrier under a fixed conical rain cap.","Ein verzinkter Einsatz kippt unter der festen Regenhaube aus seinem Tragrahmen."])
DECISIONS=bilingual_decisions([["A dented wall, rolled lip and scrap paper.","Verbeulte Wand, Rollrand und Altpapier."],["Tilt pin, foot ring and residue label.","Kippbolzen, Fußring und Kleberest."],["Bin lip, hood and foot ring.","Eimerrand, Haube und Fußring."],["Separate post, bucket and peaked hood.","Getrennter Pfosten, Eimer und Spitzhaube."]],["A galvanized liner tips from its carrier under a fixed conical rain cap.","Ein verzinkter Einsatz kippt unter der festen Regenhaube aus seinem Tragrahmen."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foundation footing W y/8 2 0,-600,0,150,150 0,0,0,149,150
all post post W y/2 0 0,-500,0,30,30 0,1150,0,30,30
all hood hood W y/2 0 248,1130,0,214,215 248,1144,0,217,215 230,1258,0,36,39 228,1280,0,11,11
all hood-arm hood K x/2 0 0,1140,0,16,16 248,1166,0,16,16
all carrier-171 carrier K x/2 0 1,430,0,12,12 432,431,-171,12,12
all carrier171 carrier K x/2 0 1,430,0,12,12 432,431,171,12,12
all pivot liner K z/2 1 435,430,-183,11,11 435,430,183,11,11
all bottom liner-body W y/2 0 250,445,0,151,154 250,466,0,169,168
all foot-ring liner-body K y/2 1 250,448,0,168,168 250,475,0,170,170
50/100 label liner-body L y/12 3 424.5,676,-4,2.5,36 424.5,729,-4,2.5,36
all scrap litter L y/6 3 253,474,4,125,109 246,516,8,90,94 273,538,-12,47,19
"""
def draw(a,s):
    kit=Kit("used-litter-bin-post",a,None)
    plates(kit,s,M,PLATES)
    profile(kit,"drawn-liner","liner-body","W","y",M[0],"250,463,0,166,166 250,632,0,174,174 250,974,0,185,185 250,984,0,188,188",exp=2)
    profile(kit,"bin-interior","liner-body","D","y",M[0],"250,980,0,179,179 250,982,0,179,179",exp=2)
def model(m,s):
    plates(Kit("used-litter-bin-post",None,m),s,M,PLATES)
    shell=[(0,.162),(.166,.174),(.505,.185),(.516,.189),(.524,.187),(.526,.181),(.519,.178),(.505,.179),(.166,.167),(0,.155),(0,.162)]
    m.rev("rolled-liner","liner-body","white",(.25,.459+m.lift[1],0),(0,1,0),shell,material=M[0])
