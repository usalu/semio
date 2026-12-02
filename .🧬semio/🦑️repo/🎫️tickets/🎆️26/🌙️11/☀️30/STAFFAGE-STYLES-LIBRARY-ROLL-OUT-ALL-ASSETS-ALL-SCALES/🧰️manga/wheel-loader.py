"""🖋️ An articulated four-wheel loader carries a deep bucket on twin plate arms."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['paint-steel', 'wear-steel', 'glass', 'rubber', 'cast-iron', 'exhaust-steel', 'chrome']
NOTES=text(*["An articulated four-wheel loader carries a deep bucket on twin plate arms.","Ein knickgelenkter Radlader trägt eine tiefe Schaufel an zwei Blecharmen."])
DECISIONS=bilingual_decisions([["Bucket teeth, hub rings and polished rods","Schaufelzähne, Naben und Kolbenstangen"],["Glazed cab and Z-bar linkage","Glaskabine und Z-Kinematik"],["Four wheels and double lift arms","Vier Räder und Hubarmpaar"],["Bucket and articulated loader silhouette","Schaufel und Knickladerkontur"]],["An articulated four-wheel loader carries a deep bucket on twin plate arms.","Ein knickgelenkter Radlader trägt eine tiefe Schaufel an zwei Blecharmen."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all rear-body rear-frame W x/6 0 -3820,1400,0,410,1110 -3430,1470,0,575,1235 -1180,1470,0,580,1210 -320,1110,0,380,940
all hood rear-frame L y/5 0 -2590,1730,0,810,1100 -2590,2240,0,810,1100
all cab rear-frame W y/5 0 -1160,1740,0,751,843 -1130,2240,0,718,831 -1160,3398,0,578,717 -1160,3450,0,577,725
all front-window rear-frame L y/5 2 -385,2260,0,9,665 -539,3270,0,11,606
all cab-glass-0 rear-frame L y/4 2 -1130,2200,-837.67,600,11 -1160,3280,-765.93,486,12
all tire-r0 wheel-r K z/2 3 -1675,808,-932,807,808 -1675,808,-1388,808,808
all hub-r0 wheel-r W z/2 4 -1675,808,-1388,371,371 -1675,808,-1415,341,341
all tire-f0 wheel-f K z/2 3 1675,808,-932,807,808 1675,808,-1388,808,808
all hub-f0 wheel-f W z/2 4 1675,808,-1388,371,371 1675,808,-1415,341,341
all arm-0 lift-arm W x/6 0 1060,2300,-710,180,118 1640,2210,-710,215,120 2470,1470,-710,199,112 3263,670,-710,118,98
all steer-0 steer-cyl-r L x/2 0 -1050,1000,-560,66,66 -480,1000,-560,66,66
all cab-glass-2 rear-frame L y/4 2 -1130,2200,837.67,600,11 -1160,3280,765.93,486,12
all tire-r2 wheel-r K z/2 3 -1675,808,932,807,808 -1675,808,1388,808,808
all hub-r2 wheel-r W z/2 4 -1675,808,1388,371,371 -1675,808,1415,341,341
all tire-f2 wheel-f K z/2 3 1675,808,932,807,808 1675,808,1388,808,808
all hub-f2 wheel-f W z/2 4 1675,808,1388,371,371 1675,808,1415,341,341
all arm-2 lift-arm W x/6 0 1060,2300,710,180,118 1640,2210,710,215,120 2470,1470,710,199,112 3263,670,710,118,98
all steer-2 steer-cyl-l L x/2 0 -1050,1000,560,66,66 -480,1000,560,66,66
all front-frame front-frame D y/12 0 940,635,0,1020,1010 940,1190,0,1020,1010
all tower front-frame L y/6 0 880,980,0,480,733 1060,2240,0,201,723
all bucket bucket L x/8 1 3140,684,0,360,1220 3340,710,0,590,1475 3650,501,0,367,1455 4200,258,0,97,1455 4599,178,0,29,1430
all exhaust rear-frame D y/2 5 -2130,2230,650,60,60 -2130,2950,650,60,60
all lift-cyl lift-cyl D x/2 0 450,900,0,115,115 1574,1553,0,115,115
all lift-rod lift-rod W x/2 6 1574,1553,0,64,64 2380,2020,0,64,64
all tilt-cyl tilt-cyl D x/2 0 700,1950,0,97,97 2317,2044,0,97,97
all tilt-rod tilt-rod W x/2 6 2317,2044,0,52,52 2890,2077,0,52,52
all tilt-lever tilt-lever D x/2 0 2156,1241,0,102,102 2885,1572,0,102,102
all tilt-link tilt-link D x/2 0 2156,1241,0,75,75 3370,880,0,75,75
50 tooth-0 bucket W x/2 1 4330,190,-1200,40,40 4580,130,-1200,40,40
50 tooth-1 bucket W x/2 1 4330,190,-720,40,40 4580,130,-720,40,40
50 tooth-2 bucket W x/2 1 4330,190,-240,40,40 4580,130,-240,40,40
50 tooth-3 bucket W x/2 1 4330,190,240,40,40 4580,130,240,40,40
50 tooth-4 bucket W x/2 1 4330,190,720,40,40 4580,130,720,40,40
50 tooth-5 bucket W x/2 1 4330,190,1200,40,40 4580,130,1200,40,40
"""
def draw(a,s):
    plates(Kit("wheel-loader",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("wheel-loader",None,m),s,M,PLATES)
