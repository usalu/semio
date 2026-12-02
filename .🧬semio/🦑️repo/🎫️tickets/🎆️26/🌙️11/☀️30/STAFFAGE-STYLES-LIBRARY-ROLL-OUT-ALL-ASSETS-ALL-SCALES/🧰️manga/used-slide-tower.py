"""🖋️ A boarded timber tower joins a rung ladder to a polished slide with a level run-out."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['larch-weathered', 'larch-fresh', 'robinia', 'stainless-scratched', 'steel-galvanised-weathered', 'concrete', 'rubber-granulate']
NOTES=text(*["A boarded timber tower joins a rung ladder to a polished slide with a level run-out.","Ein verschalter Spielturm verbindet eine Sprossenleiter mit einer blanken Rutsche samt flachem Auslauf."])
DECISIONS=bilingual_decisions([["Plank gaps, roof boards, stringers and slide lips.","Brettfugen, Dachbretter, Holme und Rutschenränder."],["Separated barrier boards, ladder and chute.","Einzelne Brüstungsbretter, Leiter und Rutschbahn."],["Boarded sides and the run-out profile.","Brettwände und Auslaufprofil."],["Tower, steep ladder and long slide.","Turm, steile Leiter und lange Rutschbahn."]],["A boarded timber tower joins a rung ladder to a polished slide with a level run-out.","Ein verschalter Spielturm verbindet eine Sprossenleiter mit einer blanken Rutsche samt flachem Auslauf."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all basefl post-fl W y/12 5 600,-800,600,162,162 600,-60,600,162,162
all shoefl post-fl K y/12 4 600,-81,600,64,65 600,184,600,64,65
all uprightfl post-fl W y/12 0 600,72,600,60,60 600,2750,600,60,60
all basefr post-fr W y/12 5 600,-800,-600,162,162 600,-60,-600,162,162
all shoefr post-fr K y/12 4 600,-81,-600,64,65 600,184,-600,64,65
all uprightfr post-fr W y/12 0 600,72,-600,60,60 600,2750,-600,60,60
all basebl post-bl W y/12 5 -600,-800,600,162,162 -600,-60,600,162,162
all shoebl post-bl K y/12 4 -600,-81,600,64,65 -600,184,600,64,65
all uprightbl post-bl W y/12 0 -600,72,600,60,60 -600,2750,600,60,60
all basebr post-br W y/12 5 -600,-800,-600,162,162 -600,-60,-600,162,162
all shoebr post-br K y/12 4 -600,-81,-600,64,65 -600,184,-600,64,65
all uprightbr post-br W y/12 0 -600,72,-600,60,60 -600,2750,-600,60,60
all deck platform W y/12 0 0,1348,0,626,627 0,1500,0,626,627
50 picketleft0 barrier-left W y/12 0 -486,1480,633,51,16 -486,2248,633,51,16
50 picketleft1 barrier-left W y/12 0 -378,1480,633,51,16 -378,2248,633,51,16
50 picketleft2 barrier-left W y/12 0 -270,1480,633,51,16 -270,2248,633,51,16
50 picketleft3 barrier-left W y/12 0 -162,1480,633,51,16 -162,2248,633,51,16
50 picketleft4 barrier-left W y/12 0 -54,1480,633,51,16 -54,2248,633,51,16
50 picketleft5 barrier-left W y/12 0 54,1480,633,51,16 54,2248,633,51,16
50 picketleft6 barrier-left W y/12 0 162,1480,633,51,16 162,2248,633,51,16
50 picketleft7 barrier-left W y/12 0 270,1480,633,51,16 270,2248,633,51,16
50 picketleft8 barrier-left W y/12 0 378,1480,633,51,16 378,2248,633,51,16
50 picketleft9 barrier-left W y/12 0 486,1480,633,51,16 486,2248,633,51,16
100 picketleft0 barrier-left W y/12 0 -472.5,1480,633,64.5,16 -472.5,2248,633,64.5,16
100 picketleft1 barrier-left W y/12 0 -337.5,1480,633,64.5,16 -337.5,2248,633,64.5,16
100 picketleft2 barrier-left W y/12 0 -202.5,1480,633,64.5,16 -202.5,2248,633,64.5,16
100 picketleft3 barrier-left W y/12 0 -67.5,1480,633,64.5,16 -67.5,2248,633,64.5,16
100 picketleft4 barrier-left W y/12 0 67.5,1480,633,64.5,16 67.5,2248,633,64.5,16
100 picketleft5 barrier-left W y/12 0 202.5,1480,633,64.5,16 202.5,2248,633,64.5,16
100 picketleft6 barrier-left W y/12 0 337.5,1480,633,64.5,16 337.5,2248,633,64.5,16
100 picketleft7 barrier-left W y/12 0 472.5,1480,633,64.5,16 472.5,2248,633,64.5,16
200 picketleft0 barrier-left W y/12 0 -450,1480,633,87,16 -450,2248,633,87,16
200 picketleft1 barrier-left W y/12 0 -270,1480,633,87,16 -270,2248,633,87,16
200 picketleft2 barrier-left W y/12 0 -90,1480,633,87,16 -90,2248,633,87,16
200 picketleft3 barrier-left W y/12 0 90,1480,633,87,16 90,2248,633,87,16
200 picketleft4 barrier-left W y/12 0 270,1480,633,87,16 270,2248,633,87,16
200 picketleft5 barrier-left W y/12 0 450,1480,633,87,16 450,2248,633,87,16
500 picketleft0 barrier-left W y/12 0 -405,1480,633,132,16 -405,2248,633,132,16
500 picketleft1 barrier-left W y/12 0 -135,1480,633,132,16 -135,2248,633,132,16
500 picketleft2 barrier-left W y/12 0 135,1480,633,132,16 135,2248,633,132,16
500 picketleft3 barrier-left W y/12 0 405,1480,633,132,16 405,2248,633,132,16
all railleft1590 barrier-left L y/12 0 0,1559,633,565,25 0,1621,633,565,25
all railleft2120 barrier-left L y/12 0 0,2089,633,565,25 0,2151,633,565,25
50 picketright0 barrier-right W y/12 0 -486,1480,-633,51,16 -486,2248,-633,51,16
50 picketright1 barrier-right W y/12 0 -378,1480,-633,51,16 -378,2248,-633,51,16
50 picketright2 barrier-right W y/12 0 -270,1480,-633,51,16 -270,2248,-633,51,16
50 picketright3 barrier-right W y/12 0 -162,1480,-633,51,16 -162,2248,-633,51,16
50 picketright4 barrier-right W y/12 0 -54,1480,-633,51,16 -54,2248,-633,51,16
50 picketright5 barrier-right W y/12 0 54,1480,-633,51,16 54,2248,-633,51,16
50 picketright6 barrier-right W y/12 0 162,1480,-633,51,16 162,2248,-633,51,16
50 picketright7 barrier-right W y/12 0 270,1480,-633,51,16 270,2248,-633,51,16
50 picketright8 barrier-right W y/12 0 378,1480,-633,51,16 378,2248,-633,51,16
50 picketright9 barrier-right W y/12 0 486,1480,-633,51,16 486,2248,-633,51,16
100 picketright0 barrier-right W y/12 0 -472.5,1480,-633,64.5,16 -472.5,2248,-633,64.5,16
100 picketright1 barrier-right W y/12 0 -337.5,1480,-633,64.5,16 -337.5,2248,-633,64.5,16
100 picketright2 barrier-right W y/12 0 -202.5,1480,-633,64.5,16 -202.5,2248,-633,64.5,16
100 picketright3 barrier-right W y/12 0 -67.5,1480,-633,64.5,16 -67.5,2248,-633,64.5,16
100 picketright4 barrier-right W y/12 0 67.5,1480,-633,64.5,16 67.5,2248,-633,64.5,16
100 picketright5 barrier-right W y/12 0 202.5,1480,-633,64.5,16 202.5,2248,-633,64.5,16
100 picketright6 barrier-right W y/12 0 337.5,1480,-633,64.5,16 337.5,2248,-633,64.5,16
100 picketright7 barrier-right W y/12 0 472.5,1480,-633,64.5,16 472.5,2248,-633,64.5,16
200 picketright0 barrier-right W y/12 0 -450,1480,-633,87,16 -450,2248,-633,87,16
200 picketright1 barrier-right W y/12 0 -270,1480,-633,87,16 -270,2248,-633,87,16
200 picketright2 barrier-right W y/12 0 -90,1480,-633,87,16 -90,2248,-633,87,16
200 picketright3 barrier-right W y/12 0 90,1480,-633,87,16 90,2248,-633,87,16
200 picketright4 barrier-right W y/12 0 270,1480,-633,87,16 270,2248,-633,87,16
200 picketright5 barrier-right W y/12 0 450,1480,-633,87,16 450,2248,-633,87,16
500 picketright0 barrier-right W y/12 0 -405,1480,-633,132,16 -405,2248,-633,132,16
500 picketright1 barrier-right W y/12 0 -135,1480,-633,132,16 -135,2248,-633,132,16
500 picketright2 barrier-right W y/12 0 135,1480,-633,132,16 135,2248,-633,132,16
500 picketright3 barrier-right W y/12 0 405,1480,-633,132,16 405,2248,-633,132,16
all railright1590 barrier-right L y/12 0 0,1559,-633,565,25 0,1621,-633,565,25
all railright2120 barrier-right L y/12 0 0,2089,-633,565,25 0,2151,-633,565,25
all stile-302 ladder W y/2 0 -1335,0,-302,26,26 -675,1591,-302,26,26
all stile302 ladder W y/2 0 -1335,0,302,26,26 -675,1591,302,26,26
all rung0 ladder W z/2 2 -1257.81,186,-304,19,19 -1257.81,186,304,19,19
all rung1 ladder W z/2 2 -1176.47,382,-304,19,19 -1176.47,382,304,19,19
all rung2 ladder W z/2 2 -1095.13,578,-304,19,19 -1095.13,578,304,19,19
all rung3 ladder W z/2 2 -1013.79,774,-304,19,19 -1013.79,774,304,19,19
all rung4 ladder W z/2 2 -932.45,970,-304,19,19 -932.45,970,304,19,19
all rung5 ladder W z/2 2 -851.11,1166,-304,19,19 -851.11,1166,304,19,19
all rung6 ladder W z/2 2 -769.77,1362,-304,19,19 -769.77,1362,304,19,19
all chute1 slide W x/12 3 623,1500,0,7,251 950,1494,0,7,251
all lip1-minus-256 slide K x/6 3 623,1550,-256,52,9 950,1544,-256,52,9
all lip1-plus-256 slide K x/6 3 623,1550,256,52,9 950,1544,256,52,9
all chute2 slide W x/12 3 950,1494,0,7,251 1180,1452,0,7,251
all lip2-minus-256 slide K x/6 3 950,1544,-256,52,9 1180,1502,-256,52,9
all lip2-plus-256 slide K x/6 3 950,1544,256,52,9 1180,1502,256,52,9
all chute3 slide W x/12 3 1180,1452,0,7,251 2540,611,0,7,251
all lip3-minus-256 slide K x/6 3 1180,1502,-256,52,9 2540,661,-256,52,9
all lip3-plus-256 slide K x/6 3 1180,1502,256,52,9 2540,661,256,52,9
all chute4 slide W x/12 3 2540,611,0,7,251 3100,346,0,7,251
all lip4-minus-256 slide K x/6 3 2540,661,-256,52,9 3100,396,-256,52,9
all lip4-plus-256 slide K x/6 3 2540,661,256,52,9 3100,396,256,52,9
all chute5 slide W x/12 3 3100,346,0,7,251 3420,302,0,7,251
all lip5-minus-256 slide K x/6 3 3100,396,-256,52,9 3420,352,-256,52,9
all lip5-plus-256 slide K x/6 3 3100,396,256,52,9 3420,352,256,52,9
all chute6 slide W x/12 3 3420,302,0,7,251 4015,300,0,7,251
all lip6-minus-256 slide K x/6 3 3420,352,-256,52,9 4015,350,-256,52,9
all lip6-plus-256 slide K x/6 3 3420,352,256,52,9 4015,350,256,52,9
all chute7 slide W x/12 3 4015,300,0,7,251 4540,318,0,7,251
all lip7-minus-256 slide K x/6 3 4015,350,-256,52,9 4540,368,-256,52,9
all lip7-plus-256 slide K x/6 3 4015,350,256,52,9 4540,368,256,52,9
all slide-leg slide-leg W y/2 4 3430,-700,0,39,39 3430,300,0,39,39
all slope-1 roof W z/12 0 0,2745,-799,800,22 0,3604,0,800,23
all slope1 roof W z/12 0 0,3604,0,800,23 0,2745,799,800,22
all gable-front-600 roof K y/2 0 -600,2724,-776,22,22 -600,3586,0,22,22
all gable-back-600 roof K y/2 0 -600,2724,776,22,22 -600,3586,0,22,22
all gable-tie-600 roof W z/2 0 -600,2724,-777,26,26 -600,2724,777,26,26
all gable-front600 roof K y/2 0 600,2724,-776,22,22 600,3586,0,22,22
all gable-back600 roof K y/2 0 600,2724,776,22,22 600,3586,0,22,22
all gable-tie600 roof W z/2 0 600,2724,-777,26,26 600,2724,777,26,26
"""
def draw(a,s):
    plates(Kit("used-slide-tower",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-slide-tower",None,m),s,M,PLATES)
