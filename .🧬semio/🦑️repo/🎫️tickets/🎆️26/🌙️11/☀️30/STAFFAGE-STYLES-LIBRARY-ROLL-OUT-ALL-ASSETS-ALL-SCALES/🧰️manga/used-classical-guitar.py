"""🖋️ A slotted-head guitar rests above its folding stand beside a soft bag and low footstool."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['spruce-top', 'rosewood-laminate', 'cedar-neck', 'rosewood', 'bone', 'nylon-string', 'nickel-brass', 'tuner-plastic', 'nickel-silver', 'steel-powder', 'pe-foam', 'rubber', 'padded-nylon', 'webbing', 'steel-black']
NOTES=text(*["A slotted-head guitar rests above its folding stand beside a soft bag and low footstool.","Eine Gitarre mit Fensterkopf steht neben Tragetasche und Fußbank auf einem Klappständer."])
DECISIONS=bilingual_decisions([["Rosette, frets, bridge and six strings.","Rosette, Bünde, Steg und sechs Saiten."],["Fret groups and the open soundhole.","Bundgruppen und offenes Schallloch."],["Hourglass outline and slotted head.","Sanduhrform und Fensterkopf."],["Guitar, bag and stool remain separate.","Gitarre, Tasche und Fußbank bleiben getrennt."]],["A slotted-head guitar rests above its folding stand beside a soft bag and low footstool.","Eine Gitarre mit Fensterkopf steht neben Tragetasche und Fußbank auf einem Klappständer."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all bag-base bag W x/3 12 -1468,32.5,0,32.5,41 -1350,32.5,0,32.5,62 -1172,32.5,0,32.5,57 -1000,32.5,0,32.5,97 -900,32.5,0,32.5,164 -811,32.5,0,32.5,129 -698,32.5,0,32.5,153 -581,32.5,0,32.5,191 -420,32.5,0,32.5,115
all bag-lid bag-lid W x/3 12 -1468,107.5,0,40.5,41 -1350,107.5,0,40.5,62 -1172,107.5,0,40.5,57 -1000,107.5,0,40.5,97 -900,107.5,0,40.5,164 -811,107.5,0,40.5,129 -698,107.5,0,40.5,153 -581,107.5,0,40.5,191 -420,107.5,0,40.5,115
all strut-0 stand K y/2 9 22,0,-174,11,11 -177,496,-95.7,11,11
all rear-0 stand-rear K y/2 9 -365,0,-174,11,11 -177,496,-95.7,11,11
all fork-0 stand K x/2 10 -24,120,-174,13,13 72,127,-174,13,13
all strut-1 stand K y/2 9 22,0,174,11,11 -177,496,95.7,11,11
all rear-1 stand-rear K y/2 9 -365,0,174,11,11 -177,496,95.7,11,11
all fork-1 stand K x/2 10 -24,120,174,13,13 72,127,174,13,13
all body guitar W y/2.2 0 0,70,0,49,93 -14.234,123.124,0,49,161 -34.162,197.499,0,49,180 -57.971,286.362,0,49,153 -75.052,350.111,0,49,107 -89.027,402.27,0,49,114 -103.52,456.36,0,49,142 -118.53,512.382,0,49,125 -127.33,545.223,0,49,69
all neck guitar W y/5 2 -111.182,508.14,0,23,32 -212.909,903.262,0,17,26
all fretboard guitar K y/5 3 -51.306,423.764,0,6,34 -197.524,911.525,0,5,26
all head guitar W y/5 2 -215.668,894.241,0,18,27 -236.026,950.901,0,20,41 -258.782,1020.376,0,14,33
all hole guitar K x/2 3 -34.9,385.715,0,46,45 -30.07,387.009,0,46,45
all bridge guitar K z/5 3 2.487,253.904,-79,8,8 2.487,253.904,79,8,8
50/100 string-0 guitar W y/2 5 11.111,260.356,-18,1,1 -188.503,908.766,-18,1,1
50 string-1 guitar W y/2 5 11.111,260.356,-11,1,1 -188.503,908.766,-11,1,1
50/100 string-2 guitar W y/2 5 11.111,260.356,-4,1,1 -188.503,908.766,-4,1,1
50 string-3 guitar W y/2 5 11.111,260.356,4,1,1 -188.503,908.766,4,1,1
50/100 string-4 guitar W y/2 5 11.111,260.356,11,1,1 -188.503,908.766,11,1,1
50 string-5 guitar W y/2 5 11.111,260.356,18,1,1 -188.503,908.766,18,1,1
50/100/200 fret-0 guitar W z/2 8 -95.663,566.13,-26,1.6,1.6 -95.663,566.13,26,1.6,1.6
50 fret-1 guitar W z/2 8 -106.791,607.664,-26,1.6,1.6 -106.791,607.664,26,1.6,1.6
50 fret-2 guitar W z/2 8 -117.92,649.198,-26,1.6,1.6 -117.92,649.198,26,1.6,1.6
50/100/200 fret-3 guitar W z/2 8 -130.083,694.595,-26,1.6,1.6 -130.083,694.595,26,1.6,1.6
50 fret-4 guitar W z/2 8 -143.8,745.788,-26,1.6,1.6 -143.8,745.788,26,1.6,1.6
50 fret-5 guitar W z/2 8 -158.292,799.878,-26,1.6,1.6 -158.292,799.878,26,1.6,1.6
50/100/200 fret-6 guitar W z/2 8 -175.373,863.628,-26,1.6,1.6 -175.373,863.628,26,1.6,1.6
all footboard footstool W y/12 14 264.5,137,296,144.5,50 264.5,152,296,144.5,50
all stool-front-0 footstool-front-leg K x/2 14 184,0,255,7,7 370,139,255,7,7
all stool-back-0 footstool-rear-leg K x/2 14 160,139,255,7,7 348,0,255,7,7
all stool-front-1 footstool-front-leg K x/2 14 184,0,338,7,7 370,139,338,7,7
all stool-back-1 footstool-rear-leg K x/2 14 160,139,338,7,7 348,0,338,7,7
"""
def draw(a,s):
    plates(Kit("used-classical-guitar",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-classical-guitar",None,m),s,M,PLATES)
