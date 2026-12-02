"""🖋️ A dreadnought guitar and spring capo occupy a scuffed rectangular case with a hinged lid."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['tolex-ply', 'nickel-steel', 'handle-vinyl', 'plush', 'paper-label', 'spruce-lacquer', 'spruce-bare', 'mahogany', 'rosewood', 'celluloid', 'bone-white', 'string-metal', 'capo-brass', 'leather']
NOTES=text(*["A dreadnought guitar and spring capo occupy a scuffed rectangular case with a hinged lid.","Eine Westerngitarre und ein Federkapodaster liegen in einem abgeschürften Rechteckkoffer mit Klappdeckel."])
DECISIONS=bilingual_decisions([["Six steel strings, frets, pickguard and catches.","Sechs Stahlsaiten, Bünde, Schlagbrett und Verschlüsse."],["Paired strings and frets on a separate neck.","Saitenpaare und Bünde auf separatem Hals."],["Dreadnought waist, bridge and tuning head.","Dreadnought-Taille, Steg und Kopfplatte."],["Case, guitar and moving strap.","Koffer, Gitarre und beweglicher Gurt."]],["A dreadnought guitar and spring capo occupy a scuffed rectangular case with a hinged lid.","Eine Westerngitarre und ein Federkapodaster liegen in einem abgeschürften Rechteckkoffer mit Klappdeckel."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all floor case L y/12 3 0,2,0,222,549 0,12,0,222,549
all wall-221 case K y/12 0 -221,10,0,6,553 -221,122,0,6,553
all wall221 case K y/12 0 221,10,0,6,553 221,122,0,6,553
all end-548 case K y/12 0 0,10,-548,226,6 0,122,-548,226,6
all end548 case K y/12 0 0,10,548,226,6 0,122,548,226,6
all lid lid W y/12 0 0,170,0,227,553 0,183,0,227,553
all lid-rim-222 lid W y/12 0 -222,119,0,6,554 -222,178,0,6,554
all lid-rim222 lid W y/12 0 222,119,0,6,554 222,178,0,6,554
all lid-end-548 lid W y/12 0 0,119,-548,228,6 0,178,-548,228,6
all lid-end548 lid W y/12 0 0,119,548,228,6 0,178,548,228,6
all grip handle K y/12 2 251,98,-19,5,88 251,115,-19,5,88
all grip-arm-99 handle K y/12 2 236,98,-99,15,6 236,114,-99,15,6
all grip-arm61 handle K y/12 2 236,98,61,15,6 236,114,61,15,6
all latch1 latch-1 W y/12 1 229,86,-420,5,11 229,138,-420,5,11
all latch2 latch-2 W y/12 1 229,86,-180,5,11 229,138,-180,5,11
all latch3 latch-3 W y/12 1 229,86,180,5,11 229,138,180,5,11
all latch4 latch-4 W y/12 1 229,86,420,5,11 229,138,420,5,11
all bout guitar W z/2 5 0,88,-523,61,51 0,88,-488,149,56 0,88,-411,194,57 0,88,-339,199,57 0,88,-250,161,57 0,88,-208,127,56 0,88,-143,135,56 0,88,-97,151,55 0,89,-45,142,54 0,90,-15,64,53
all rosette guitar K y/2 8 0,143,-155,53,53 0,147,-155,52,52
all bridge guitar K y/12 8 0,143,-306,78,12 0,153,-306,78,12
50/100/200 guard guitar K y/2 9 75,143,-196,36,64 75,146,-196,36,64
all neck neck W z/4 7 0,125,-85,36,20 0,127,-15,31,20 0,132,343,23,14
all fingerboard neck K z/6 8 0,148,-91,34,4 0,148,344,23,4
all peghead head W z/5 7 0,135,342,25,11 0,122,389,39,12 0,101,492,41,12 0,97,512,29,11
50 string0 guitar K z/2 11 -21.5,155,-306,1,1 -16.125,155,344,1,1
50 string1 guitar K z/2 11 -12.9,155,-306,1,1 -9.675,155,344,1,1
50 string2 guitar K z/2 11 -4.3,155,-306,1,1 -3.225,155,344,1,1
50 string3 guitar K z/2 11 4.3,155,-306,1,1 3.225,155,344,1,1
50 string4 guitar K z/2 11 12.9,155,-306,1,1 9.675,155,344,1,1
50 string5 guitar K z/2 11 21.5,155,-306,1,1 16.125,155,344,1,1
50 fret0 neck W x/2 1 -24,152,329,1.2,1.2 24,152,329,1.2,1.2
50 fret1 neck W x/2 1 -24,152,306.667,1.2,1.2 24,152,306.667,1.2,1.2
50 fret2 neck W x/2 1 -24,152,284.333,1.2,1.2 24,152,284.333,1.2,1.2
50 fret3 neck W x/2 1 -24,152,262,1.2,1.2 24,152,262,1.2,1.2
50 fret4 neck W x/2 1 -24,152,239.667,1.2,1.2 24,152,239.667,1.2,1.2
50 fret5 neck W x/2 1 -24,152,217.333,1.2,1.2 24,152,217.333,1.2,1.2
50 fret6 neck W x/2 1 -24,152,195,1.2,1.2 24,152,195,1.2,1.2
50 fret7 neck W x/2 1 -24,152,172.667,1.2,1.2 24,152,172.667,1.2,1.2
50 fret8 neck W x/2 1 -24,152,150.333,1.2,1.2 24,152,150.333,1.2,1.2
50 fret9 neck W x/2 1 -24,152,128,1.2,1.2 24,152,128,1.2,1.2
50 fret10 neck W x/2 1 -24,152,105.667,1.2,1.2 24,152,105.667,1.2,1.2
50 fret11 neck W x/2 1 -24,152,83.333,1.2,1.2 24,152,83.333,1.2,1.2
50 fret12 neck W x/2 1 -24,152,61,1.2,1.2 24,152,61,1.2,1.2
50 fret13 neck W x/2 1 -24,152,38.667,1.2,1.2 24,152,38.667,1.2,1.2
50 fret14 neck W x/2 1 -24,152,16.333,1.2,1.2 24,152,16.333,1.2,1.2
50 fret15 neck W x/2 1 -24,152,-6,1.2,1.2 24,152,-6,1.2,1.2
50 fret16 neck W x/2 1 -24,152,-28.333,1.2,1.2 24,152,-28.333,1.2,1.2
50 fret17 neck W x/2 1 -24,152,-50.667,1.2,1.2 24,152,-50.667,1.2,1.2
100 string0 guitar K z/2 11 -21.5,155,-306,1,1 -16.125,155,344,1,1
100 string1 guitar K z/2 11 -7.167,155,-306,1,1 -5.375,155,344,1,1
100 string2 guitar K z/2 11 7.167,155,-306,1,1 5.375,155,344,1,1
100 string3 guitar K z/2 11 21.5,155,-306,1,1 16.125,155,344,1,1
100 fret0 neck W x/2 1 -24,152,329,1.2,1.2 24,152,329,1.2,1.2
100 fret1 neck W x/2 1 -24,152,288.8,1.2,1.2 24,152,288.8,1.2,1.2
100 fret2 neck W x/2 1 -24,152,248.6,1.2,1.2 24,152,248.6,1.2,1.2
100 fret3 neck W x/2 1 -24,152,208.4,1.2,1.2 24,152,208.4,1.2,1.2
100 fret4 neck W x/2 1 -24,152,168.2,1.2,1.2 24,152,168.2,1.2,1.2
100 fret5 neck W x/2 1 -24,152,128,1.2,1.2 24,152,128,1.2,1.2
100 fret6 neck W x/2 1 -24,152,87.8,1.2,1.2 24,152,87.8,1.2,1.2
100 fret7 neck W x/2 1 -24,152,47.6,1.2,1.2 24,152,47.6,1.2,1.2
100 fret8 neck W x/2 1 -24,152,7.4,1.2,1.2 24,152,7.4,1.2,1.2
100 fret9 neck W x/2 1 -24,152,-32.8,1.2,1.2 24,152,-32.8,1.2,1.2
200 string0 guitar K z/2 11 -21.5,155,-306,1,1 -16.125,155,344,1,1
200 string1 guitar K z/2 11 21.5,155,-306,1,1 16.125,155,344,1,1
200 fret0 neck W x/2 1 -24,152,329,1.2,1.2 24,152,329,1.2,1.2
200 fret1 neck W x/2 1 -24,152,248.6,1.2,1.2 24,152,248.6,1.2,1.2
200 fret2 neck W x/2 1 -24,152,168.2,1.2,1.2 24,152,168.2,1.2,1.2
200 fret3 neck W x/2 1 -24,152,87.8,1.2,1.2 24,152,87.8,1.2,1.2
200 fret4 neck W x/2 1 -24,152,7.4,1.2,1.2 24,152,7.4,1.2,1.2
500 string0 guitar K z/2 11 0,155,-306,1,1 0,155,344,1,1
500 fret0 neck W x/2 1 -24,152,329,1.2,1.2 24,152,329,1.2,1.2
500 fret1 neck W x/2 1 -24,152,128,1.2,1.2 24,152,128,1.2,1.2
all pin398 head K x/2 1 -52,119,398,5,5 52,119,398,5,5
all pin439 head K x/2 1 -52,113.26,439,5,5 52,113.26,439,5,5
all pin481 head K x/2 1 -52,107.38,481,5,5 52,107.38,481,5,5
all capo capo K z/2 12 71,84,86,6,6 113,94,152,6,6
all strap-rear strap-rear L z/2 13 -21,149,-520,8,8 -119,161,-206,8,8
all strap-cross strap-cross L z/2 13 -119,161,-206,8,8 -73,159,112,8,8
all strap-front strap-front L z/2 13 -73,159,112,8,8 0,155,300,8,8
"""
def draw(a,s):
    plates(Kit("used-steel-string-acoustic-guitar",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-steel-string-acoustic-guitar",None,m),s,M,PLATES)
