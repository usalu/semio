"""🖋️ A barefoot sand player wears a dark visor, wrap glasses and loose board shorts."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['skin', 'hair', 'jersey', 'bone', 'still-air', 'shorts-fabric', 'visor-fabric', 'lens']
NOTES=text(*["A barefoot sand player wears a dark visor, wrap glasses and loose board shorts.","Ein barfüßiger Sandspieler trägt dunklen Schirm, Sportbrille und weite Boardshorts."])
DECISIONS=bilingual_decisions([["Faceted hair, glasses, fingers and bare toes","Haarsträhnen, Brille, Finger und nackte Zehen"],["Visor, tank binding and shorts side stripe","Schirm, Trägereinfassung und Seitenstreifen"],["Bare feet, tank and visor silhouette","Barfüße, Trägerhemd und Schirmkontur"],["Athletic figure with visor and block shorts","Athlet mit Schirm und Boardshorts"]],["A barefoot sand player wears a dark visor, wrap glasses and loose board shorts.","Ein barfüßiger Sandspieler trägt dunklen Schirm, Sportbrille und weite Boardshorts."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all hip pelvis L y/3 5 -15,-105,0,85,137 -27,12,0,115,157 -30,91,0,98,133
all tank-waist torso W y/3 2 -25,49,0,111,135 -34,144,0,105,126 -34,284,0,107,145 -31,344,0,119,164
all tank-chest chest W y/3 2 -32,282,0,109,145 -25,413,0,124,170 -17,500,0,123,164 -18,557,0,97,128 -31,583,0,75,92
all throat neck W y/2 0 -32,559,0,68,72 -36,645,0,55,54 -28,688,0,54,57
all face head W y/2.7 0 -7,646,0,32,44 -22,670,0,72,65 -41,735,0,93,78 -48,812,0,96,81 -55,860,0,78,67
all crop head K y/3 1 -61,801,0,85,81 -56,849,0,96,81 -53,894,0,78,67 -41,907,4,36,39
all visor head D x/5 6 -130,823,0,18,71 -47,832,0,19,90 36,829,0,15,91 115,814,0,7,70
all nose head W x/3 0 40,748,0,23,20 67,737,0,9,13
all lens-r head K z/4 7 49,784,-6,12,20 42,785,-48,16,21 14,784,-78,13,13
50/100 temple-r head K x/2 7 -59,789,-83,5,5 16,786,-76,5,5
50 brow-r head K z/2 1 32,807,-63,3,3 40,805,-14,3,3
50 ear-r head W y/2 0 -47,736,-77,14,9 -52,770,-80,17,10 -52,784,-78,6,4
50/100 strap-r chest D z/2 2 27,548,-119,8,8 -5,578,-85,8,8
all deltoid-r upper-arm-r W y/2.5 0 0,449,-185,56,51 0,526,-184,67,56 -12,564,-173,55,50 -17,583,-148,28,32
all upper-r upper-arm-r W y/2.4 0 0,204,-182,38,37 5,267,-185,47,43 0,373,-184,55,50 0,469,-183,51,49
all fore-r forearm-r W y/2.5 0 -1,-76,-183,27,28 7,-14,-185,31,33 8,111,-184,49,45 0,210,-182,40,39
all palm-r hand-r W y/3 0 -4,-184,-177,29,18 0,-148,-180,39,23 2,-93,-183,30,22
all digits-r fingers-r W y/3 0 -5,-225,-175,13,11 -4,-215,-177,25,13 -4,-178,-178,29,15
50/100 thumb-r hand-r W y/2 0 34,-165,-161,11,11 25,-111,-175,11,11
all quad-r thigh-r W y/2.7 0 -3,-467,-94,49,49 -4,-402,-95,59,56 -8,-249,-96,72,65 -13,-125,-95,83,70
all shorts-r thigh-r L y/4 5 0,-275,-97,76,68 -2,-233,-96,82,70 -17,-88,-90,100,78 -20,18,-83,98,75
50/100 piping-r thigh-r K y/2 5 1,-266,-162,5,5 0,-39,-167,5,5
all calf-r shank-r W y/2.5 0 0,-922,-94,28,31 -5,-834,-94,33,37 -20,-663,-94,61,52 -8,-542,-94,58,49 0,-462,-94,48,46
all bare-foot-r foot-r W x/3 0 -56,-960,-94,32,35 0,-957,-94,47,40 70,-976,-94,27,45 140,-982,-94,22,49
all toes-r toe-r W x/3 0 126,-981,-94,22,48 189,-989,-94,15,46 227,-993,-87,10,25
50 toe-line-r0 toe-r D x/2 0 181,-978,-78,2,2 210,-985,-78,2,2
50 toe-line-r1 toe-r D x/2 0 181,-978,-95,2,2 206,-985,-95,2,2
50 toe-line-r2 toe-r D x/2 0 181,-978,-112,2,2 202,-985,-112,2,2
all lens-l head K z/4 7 49,784,6,12,20 42,785,48,16,21 14,784,78,13,13
50/100 temple-l head K x/2 7 -59,789,83,5,5 16,786,76,5,5
50 brow-l head K z/2 1 40,805,14,3,3 32,807,63,3,3
50 ear-l head W y/2 0 -47,736,77,14,9 -52,770,80,17,10 -52,784,78,6,4
50/100 strap-l chest D z/2 2 -5,578,85,8,8 27,548,119,8,8
all deltoid-l upper-arm-l W y/2.5 0 0,449,185,56,51 0,526,184,67,56 -12,564,173,55,50 -17,583,148,28,32
all upper-l upper-arm-l W y/2.4 0 0,204,182,38,37 5,267,185,47,43 0,373,184,55,50 0,469,183,51,49
all fore-l forearm-l W y/2.5 0 -1,-76,183,27,28 7,-14,185,31,33 8,111,184,49,45 0,210,182,40,39
all palm-l hand-l W y/3 0 -4,-184,177,29,18 0,-148,180,39,23 2,-93,183,30,22
all digits-l fingers-l W y/3 0 -5,-225,175,13,11 -4,-215,177,25,13 -4,-178,178,29,15
50/100 thumb-l hand-l W y/2 0 34,-165,161,11,11 25,-111,175,11,11
all quad-l thigh-l W y/2.7 0 -3,-467,94,49,49 -4,-402,95,59,56 -8,-249,96,72,65 -13,-125,95,83,70
all shorts-l thigh-l L y/4 5 0,-275,97,76,68 -2,-233,96,82,70 -17,-88,90,100,78 -20,18,83,98,75
50/100 piping-l thigh-l K y/2 5 1,-266,162,5,5 0,-39,167,5,5
all calf-l shank-l W y/2.5 0 0,-922,94,28,31 -5,-834,94,33,37 -20,-663,94,61,52 -8,-542,94,58,49 0,-462,94,48,46
all bare-foot-l foot-l W x/3 0 -56,-960,94,32,35 0,-957,94,47,40 70,-976,94,27,45 140,-982,94,22,49
all toes-l toe-l W x/3 0 126,-981,94,22,48 189,-989,94,15,46 227,-993,87,10,25
50 toe-line-l0 toe-l D x/2 0 181,-978,78,2,2 210,-985,78,2,2
50 toe-line-l1 toe-l D x/2 0 181,-978,95,2,2 206,-985,95,2,2
50 toe-line-l2 toe-l D x/2 0 181,-978,112,2,2 202,-985,112,2,2
50 mouth head K z/2 0 49,701,-17,2.6,2.6 50,700,17,2.6,2.6
"""
def draw(a,s):
    plates(Kit("beach-volleyball-player",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("beach-volleyball-player",None,m),s,M,PLATES)
