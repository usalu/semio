"""🖋️ Slumped cushions sit on two separated sofa sections beside a bag of unscrewed feet."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['fabric-worn', 'fabric-faded', 'pu-foam', 'fibre-fill', 'chipboard-p2', 'spruce-c24', 'spring-steel', 'beech-lacquered', 'moving-blanket', 'hardboard', 'pp-woven']
NOTES=text(*["Slumped cushions sit on two separated sofa sections beside a bag of unscrewed feet.","Eingesunkene Polster liegen auf zwei getrennten Sofateilen neben einem Beutel abgeschraubter Füße."])
DECISIONS=bilingual_decisions([["Feet, cushion piping and tote rim.","Füße, Polsterkeder und Beutelrand."],["Loose back cushions and the feet bag.","Lose Rückenpolster und Fußbeutel."],["Separate chaise and twin seat pads.","Separate Chaiselongue und zwei Sitzpolster."],["Two blanket silhouettes keep the modules apart.","Zwei Deckenumrisse trennen die Module."]],["Slumped cushions sit on two separated sofa sections beside a bag of unscrewed feet.","Eingesunkene Polster liegen auf zwei getrennten Sofateilen neben einem Beutel abgeschraubter Füße."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all mat-main blanket-main W y/12 8 825,0,-242.5,950,767.5 825,8,-242.5,950,767.5
all mat-chaise blanket-chaise W y/12 8 2262.5,0,-487.5,487.5,1012.5 2262.5,16,-487.5,487.5,1012.5
all base-main main K y/12 4 825,8,1,825,471 825,207,1,825,471
all base-long chaise K y/12 4 2275,16,-475,475,950 2275,215,-475,475,950
all arm main W y/5 1 90,156,-2.5,90,458.5 90,554,-2.5,90,458.5
all long-arm chaise W y/5 1 2660,165,-466,90,924 2660,543,-466,90,924
all seat-0 seat-1 W y/5 0 547,202,-153,353,305 547,243,-153,365,314 547,360,-153,365,314 547,389,-153,346,297
all back-0 back-1 W y/4 0 547,369,207,343,89 547,460,225,365,124 547,686,306,365,103 547,767,329,334,68
50/100 edge-0 seat-1 K y/12 0 547,355,-461,358,3 547,362,-461,358,3
50 crease-0 back-1 K y/12 0 482.5,659,206.5,35.5,3.5 482.5,664,206.5,35.5,3.5
all seat-1 seat-2 W y/5 0 1282,202,-150,353,307 1282,243,-150,365,316 1282,360,-150,365,316 1282,389,-150,346,299
all back-1 back-2 W y/4 0 1282,369,207,343,89 1282,460,225,365,124 1282,686,306,365,103 1282,763,329,334,68
50/100 edge-1 seat-2 K y/12 0 1282,355,-460,358,3 1282,362,-460,358,3
50 crease-1 back-2 K y/12 0 1217.5,659,206.5,35.5,3.5 1217.5,664,206.5,35.5,3.5
all seat-2 chaise-seat W y/5 0 2185,202,-610,371,782 2185,243,-610,383,791 2185,360,-610,383,791 2185,389,-610,364,774
all back-2 chaise-back W y/4 0 2185,369,207,361,89 2185,460,225,383,124 2185,686,306,383,103 2185,759,329,352,68
50/100 edge-2 chaise-seat K y/12 0 2185,355,-1395,376,3 2185,362,-1395,376,3
50 crease-2 chaise-back K y/12 0 2120.5,659,206.5,35.5,3.5 2120.5,664,206.5,35.5,3.5
all tote tote W y/6 10 800,8,-1000,135,60 800,66,-1000,135,60
all foot-0 foot-1 K y/2 7 709,10,-970,20,20 709,108,-970,24,24
all foot-1 foot-2 K y/2 7 770,10,-970,20,20 770,108,-970,24,24
all foot-2 foot-3 K y/2 7 830,10,-970,20,20 830,108,-970,24,24
all foot-3 foot-4 K y/2 7 891,10,-970,20,20 891,108,-970,24,24
all foot-4 foot-5 K y/2 7 709,10,-1030,20,20 709,108,-1030,24,24
all foot-5 foot-6 K y/2 7 770,10,-1030,20,20 770,108,-1030,24,24
all foot-6 foot-7 K y/2 7 830,10,-1030,20,20 830,108,-1030,24,24
all foot-7 foot-8 K y/2 7 891,10,-1030,20,20 891,108,-1030,24,24
50/100/200 bag-rim tote K y/12 10 799.5,62,-1057.5,133.5,2.5 799.5,69,-1057.5,133.5,2.5
"""
def draw(a,s):
    plates(Kit("used-corner-sofa",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-corner-sofa",None,m),s,M,PLATES)
