"""🖋️ A court player wears a dark short-sleeved jersey, knee pads and light court shoes."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['skin', 'cotton-clothing', 'leather-shoe', 'hair', 'jersey', 'nylon-clothing', 'bone', 'still-air', 'pad-foam']
NOTES=text(*["A court player wears a dark short-sleeved jersey, knee pads and light court shoes.","Ein Hallenspieler trägt dunkles Kurzarmtrikot, Knieschoner und helle Hallenschuhe."])
DECISIONS=bilingual_decisions([["Swept fringe, jersey chevron, laces and fingers","Ponysträhnen, Trikotwinkel, Schnürung und Finger"],["Sleeve cuffs, knee pads and shoe collars","Ärmelbündchen, Knieschoner und Schuhkragen"],["Short sleeves, pad blocks and shoes","Kurzarmtrikot, Polster und Schuhe"],["Dark jersey over braced legs","Dunkles Trikot über geschützten Beinen"]],["A court player wears a dark short-sleeved jersey, knee pads and light court shoes.","Ein Hallenspieler trägt dunkles Kurzarmtrikot, Knieschoner und helle Hallenschuhe."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all short-yoke pelvis K y/3.5 5 -17,-99,0,91,136 -25,-4,0,112,150 -29,78,0,97,132
all jersey-waist torso L y/3.3 4 -31,50,0,112,137 -36,160,0,100,122 -34,290,0,109,143 -30,344,0,113,151
all jersey-chest chest L y/3 4 -34,278,0,107,142 -19,412,0,123,174 -13,515,0,123,173 -32,575,0,98,137 -39,603,0,65,84
all neck neck W y/2 0 -37,568,0,61,65 -33,650,0,52,54 -28,680,0,54,58
all jaw head W y/2.8 0 -3,651,0,29,39 -17,679,0,66,61 -42,747,0,90,75 -50,819,0,97,80 -58,873,0,71,65
all hair head K y/3 3 -78,789,0,60,78 -57,841,0,94,83 -53,882,0,88,78 -35,917,7,51,44
all fringe head K x/3 3 -54,863,0,39,73 14,859,0,30,71 50,836,9,24,61 60,812,19,9,26
all nose head W x/3 0 40,745,0,21,17 66,736,0,9,13
50/100 eye-r head K z/2 3 32,785,-59,4,4 48,780,-19,4,4
50 ear-r head W y/2 0 -47,734,-76,14,8 -47,773,-80,16,9 -48,787,-76,8,4
50/100 chevron-r chest W z/2 4 98,468,-122,11,11 105,409,-8,11,11
all sleeve-r upper-arm-r L y/3 4 0,415,-184,57,52 -3,489,-185,67,57 -7,548,-181,69,56 -21,588,-150,57,38
all cuff-r upper-arm-r K y/3 4 1,407,-184,54,52 0,430,-184,58,54
all bicep-r upper-arm-r W y/2.5 0 0,207,-185,36,38 5,275,-185,45,43 1,363,-185,54,48 1,418,-185,51,49
all forearm-r forearm-r W y/2.5 0 0,-78,-185,27,25 6,-13,-185,32,30 10,115,-186,46,42 1,211,-185,38,39
all hand-r hand-r W y/3 0 -3,-184,-179,30,15 0,-141,-182,36,24 0,-84,-185,29,22
all fingers-r fingers-r W y/2.8 0 -6,-227,-175,13,11 -4,-211,-178,23,15 -4,-179,-179,31,15
50 thumb-r hand-r W y/2 0 35,-160,-162,10,10 24,-108,-179,10,10
all short-r thigh-r K y/3.7 5 -4,-196,-93,80,68 -5,-153,-94,88,72 -20,-64,-88,98,73 -20,14,-84,94,72
all thigh-r thigh-r W y/2.5 0 1,-470,-95,48,48 0,-370,-95,59,52 -4,-260,-95,73,64 -10,-180,-95,77,65
all pad-r shank-r K y/2.7 8 0,-559,-95,54,48 9,-499,-95,66,55 7,-453,-95,63,56 -2,-420,-95,52,49
all shin-r shank-r W y/2.4 0 0,-927,-95,29,30 -5,-807,-95,36,36 -23,-671,-95,58,49 -10,-548,-95,52,45
all sock-r shank-r L y/2.5 1 0,-932,-95,34,34 -6,-805,-95,35,38 -12,-754,-95,44,42
all shoe-r foot-r W x/3.2 2 -63,-965,-95,43,37 -10,-962,-95,53,45 66,-971,-95,43,49 143,-979,-95,35,51
all toe-box-r toe-r W x/3 2 127,-977,-95,36,51 185,-984,-95,30,50 235,-994,-91,19,30
all outsole-r toe-r D x/4 2 130,-1005,-95,9,49 209,-1005,-92,9,41 236,-1000,-91,6,28
50 lace-r0 foot-r D z/2 2 44,-928,-111,3,3 39,-927,-76,3,3
50 lace-r1 foot-r D z/2 2 64,-934,-111,3,3 59,-933,-76,3,3
50 lace-r2 foot-r D z/2 2 84,-940,-111,3,3 79,-939,-76,3,3
50/100 eye-l head K z/2 3 48,780,19,4,4 32,785,59,4,4
50 ear-l head W y/2 0 -47,734,76,14,8 -47,773,80,16,9 -48,787,76,8,4
50/100 chevron-l chest W z/2 4 105,409,8,11,11 98,468,122,11,11
all sleeve-l upper-arm-l L y/3 4 0,415,184,57,52 -3,489,185,67,57 -7,548,181,69,56 -21,588,150,57,38
all cuff-l upper-arm-l K y/3 4 1,407,184,54,52 0,430,184,58,54
all bicep-l upper-arm-l W y/2.5 0 0,207,185,36,38 5,275,185,45,43 1,363,185,54,48 1,418,185,51,49
all forearm-l forearm-l W y/2.5 0 0,-78,185,27,25 6,-13,185,32,30 10,115,186,46,42 1,211,185,38,39
all hand-l hand-l W y/3 0 -3,-184,179,30,15 0,-141,182,36,24 0,-84,185,29,22
all fingers-l fingers-l W y/2.8 0 -6,-227,175,13,11 -4,-211,178,23,15 -4,-179,179,31,15
50 thumb-l hand-l W y/2 0 35,-160,162,10,10 24,-108,179,10,10
all short-l thigh-l K y/3.7 5 -4,-196,93,80,68 -5,-153,94,88,72 -20,-64,88,98,73 -20,14,84,94,72
all thigh-l thigh-l W y/2.5 0 1,-470,95,48,48 0,-370,95,59,52 -4,-260,95,73,64 -10,-180,95,77,65
all pad-l shank-l K y/2.7 8 0,-559,95,54,48 9,-499,95,66,55 7,-453,95,63,56 -2,-420,95,52,49
all shin-l shank-l W y/2.4 0 0,-927,95,29,30 -5,-807,95,36,36 -23,-671,95,58,49 -10,-548,95,52,45
all sock-l shank-l L y/2.5 1 0,-932,95,34,34 -6,-805,95,35,38 -12,-754,95,44,42
all shoe-l foot-l W x/3.2 2 -63,-965,95,43,37 -10,-962,95,53,45 66,-971,95,43,49 143,-979,95,35,51
all toe-box-l toe-l W x/3 2 127,-977,95,36,51 185,-984,95,30,50 235,-994,91,19,30
all outsole-l toe-l D x/4 2 130,-1005,95,9,49 209,-1005,92,9,41 236,-1000,91,6,28
50 lace-l0 foot-l D z/2 2 39,-927,76,3,3 44,-928,111,3,3
50 lace-l1 foot-l D z/2 2 59,-933,76,3,3 64,-934,111,3,3
50 lace-l2 foot-l D z/2 2 79,-939,76,3,3 84,-940,111,3,3
50 lower-lip head D z/2 0 45,701,-13,2,2 45,700,13,2,2
"""
def draw(a,s):
    plates(Kit("volleyball-player",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("volleyball-player",None,m),s,M,PLATES)
