"""🖋️ A waisted cello, bow and sliding endpin pack into a two-part wheeled hard case."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['abs-eps', 'webbing', 'rubber-grip', 'nickel-steel', 'pu-wheel', 'rubber-bumper', 'foam-lining', 'spruce-varnish', 'spruce-bare', 'maple-varnish', 'maple-bare', 'maple-bridge', 'ebony', 'steel-string', 'endpin-steel', 'rosewood', 'pernambuco', 'horsehair', 'leather-wrap', 'rosin']
NOTES=text(*["A waisted cello, bow and sliding endpin pack into a two-part wheeled hard case.","Cello, Bogen und Stachel liegen im zweiteiligen Rollenkoffer."])
DECISIONS=bilingual_decisions([["Bridge, four strings and peg heads.","Steg, vier Saiten und Wirbel."],["Bridge and bow hair remain distinct.","Steg und Bogenhaar bleiben getrennt."],["Waisted body beneath the pegbox.","Taillierter Korpus unter dem Wirbelkasten."],["Two case halves and a long instrument neck.","Zwei Kofferhälften und langer Hals."]],["A waisted cello, bow and sliding endpin pack into a two-part wheeled hard case.","Cello, Bogen und Stachel liegen im zweiteiligen Rollenkoffer."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all shell-0 case K y/3 0 -83,0,0,70,113 -83,61,0,70,183 -83,264,0,70,234 -83,453,0,70,212 -83,546,0,70,162 -83,684,0,70,192 -83,805,0,70,179 -83,905,0,70,96 -83,1140,0,70,58 -83,1270,0,70,77 -83,1361,0,70,42
all shell-1 case-lid W y/3 0 53,0,0,92,113 53,61,0,92,183 53,264,0,92,234 53,453,0,92,212 53,546,0,92,162 53,684,0,92,192 53,805,0,92,179 53,905,0,92,96 53,1140,0,92,58 53,1270,0,92,77 53,1361,0,92,42
all body cello W y/2.5 7 -47,60,0,49,99 -47,128,0,49,178 -47,259,0,49,219 -47,382,0,49,195 -47,473,0,49,126 -47,527,0,49,123 -47,635,0,49,169 -47,733,0,49,159 -47,815,0,49,75
all neck cello K y/3 12 -30,656,0,22,47 -35,1142,0,19,29
all scroll cello W y/2 9 -39,1130,0,20,28 -37,1244,0,28,44 -52,1300,0,24,32
all bridge cello W y/12 11 11.5,426,0,11.5,49 11.5,443,0,11.5,49
all tail cello K y/4 12 -1,95,0,8,18 15,312,0,8,43
all pin endpin K y/2 14 -48,35,0,8,8 -48,533,0,8,8
all stop stopper W y/5 15 -47.5,14,0,47.5,50 -47.5,31,0,47.5,50
all bow bow K y/2 16 80,240,88,5,5 80,948,88,5,5
50/100 hair bow W y/2 17 90,251,88,3,3 86,938,88,3,3
all wheel-0 case-wheels K z/2 4 -112,32,-109,32,32 -112,32,-87,32,32
all wheel-1 case-wheels K z/2 4 -112,32,87,32,32 -112,32,109,32,32
50/100/200 string-0 cello K y/2 13 14,286,-25,1.3,1.3 0,1138,-16,1.3,1.3
50 string-1 cello K y/2 13 14,286,-8,1.3,1.3 0,1138,-5.12,1.3,1.3
50/100/200 string-2 cello K y/2 13 14,286,8,1.3,1.3 0,1138,5.12,1.3,1.3
50 string-3 cello K y/2 13 14,286,25,1.3,1.3 0,1138,16,1.3,1.3
50 clasp case-lid K y/12 3 53.5,489,233.5,12.5,11.5 53.5,525,233.5,12.5,11.5
"""
def draw(a,s):
    plates(Kit("used-cello",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-cello",None,m),s,M,PLATES)
