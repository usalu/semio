"""🖋️ The viola rests in a tapered dart case with a clipped bow, ebony fittings and a maple bridge."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['case-fabric', 'case-shell', 'velour', 'leather', 'spruce', 'maple', 'ebony', 'string-steel', 'pernambuco', 'horsehair', 'rosin']
NOTES=text(*["The viola rests in a tapered dart case with a clipped bow, ebony fittings and a maple bridge.","Die Bratsche liegt mit eingeklemmtem Bogen, Ebenholzbeschlägen und Ahornsteg im keilförmigen Koffer."])
DECISIONS=bilingual_decisions([["Four strings, sound holes, bow hair and a repaired crack.","Vier Saiten, Schalllöcher, Bogenhaar und geleimter Riss."],["Paired strings, bridge and pointed case.","Saitenpaare, Steg und spitzer Koffer."],["Viola waist and a separate long bow.","Bratschentaille und eigener langer Bogen."],["Bouts, fingerboard and bow in dart case.","Korpus, Griffbrett und Bogen im Keilkoffer."]],["The viola rests in a tapered dart case with a clipped bow, ebony fittings and a maple bridge.","Die Bratsche liegt mit eingeklemmtem Bogen, Ebenholzbeschlägen und Ahornsteg im keilförmigen Koffer."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all case-bed case L x/8 2 0,12,0,12,45 28,12,0,12,105 121,12,0,12,135 219,12,0,12,132 400,12,0,12,110 644,12,0,12,81 772,12,0,12,63 800,12,0,12,32
all case-wall-1 case K x/6 0 0,52,-40,41,5 28,52,-100,41,5 121,52,-130,41,5 219,52,-127,41,5 400,52,-105,41,5 644,52,-76,41,5 772,52,-58,41,5 800,52,-27,41,5
all lid-wall-1 lid W x/6 1 0,115,-40,23,5 28,115,-100,23,5 121,115,-130,23,5 219,115,-127,23,5 400,115,-105,23,5 644,115,-76,23,5 772,115,-58,23,5 800,115,-27,23,5
all case-wall1 case K x/6 0 0,52,40,41,5 28,52,100,41,5 121,52,130,41,5 219,52,127,41,5 400,52,105,41,5 644,52,76,41,5 772,52,58,41,5 800,52,27,41,5
all lid-wall1 lid W x/6 1 0,115,40,23,5 28,115,100,23,5 121,115,130,23,5 219,115,127,23,5 400,115,105,23,5 644,115,76,23,5 772,115,58,23,5 800,115,27,23,5
all roof lid W x/8 0 0,143,0,9,45 28,143,0,9,105 121,143,0,9,135 219,143,0,9,132 400,143,0,9,110 644,143,0,9,81 772,143,0,9,63 800,143,0,9,32
all case-cap5 case K y/12 1 5,10,0,5,47 5,92,0,5,47
all case-cap795 case K y/12 1 795,10,0,5,35 795,92,0,5,35
all grip case K y/12 3 398.5,57,-126,62.5,9 398.5,79,-126,62.5,9
all ribs viola W x/3 5 40,55,0,24,44 70,55,0,26,93 119,55,0,27,118 164,55,0,26,111 218,55,0,25,76 243,55,0,25,64 270,55,0,26,68 298,55,0,25,94 345,55,0,25,97 397,55,0,24,83 446,55,0,22,44
all top viola W x/2 4 42,78,0,3,44 117,81,0,6,113 163,81,0,6,106 218,80,0,5,72 243,79,0,5,60 298,80,0,5,90 345,79,0,5,92 399,78,0,4,79 444,76,0,3,40
all neck viola W x/4 5 409,58,0,14,24 599,65,0,12,16 663,72,0,20,19
all scroll viola W x/2 5 639,74,0,18,18 664,79,0,23,26 687,77,0,13,16
all board viola K x/5 6 327,95,0,5,27 602,75,0,4,17
all tail viola K x/4 6 46,82,0,4,9 145,100,0,6,26 161,103,0,6,22
all bridge viola W y/6 5 238,85,0,5,32 238,108,0,4,24 238,129,0,4,27
50 string0 viola K x/2 7 154,108,-18.45,0.9,0.9 238,130,-20.5,0.9,0.9 602,80,-13.735,0.9,0.9
50 string1 viola K x/2 7 154,108,-6.15,0.9,0.9 238,130,-6.833,0.9,0.9 602,80,-4.578,0.9,0.9
50 string2 viola K x/2 7 154,108,6.15,0.9,0.9 238,130,6.833,0.9,0.9 602,80,4.578,0.9,0.9
50 string3 viola K x/2 7 154,108,18.45,0.9,0.9 238,130,20.5,0.9,0.9 602,80,13.735,0.9,0.9
100 string0 viola K x/2 7 154,108,-18.45,0.9,0.9 238,130,-20.5,0.9,0.9 602,80,-13.735,0.9,0.9
100 string1 viola K x/2 7 154,108,0,0.9,0.9 238,130,0,0.9,0.9 602,80,0,0.9,0.9
100 string2 viola K x/2 7 154,108,18.45,0.9,0.9 238,130,20.5,0.9,0.9 602,80,13.735,0.9,0.9
200 string0 viola K x/2 7 154,108,-18.45,0.9,0.9 238,130,-20.5,0.9,0.9 602,80,-13.735,0.9,0.9
200 string1 viola K x/2 7 154,108,18.45,0.9,0.9 238,130,20.5,0.9,0.9 602,80,13.735,0.9,0.9
500 string0 viola K x/2 7 154,108,0,0.9,0.9 238,130,0,0.9,0.9 602,80,0,0.9,0.9
50/100 sound-1 viola K x/2 6 187,84,-56,2,4 211,85,-68,2,5 241,85,-58,2,3 261,85,-51,2,5
50/100 sound1 viola K x/2 6 187,84,56,2,4 211,85,68,2,5 241,85,58,2,3 261,85,51,2,5
50 crack viola K x/2 4 85,83,56,1.2,1.2 139,86,71,1.2,1.2
all bow bow-stroke W x/2 8 50,128,-51,3,3 326,120,-32,4,4 629,116,-12,3,3 776,124,-4,4,4 785,113,-4,5,5
all hair bow-stroke L x/2 9 109,104,-46,2,2 781,109,-4,2,2
all frog bow-stroke K y/12 6 118.5,104,-47,30.5,7 118.5,126,-47,30.5,7
"""
def draw(a,s):
    plates(Kit("used-viola",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-viola",None,m),s,M,PLATES)
