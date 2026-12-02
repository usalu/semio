"""🖋️ A triangulated tower carries the long travelling jib and its suspended skip."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['steel-s355', 'concrete', 'glass', 'wire-rope', 'machinery', 'skip-steel']
NOTES=text(*["A triangulated tower carries the long travelling jib and its suspended skip.","Ein Fachwerkturm trägt den langen Laufkatzausleger und einen Betonkübel."])
DECISIONS=bilingual_decisions([["Tower and jib bays, trolley and skip","Turm- und Auslegerfelder, Katze und Kübel"],["Lattice chords and pendant stays","Fachwerkgurte und Abspannungen"],["Tower, chords and load line","Turm, Gurtzüge und Lastseil"],["Long jib balanced over lattice mast","Langer Ausleger über Gittermast"]],["A triangulated tower carries the long travelling jib and its suspended skip.","Ein Fachwerkturm trägt den langen Laufkatzausleger und einen Betonkübel."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foundation base L y/12 1 0,0,0,3500,3500 0,1000,0,3500,3500
all mast-leg-00 mast K y/6 0 -990,1000,-990,92,92 -990,40000,-990,92,92
all mast-leg-02 mast K y/6 0 -990,1000,990,92,92 -990,40000,990,92,92
all mast-leg-20 mast K y/6 0 990,1000,-990,92,92 990,40000,-990,92,92
all mast-leg-22 mast K y/6 0 990,1000,990,92,92 990,40000,990,92,92
all mast-web-00 mast K y/2 0 -990,1000,-990,66,66 990,4250,-990,66,66
all mast-web-02 mast K y/2 0 -990,1000,990,66,66 990,4250,990,66,66
all mast-web-10 mast K y/2 0 990,4250,-990,66,66 -990,7500,-990,66,66
all mast-web-12 mast K y/2 0 990,4250,990,66,66 -990,7500,990,66,66
all mast-web-20 mast K y/2 0 -990,7500,-990,66,66 990,10750,-990,66,66
all mast-web-22 mast K y/2 0 -990,7500,990,66,66 990,10750,990,66,66
all mast-web-30 mast K y/2 0 990,10750,-990,66,66 -990,14000,-990,66,66
all mast-web-32 mast K y/2 0 990,10750,990,66,66 -990,14000,990,66,66
all mast-web-40 mast K y/2 0 -990,14000,-990,66,66 990,17250,-990,66,66
all mast-web-42 mast K y/2 0 -990,14000,990,66,66 990,17250,990,66,66
all mast-web-50 mast K y/2 0 990,17250,-990,66,66 -990,20500,-990,66,66
all mast-web-52 mast K y/2 0 990,17250,990,66,66 -990,20500,990,66,66
all mast-web-60 mast K y/2 0 -990,20500,-990,66,66 990,23750,-990,66,66
all mast-web-62 mast K y/2 0 -990,20500,990,66,66 990,23750,990,66,66
all mast-web-70 mast K y/2 0 990,23750,-990,66,66 -990,27000,-990,66,66
all mast-web-72 mast K y/2 0 990,23750,990,66,66 -990,27000,990,66,66
all mast-web-80 mast K y/2 0 -990,27000,-990,66,66 990,30250,-990,66,66
all mast-web-82 mast K y/2 0 -990,27000,990,66,66 990,30250,990,66,66
all mast-web-90 mast K y/2 0 990,30250,-990,66,66 -990,33500,-990,66,66
all mast-web-92 mast K y/2 0 990,30250,990,66,66 -990,33500,990,66,66
all mast-web-100 mast K y/2 0 -990,33500,-990,66,66 990,36750,-990,66,66
all mast-web-102 mast K y/2 0 -990,33500,990,66,66 990,36750,990,66,66
all mast-web-110 mast K y/2 0 990,36750,-990,66,66 -990,40000,-990,66,66
all mast-web-112 mast K y/2 0 990,36750,990,66,66 -990,40000,990,66,66
all slew slewing D y/12 0 150,39700,0,1950,1690 150,41400,0,1950,1690
all cab slewing L y/12 2 1580,40800,1765,1080,635 1580,43800,1765,1080,635
all chord-fore0 jib K x/6 0 0,43900,-870,89,89 55300,43900,-870,89,89
all chord-fore2 jib K x/6 0 0,43900,870,89,89 55300,43900,870,89,89
all ridge-fore jib K x/2 0 0,45850,0,93,93 55300,44730,0,93,93
all web-fore0 jib K y/2 0 0,43900,870,58,58 1728.125,45850,0,58,58
all web-drop-fore0 jib K y/2 0 3456.25,43900,870,58,58 1728.125,45850,0,58,58
all web-fore1 jib K y/2 0 3456.25,43900,870,58,58 5184.375,45780,0,58,58
all web-drop-fore1 jib K y/2 0 6912.5,43900,870,58,58 5184.375,45780,0,58,58
all web-fore2 jib K y/2 0 6912.5,43900,870,58,58 8640.625,45710,0,58,58
all web-drop-fore2 jib K y/2 0 10368.75,43900,870,58,58 8640.625,45710,0,58,58
all web-fore3 jib K y/2 0 10368.75,43900,870,58,58 12096.88,45640,0,58,58
all web-drop-fore3 jib K y/2 0 13825,43900,870,58,58 12096.88,45640,0,58,58
all web-fore4 jib K x/2 0 13825,43900,870,58,58 15553.12,45570,0,58,58
all web-drop-fore4 jib K x/2 0 15553.12,45570,0,58,58 17281.25,43900,870,58,58
all web-fore5 jib K x/2 0 17281.25,43900,870,58,58 19009.38,45500,0,58,58
all web-drop-fore5 jib K x/2 0 19009.38,45500,0,58,58 20737.5,43900,870,58,58
all web-fore6 jib K x/2 0 20737.5,43900,870,58,58 22465.62,45430,0,58,58
all web-drop-fore6 jib K x/2 0 22465.62,45430,0,58,58 24193.75,43900,870,58,58
all web-fore7 jib K x/2 0 24193.75,43900,870,58,58 25921.88,45360,0,58,58
all web-drop-fore7 jib K x/2 0 25921.88,45360,0,58,58 27650,43900,870,58,58
all web-fore8 jib K x/2 0 27650,43900,870,58,58 29378.12,45290,0,58,58
all web-drop-fore8 jib K x/2 0 29378.12,45290,0,58,58 31106.25,43900,870,58,58
all web-fore9 jib K x/2 0 31106.25,43900,870,58,58 32834.38,45220,0,58,58
all web-drop-fore9 jib K x/2 0 32834.38,45220,0,58,58 34562.5,43900,870,58,58
all web-fore10 jib K x/2 0 34562.5,43900,870,58,58 36290.62,45150,0,58,58
all web-drop-fore10 jib K x/2 0 36290.62,45150,0,58,58 38018.75,43900,870,58,58
all web-fore11 jib K x/2 0 38018.75,43900,870,58,58 39746.88,45080,0,58,58
all web-drop-fore11 jib K x/2 0 39746.88,45080,0,58,58 41475,43900,870,58,58
all web-fore12 jib K x/2 0 41475,43900,870,58,58 43203.12,45010,0,58,58
all web-drop-fore12 jib K x/2 0 43203.12,45010,0,58,58 44931.25,43900,870,58,58
all web-fore13 jib K x/2 0 44931.25,43900,870,58,58 46659.38,44940,0,58,58
all web-drop-fore13 jib K x/2 0 46659.38,44940,0,58,58 48387.5,43900,870,58,58
all web-fore14 jib K x/2 0 48387.5,43900,870,58,58 50115.62,44870,0,58,58
all web-drop-fore14 jib K x/2 0 50115.62,44870,0,58,58 51843.75,43900,870,58,58
all web-fore15 jib K x/2 0 51843.75,43900,870,58,58 53571.88,44800,0,58,58
all web-drop-fore15 jib K x/2 0 53571.88,44800,0,58,58 55300,43900,870,58,58
all chord-aft0 counter-jib K x/6 0 -16520,43900,-870,89,89 0,43900,-870,89,89
all chord-aft2 counter-jib K x/6 0 -16520,43900,870,89,89 0,43900,870,89,89
all ridge-aft counter-jib K x/2 0 -16520,45700,0,93,93 0,45700,0,93,93
all web-aft0 counter-jib K y/2 0 0,43900,870,58,58 -1376.667,45700,0,58,58
all web-drop-aft0 counter-jib K y/2 0 -2753.333,43900,870,58,58 -1376.667,45700,0,58,58
all web-aft1 counter-jib K y/2 0 -2753.333,43900,870,58,58 -4130,45700,0,58,58
all web-drop-aft1 counter-jib K y/2 0 -5506.667,43900,870,58,58 -4130,45700,0,58,58
all web-aft2 counter-jib K y/2 0 -5506.667,43900,870,58,58 -6883.333,45700,0,58,58
all web-drop-aft2 counter-jib K y/2 0 -8260,43900,870,58,58 -6883.333,45700,0,58,58
all web-aft3 counter-jib K y/2 0 -8260,43900,870,58,58 -9636.667,45700,0,58,58
all web-drop-aft3 counter-jib K y/2 0 -11013.33,43900,870,58,58 -9636.667,45700,0,58,58
all web-aft4 counter-jib K y/2 0 -11013.33,43900,870,58,58 -12390,45700,0,58,58
all web-drop-aft4 counter-jib K y/2 0 -13766.67,43900,870,58,58 -12390,45700,0,58,58
all web-aft5 counter-jib K y/2 0 -13766.67,43900,870,58,58 -15143.33,45700,0,58,58
all web-drop-aft5 counter-jib K y/2 0 -16520,43900,870,58,58 -15143.33,45700,0,58,58
all apex-0 slewing K y/2 0 -1140,41200,-890,143,143 0,52250,0,143,143
all apex-2 slewing K y/2 0 1140,41200,890,143,143 0,52250,0,143,143
all stay-jib jib K x/2 3 0,52100,0,44,44 38000,45000,0,44,44
all stay-counter-jib counter-jib K x/2 3 -15400,45000,0,44,44 0,52100,0,44,44
all ballast counterweight L y/12 1 -14600,41500,0,1700,1640 -14600,45100,0,1700,1640
all trolley trolley D y/12 4 3010,43050,0,700,1010 3010,43900,0,700,1010
all line-0 rope-1 K y/2 3 3000,38050,0,25,25 3000,43050,0,25,25
all line-1 rope-2 K y/2 3 3000,33050,0,25,25 3000,38050,0,25,25
all line-2 rope-3 K y/2 3 3000,28050,0,25,25 3000,33050,0,25,25
all line-3 rope-4 K y/2 3 3000,23050,0,25,25 3000,28050,0,25,25
all line-4 rope-5 K y/2 3 3000,18050,0,25,25 3000,23050,0,25,25
all line-5 rope-6 K y/2 3 3000,13050,0,25,25 3000,18050,0,25,25
all line-6 rope-7 K y/2 3 3000,8050,0,25,25 3000,13050,0,25,25
all line-7 rope-8 K y/2 3 3000,3050,0,25,25 3000,8050,0,25,25
all block hoist-block D y/12 4 3000,36900,0,340,195 3000,37500,0,340,195
all skip skip L y/5 5 3000,33800,0,367,367 3000,35000,0,920,920 3000,35750,0,920,920
all bail skip D y/2 5 3000,35750,0,57,57 3000,36900,0,57,57
"""
def draw(a,s):
    plates(Kit("tower-crane",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("tower-crane",None,m),s,M,PLATES)
