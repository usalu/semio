"""🖋️ Oak slats span two arched iron end frames with looped armrests."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["oak-timber","steel-painted"]
NOTES=text(*["Oak slats span two arched iron end frames with looped armrests.","Eichenlatten überspannen zwei bogenförmige Eisengestelle mit geschwungenen Armlehnen."])
DECISIONS=bilingual_decisions([["Five seat boards, separate iron arm curves and board bolts.","Fünf Sitzlatten, einzelne Armlehnenbögen und Schraubenköpfe."],["Five boards and three back rails retain daylight between them.","Fünf Latten und drei Lehnenbretter mit offenen Fugen."],["Four broader seat boards define the bench depth.","Vier breitere Sitzbretter zeigen die Banktiefe."],["Three seat strips and two back boards frame the open silhouette.","Drei Sitzlatten und zwei Lehnenbretter bilden die offene Silhouette."]],["Oak slats span two arched iron end frames with looped armrests.","Eichenlatten überspannen zwei bogenförmige Eisengestelle mit geschwungenen Armlehnen."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all tie ground K x/3 1 124,374,-066,013,014 1676,374,-066,013,014
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))
    boards={"50":5,"100":5,"200":4,"500":3}[s];pitch=.54/boards
    for j in range(boards):
        z=-.24+(j+.5)*pitch; y=.425+.024*(z/.54)
        k.loft(f"seat-{j}","seat","white","y",[(.90,y-.024,z,.895,pitch*.45),(.90,y+.009,z,.900,pitch*.47),(.90,y+.017,z,.896,pitch*.44)],e=15,z=(z+pitch*.47,1.8,y+.018),material=M[0])
    rows=[(.575,-.219,.046),(.687,-.251,.048),(.802,-.276,.045)] if s!="500" else [(.611,-.228,.069),(.783,-.268,.064)]
    for j,(y,z,h) in enumerate(rows):
        k.loft(f"back-{j}","backrest","white","y",[(.90,y-h,z+.011,.898,.016),(.90,y+h,z-.011,.898,.016)],e=18,z=(z+.028,1.8,y+h),material=M[0])
    for tag,x in (("left",.12),("right",1.68)):
        b="end-"+tag
        for side,sign in (("rear",-1),("front",1)):
            k.loft(f"foot-{tag}-{side}",b,"black","y",[(x,.001,sign*.223,.030,.045),(x,.059,sign*.213,.016,.018),(x,.331,sign*.130,.016,.021),(x,.398,sign*.181,.020,.025)],e=3,z=(max(sign*.223,sign*.13)+.045,x+.031,.4),material=M[1])
        k.loft("rest-"+tag,b,"black","z",[(x,.438,-.220,.019,.017),(x,.600,-.177,.017,.021),(x,.622,-.117,.021,.018),(x,.638,.166,.021,.018),(x,.620,.225,.020,.017),(x,.559,.245,.017,.016),(x,.425,.205,.016,.018)],e=3,z=(.265,x+.022,.660),material=M[1])
        k.loft("back-post-"+tag,b,"black","y",[(x,.338,-.140,.017,.021),(x,.451,-.190,.016,.022),(x,.802,-.282,.016,.021)],e=3,z=(-.122,x+.020,.804),material=M[1])
        k.loft("cradle-"+tag,b,"black","z",[(x,.380,-.248,.021,.017),(x,.398,.263,.021,.019)],e=5,z=(.264,x+.023,.418),material=M[1])
        if s=="50":
            for j,(y,z,h) in enumerate(rows):
                k.loft(f"bolt-{tag}-{j}", "backrest","black","z",[(x,y,z+.014,.008,.008),(x,y,z+.020,.006,.006)],e=2,z=(z+.022,x+.009,y+.009),material=M[1])
def draw(a,s):
    figure(Kit("park-bench",a,None),s)
def model(m,s):
    figure(Kit("park-bench",None,m),s)
