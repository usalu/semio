"""🖋️ Eight driven wheels frame a cab-over mixer with a striped revolving drum."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['paint-steel', 'drum-paint', 'galvanised-steel', 'glass', 'rubber', 'cast-iron', 'exhaust-steel']
NOTES=text(*["Eight driven wheels frame a cab-over mixer with a striped revolving drum.","Acht Räder tragen den Frontlenker mit gestreifter Mischtrommel."])
DECISIONS=bilingual_decisions([["Drum flights, wheel hubs and chute ram","Trommelwendeln, Naben und Rinnenzylinder"],["Cab glazing, filled wheels and drum stripes","Kabinenfenster, Räder und Trommelstreifen"],["Drum silhouette and swivel chute","Trommelkontur und Schwenkrinne"],["Four-axle mixer outline","Vierachsige Mischerkontur"]],["Eight driven wheels frame a cab-over mixer with a striped revolving drum.","Acht Räder tragen den Frontlenker mit gestreifter Mischtrommel."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all frame chassis D y/12 0 -15,732,0,4485,972 -15,1120,0,4485,972
all cab chassis W y/7 0 3400,1040,0,1100,1190 3430,1840,0,1080,1255 3500,2910,0,918,1225 3410,3070,0,835,1185
all windscreen chassis L y/6 3 4496,1915,0,10,1060 4437,2640,0,12,1040 4398,2770,0,9,971
50/100 front-grille chassis D x/7 0 4491,1340,0,111,707 4502,1340,0,105,698
all cab-window-0 chassis L z/5 3 3490,2360,-1250,798,420 3490,2360,-1234,798,420
100 divider-0 chassis K y/2 0 3390,1944,-1242,20,20 3420,2770,-1242,20,20
all cab-window-2 chassis L z/5 3 3490,2360,1234,798,420 3490,2360,1250,798,420
100 divider-2 chassis K y/2 0 3390,1944,1242,20,20 3420,2770,1242,20,20
all bumper chassis L y/12 2 4430.5,643,0,80.5,1275 4430.5,940,0,80.5,1275
all stack chassis D y/2 6 2070,1230,-810,90,90 2070,3350,-810,90,90
all drum drum W x/2 1 -3700,3110,0,408,410 -3030,2910,0,710,719 -1650,2650,0,990,1020 -400,2468,0,1125,1215 570,2290,0,1050,1165 1420,2100,0,732,825 1790,2040,0,421,484
all band-0 drum-spiral D x/2 1 -1680,2654,0,985,1032 -1590,2638,0,993,1035
all band-1 drum-spiral D x/2 1 465,2305,0,1080,1127 555,2289,0,1088,1130
all hopper chassis W y/6 2 -3920,2120,0,182,214 -3930,3250,0,513,701 -3930,3410,0,551,739
all chute chute L x/6 2 -5109,1482,0,75,75 -3950,1950,0,75,75
all fold chute-ext W x/6 2 -5109,1482,0,64,64 -4320,1802,0,64,64
all tyre-1-r wheel-1-r K z/2 4 3025,520,-1165,514,520 3025,520,-875,514,520
all hub-1-r wheel-1-r W z/2 5 3025,520,-1165,245,245 3025,520,-1172,230,230
all tyre-1-l wheel-1-l K z/2 4 3025,520,875,514,520 3025,520,1165,514,520
all hub-1-l wheel-1-l W z/2 5 3025,520,1165,245,245 3025,520,1172,230,230
all tyre-2-r wheel-2-r K z/2 4 1230,520,-1165,514,520 1230,520,-875,514,520
all hub-2-r wheel-2-r W z/2 5 1230,520,-1165,245,245 1230,520,-1172,230,230
all tyre-2-l wheel-2-l K z/2 4 1230,520,875,514,520 1230,520,1165,514,520
all hub-2-l wheel-2-l W z/2 5 1230,520,1165,245,245 1230,520,1172,230,230
all tyre-3-r wheel-3-r K z/2 4 -1275,520,-1065,514,520 -1275,520,-775,514,520
all hub-3-r wheel-3-r W z/2 5 -1275,520,-1065,245,245 -1275,520,-1072,230,230
all tyre-3-l wheel-3-l K z/2 4 -1275,520,775,514,520 -1275,520,1065,514,520
all hub-3-l wheel-3-l W z/2 5 -1275,520,1065,245,245 -1275,520,1072,230,230
all tyre-4-r wheel-4-r K z/2 4 -2675,520,-1065,514,520 -2675,520,-775,514,520
all hub-4-r wheel-4-r W z/2 5 -2675,520,-1065,245,245 -2675,520,-1072,230,230
all tyre-4-l wheel-4-l K z/2 4 -2675,520,775,514,520 -2675,520,1065,514,520
all hub-4-l wheel-4-l W z/2 5 -2675,520,1065,245,245 -2675,520,1072,230,230
"""
def draw(a,s):
    plates(Kit("concrete-mixer-truck",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("concrete-mixer-truck",None,m),s,M,PLATES)
