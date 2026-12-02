"""🖋️ A black bob rests on a white pillow. The quilt lifts over the sleeper's chest and folds down at the bare feet."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","cotton-underwear","duvet-fill","duvet-cover"]
NOTES=text(*["A black bob rests on a white pillow. The quilt lifts over the sleeper's chest and folds down at the bare feet.","Ein schwarzer Bob ruht auf einem weißen Kissen. Die Steppdecke wölbt sich über der Brust und endet vor den nackten Füßen."])
DECISIONS=bilingual_decisions([["Pillow seam, closed eyelids, hair light and quilt shading.","Kissennaht, geschlossene Lider, Haarlicht und Deckenschatten."],["Seam and eyelids survive the broader quilt cells.","Naht und Lider bleiben bei breiteren Steppfeldern."],["White quilt and a short dark eyelid.","Weiße Decke und kurzer dunkler Lidstrich."],["Bare feet, white cover and black hair carry the sleeping pose.","Nackte Füße, helle Decke und schwarzes Haar kennzeichnen die Schlafhaltung."]],["A black bob rests on a white pillow. The quilt lifts over the sleeper's chest and folds down at the bare feet.","Ein schwarzer Bob ruht auf einem weißen Kissen. Die Steppdecke wölbt sich über der Brust und endet vor den nackten Füßen."],["Fine material grain and individual stitches.","Feine Materialkörnung und einzelne Stiche."])
VOLUME_DECISIONS=DECISIONS
BODY="""
all pillow pillow W y/5 4 269,460,0,194,365 270,489,0,199,397 271,550,0,193,393 272,586,0,139,337
all hips pelvis W x 2 938,554,0,90,130 1045,551,0,100,144 1146,543,0,83,130
all torso torso W x 2 492,554,0,48,80 573,552,0,83,145 690,557,0,102,148 847,548,0,89,130 980,547,0,86,134
all throat neck W x 0 363,593,0,47,42 480,555,0,50,45
all head head W x 0 247,593,0,45,48 295,598,0,82,73 350,606,0,89,77 409,605,0,69,60 439,606,0,31,34
all hair head K x 1 232,595,0,39,42 262,593,0,82,72 299,590,0,94,80 359,555,0,59,76 408,538,0,29,55
all shoulder arm-* W x 0 541,546,157,49,53 627,546,158,54,50 876,541,158,42,37
all forearm forearm-* W x 0 859,541,158,43,38 1016,544,158,37,29 1126,541,158,28,21
all hand hand-* W x 0 1110,540,158,26,20 1175,544,157,33,23 1247,549,156,18,14
all thigh thigh-* W x 0 1021,553,87,76,66 1218,553,87,66,55 1459,537,87,49,44
all shin shank-* W x 0 1434,535,87,50,44 1596,527,87,53,45 1871,507,87,33,28
all foot foot-* W y 0 1870,478,87,30,31 1875,523,87,45,36 1939,625,87,38,33
all toes toe-* W x 0 1921,620,87,30,32 1961,634,87,31,35 1991,634,87,20,23
all turned-corner quilt-4-7-1-1 W z/6 4 1167,455,437,20,10 1160,415,528,24,12 1166,378,647,19,10
all tucked-corner quilt-4-1-2-3 W z/6 4 1124,410,-554,17,8 1115,432,-489,23,11 1113,456,-417,24,12
"""
def figure(k,s):
    plates(k,s,M,BODY)
    from pathlib import Path
    rig=json.loads((Path("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/sleeping-person/🔣️.json")).read_text())["asset"]
    supine=next(p["bones"] for p in rig["poses"] if p["id"]=="supine")
    xs=[599,753,907,1060,1214,1368,1519,1670,1810]
    zs=[-518,-373,-224,-75,74,222,371,518]
    heights=[
        [377,518,618,703,707,622,520,380],[372,521,628,717,714,630,523,375],
        [370,522,624,706,706,626,522,371],[372,522,613,690,692,614,521,371],
        [374,519,608,679,680,609,518,373],[376,519,595,659,661,598,517,372],
        [373,514,579,636,637,581,514,370],[376,513,563,609,611,565,516,373],
        [379,511,551,588,590,551,512,379]]
    thickness,rounding={"50":(5,14),"100":(6,12),"200":(7,10),"500":(8,9)}[s]
    for i,(xa,xb) in enumerate(zip(xs,xs[1:])):
        bone=f"quilt-{i+1}-4-1"
        influence=.18
        lift=1000*influence*supine[bone]["dy"]
        x=(xa+xb)/2
        width=(xb-xa)/2+5
        rows=[]
        for j,z in enumerate(zs):
            y=(heights[i][j]+heights[i+1][j])/2-lift
            rows.append(f"{x},{y},{z},{width},{thickness}")
        profile(k,f"quilt-channel-{i+1}",bone,"L" if i==7 and s in ("50","100") else "W","z",M[4]," ".join(rows),exp=rounding)
        weights=[{"bone":bone,"weight":influence},{"bone":"duvet","weight":1-influence}]
        if k.m:
            k.m.solids[-1]["weights"]=[(bone,influence),("duvet",1-influence)]
        if k.a:
            for view in k.a.views.values():
                view[-1]["weights"]=weights
    for side,sg in (("l",1),("r",-1)):
        stroke(k,"fringe-"+side,"head","K",M[1],"300,655,49,13 342,652,62,1",sg)
        if s!="500":
            stroke(k,"closed-eye-"+side,"head","K",M[0],"367,670,34,6 354,660,57,2",sg)
    if s in ("50","100"):
        stroke(k,"pillow-seam","pillow","L",M[4],"118,556,290,5 167,570,342,2")
    if s=="50":
        stroke(k,"hair-light","head","W",M[1],"263,643,56,5 280,651,61,2")
def draw(a,s):
    figure(Kit("sleeping-person",a,None),s)
def model(m,s):
    figure(Kit("sleeping-person",None,m),s)