"""🖋️ A clipped globe sits just above its stem, with a bright upper cap and a deeply inked lower crescent."""
import os,sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["A clipped globe sits just above its stem, with a bright upper cap and a deeply inked lower crescent.","Eine geschnittene Kugel sitzt über dem kurzen Stamm, mit heller Kappe und dunklem unteren Halbmond."])
DECISIONS=bilingual_decisions([["Paired small leaf marks interrupt the clipped edge.","Gepaarte kleine Blätter unterbrechen die Schnittkante."],["A handful of notches articulates the globe.","Wenige Kerben gliedern die Kugel."],["The crown has one broad turning plane.","Die Krone hat eine breite Schattenfläche."],["A black crescent grounds a white globe.","Ein schwarzer Halbmond erdet die helle Kugel."]],["A clipped globe sits just above its stem, with a bright upper cap and a deeply inked lower crescent.","Eine geschnittene Kugel sitzt über dem kurzen Stamm, mit heller Kappe und dunklem unteren Halbmond."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
def figure(k,s):
    profile(k,"stem","stem","K","y","box-bark","0,0,0,49,46 0,163,0,34,32",exp=2)
    outlines={"50":"0,9,0,71,68 0,51,0,180,185 0,116,0,279,277 0,235,0,363,359 0,390,0,400,398 0,520,0,381,380 0,658,0,300,301 0,753,0,187,190 0,799,0,34,36","100":"0,9,0,72,70 0,88,0,243,244 0,221,0,359,357 0,401,0,400,398 0,581,0,354,355 0,725,0,235,237 0,799,0,36,39","200":"0,9,0,72,70 0,116,0,277,278 0,301,0,387,387 0,440,0,398,395 0,653,0,306,309 0,799,0,39,41","500":"0,11,0,69,67 0,165,0,320,317 0,398,0,400,398 0,634,0,320,320 0,799,0,46,46"}
    profile(k,"globe","crown","W","y","box-leaf",outlines[s],exp=2)
    profile(k,"lower-crescent","crown","K","y","box-leaf","2,9,3,73,71 7,57,9,196,200 8,118,10,285,282 12,172,13,323,320 38,232,34,294,294 113,311,108,197,196",exp=2)
    if s!="500":
        profile(k,"turn","crown","L","y","box-leaf","176,195,119,60,55 232,355,128,125,155 225,485,135,118,149 202,626,96,65,84",exp=2)
    flecks={"50":[(-316,440,193),(-277,577,200),(-214,629,211),(-135,685,218),(-49,700,239),(65,611,309),(130,515,341),(212,363,314),(289,325,248),(337,435,188),(-243,324,293),(-130,247,315),(-39,344,379),(92,408,380)],"100":[(-310,445,194),(-205,632,212),(60,614,309),(283,331,248),(-128,254,315),(92,411,377)],"200":[(-205,625,209),(76,548,337)],"500":[]}
    for i,(x,y,z) in enumerate(flecks[s]):
        profile(k,"leaf"+str(i),"crown","W" if i%2 else "K","y","box-leaf",f"{x-10},{y-6},{z},5,4 {x},{y+9},{z},16,7 {x+12},{y+25},{z-2},2,2",exp=1.5,role="texture")
def draw(a,s):
    figure(Kit("boxwood-ball",a,None),s)
def model(m,s):
    figure(Kit("boxwood-ball",None,m),s)
