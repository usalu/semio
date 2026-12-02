"""🖋️ Three oak-look cabinets combine linen doors, a mirrored drinks bar and an open television recess."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['oak-decor-chipboard', 'oak-decor-mdf', 'hardboard', 'float-glass', 'mirror-glass', 'beech-knob', 'chrome-steel', 'zinc-plated-steel', 'moving-blanket', 'lamp-glass']
NOTES=text(*["Three oak-look cabinets combine linen doors, a mirrored drinks bar and an open television recess.","Drei Eichedekor-Schränke verbinden Wäschefach, Spiegelbar und offene Fernsehnische."])
DECISIONS=bilingual_decisions([["Door glass, handles, bar stays and price tag.","Türglas, Griffe, Klappenhalter und Preisschild."],["Glass glints over the paired drawers.","Glanzreflexe über den zwei Schüben."],["Three cabinets retain working fronts.","Drei Korpusse behalten bewegliche Fronten."],["Dark glazing and a deep TV niche.","Dunkle Verglasung und tiefe Fernsehnische."]],["Three oak-look cabinets combine linen doors, a mirrored drinks bar and an open television recess.","Drei Eichedekor-Schränke verbinden Wäschefach, Spiegelbar und offene Fernsehnische."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all pads blankets W y/12 8 250,0,0,280,1350 250,12,0,280,1350
all wall-00 linen-body W y/12 0 241,12,459,241,9 241,2012,459,241,9
all wall-01 linen-body W y/12 0 241,12,1341,241,9 241,2012,1341,241,9
all lid-0 linen-body W y/12 0 250,1994,900,250,450 250,2012,900,250,450
all base-0 linen-body W y/12 0 241,65,900,241,438 241,91,900,241,438
all back-0 linen-body K y/12 2 4,84,900,3,439 4,1994,900,3,439
all wall-10 centre-body W y/12 0 241,12,-441,241,9 241,2012,-441,241,9
all wall-11 centre-body W y/12 0 241,12,441,241,9 241,2012,441,241,9
all lid-1 centre-body W y/12 0 250,1994,0,250,450 250,2012,0,250,450
all base-1 centre-body W y/12 0 241,65,0,241,438 241,91,0,241,438
all back-1 centre-body K y/12 2 4,84,0,3,439 4,1994,0,3,439
all wall-20 tv-body W y/12 0 241,12,-1341,241,9 241,2012,-1341,241,9
all wall-21 tv-body W y/12 0 241,12,-459,241,9 241,2012,-459,241,9
all lid-2 tv-body W y/12 0 250,1994,-900,250,450 250,2012,-900,250,450
all base-2 tv-body W y/12 0 241,65,-900,241,438 241,91,-900,241,438
all back-2 tv-body K y/12 2 4,84,-900,3,439 4,1994,-900,3,439
all leaf-0 linen-door-p W y/12 1 490.5,94,1125,9.5,223 490.5,1990,1125,9.5,223
50/100/200 knob-0 linen-door-p K y/12 5 510,317,1125,12,13 510,337,1125,12,13
all leaf-1 linen-door-m W y/12 1 490.5,94,675,9.5,223 490.5,1990,675,9.5,223
all leaf-2 centre-door-p W y/12 1 490.5,872,225,9.5,223 490.5,1990,225,9.5,223
all glass-2 centre-door-p K y/12 3 501.5,912,225,1.5,186 501.5,1950,225,1.5,186
50/100 glint-2 centre-door-p W y/6 3 504,1390,110,1,5 504,1760,265,1,10
50/100/200 knob-2 centre-door-p K y/12 5 510,1095,225,12,13 510,1115,225,12,13
all leaf-3 centre-door-m W y/12 1 490.5,872,-225,9.5,223 490.5,1990,-225,9.5,223
all glass-3 centre-door-m K y/12 3 501.5,912,-225,1.5,186 501.5,1950,-225,1.5,186
50/100 glint-3 centre-door-m W y/6 3 504,1390,-340,1,5 504,1760,-185,1,10
50/100/200 knob-3 centre-door-m K y/12 5 510,1095,-225,12,13 510,1115,-225,12,13
all leaf-4 tv-door-lp W y/12 1 490.5,94,-675,9.5,223 490.5,446,-675,9.5,223
50/100/200 knob-4 tv-door-lp K y/12 5 510,317,-675,12,13 510,337,-675,12,13
all leaf-5 tv-door-lm W y/12 1 490.5,94,-1125,9.5,223 490.5,446,-1125,9.5,223
50/100/200 knob-5 tv-door-lm K y/12 5 510,317,-1125,12,13 510,337,-1125,12,13
all leaf-6 tv-door-up W y/12 1 490.5,1373,-675,9.5,223 490.5,1991,-675,9.5,223
50/100/200 knob-6 tv-door-up K y/12 5 510,1596,-675,12,13 510,1616,-675,12,13
all leaf-7 tv-door-um W y/12 1 490.5,1373,-1125,9.5,223 490.5,1991,-1125,9.5,223
50/100/200 knob-7 tv-door-um K y/12 5 510,1596,-1125,12,13 510,1616,-1125,12,13
all flap flap W y/12 1 491.5,452,0,9.5,445 491.5,865,0,9.5,445
all mirror centre-body K y/12 4 9.5,460,0,1.5,429 9.5,857,0,1.5,429
all sill tv-body W y/12 0 241,440,-900,241,441 241,458,-900,241,441
all shelf tv-body W y/12 0 241,1352,-900,241,441 241,1370,-900,241,441
50 label centre-door-p W y/12 1 504,1798,95.5,1,27.5 504,1846,95.5,1,27.5
all tray-0 drawer-1 W y/12 0 270,112,0,210,420 270,212,0,210,420
all front-0 drawer-1 W y/12 1 490.5,99,0,9.5,445 490.5,257,0,9.5,445
all pull-0 drawer-1 K y/12 6 514.5,175,0,14.5,72 514.5,187,0,14.5,72
all tray-1 drawer-2 W y/12 0 270,292,0,210,420 270,392,0,210,420
all front-1 drawer-2 W y/12 1 490.5,279,0,9.5,445 490.5,437,0,9.5,445
all pull-1 drawer-2 K y/12 6 514.5,355,0,14.5,72 514.5,367,0,14.5,72
"""
def draw(a,s):
    plates(Kit("used-wall-unit",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-wall-unit",None,m),s,M,PLATES)
