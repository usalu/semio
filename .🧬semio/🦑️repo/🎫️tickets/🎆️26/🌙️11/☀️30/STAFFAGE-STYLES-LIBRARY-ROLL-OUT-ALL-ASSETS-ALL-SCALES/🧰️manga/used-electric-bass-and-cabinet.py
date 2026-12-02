"""🖋️ An inclined four-string bass rests beside a wheeled four-ten cabinet and separate amplifier head."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['plywood-tolex', 'grille-steel', 'chrome-steel', 'zinc-steel', 'pu-wheel', 'rubber', 'aluminium', 'chassis-steel', 'knob-abs', 'handle-vinyl', 'alder-finish', 'maple', 'rosewood', 'chrome-hardware', 'nickel-string', 'pickguard-pvc', 'pickup-abs', 'stand-steel', 'pe-foam']
NOTES=text(*["An inclined four-string bass rests beside a wheeled four-ten cabinet and separate amplifier head.","Ein geneigter Viersaiter ruht neben einer rollbaren Vier-Zehner-Box mit separatem Topteil."])
DECISIONS=bilingual_decisions([["Four cones, strings, frets and castors.","Vier Membranen, Saiten, Bünde und Rollen."],["Cabinet and amplifier head remain separate.","Box und Verstärkerkopf bleiben getrennt."],["Reduced strings and four grille circles.","Reduzierte Saiten und vier Lautsprecherkreise."],["Tall bass beside the stacked head and cabinet.","Hoher Bass neben Box und Topteil."]],["An inclined four-string bass rests beside a wheeled four-ten cabinet and separate amplifier head.","Ein geneigter Viersaiter ruht neben einer rollbaren Vier-Zehner-Box mit separatem Topteil."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all case cabinet W y/12 0 0,95,0,210,310 0,755,0,210,310
all grille cabinet D y/12 1 211.5,132,0,3.5,283 211.5,720,0,3.5,283
all driver281-7 cabinet K x/2 1 214,281,-143,116,116 216,281,-143,112,112
all driver565-7 cabinet K x/2 1 214,565,-143,116,116 216,565,-143,112,112
all driver281-293 cabinet K x/2 1 214,281,143,116,116 216,281,143,112,112
all driver565-293 cabinet K x/2 1 214,565,143,116,116 216,565,143,112,112
all amp head W y/12 7 -7.5,755,0,142.5,245 -7.5,850,0,142.5,245
all control head K y/12 7 136,772,0,3,231 136,834,0,3,231
50/100 pot27 head W x/2 8 139,802,-173,10,10 145,802,-173,10,10
50/100 pot75 head W x/2 8 139,802,-125,10,10 145,802,-125,10,10
50/100 pot123 head W x/2 8 139,802,-77,10,10 145,802,-77,10,10
50/100 pot171 head W x/2 8 139,802,-29,10,10 145,802,-29,10,10
50/100 pot219 head W x/2 8 139,802,19,10,10 145,802,19,10,10
50/100 pot267 head W x/2 8 139,802,67,10,10 145,802,67,10,10
50/100 pot315 head W x/2 8 139,802,115,10,10 145,802,115,10,10
50/100 pot363 head W x/2 8 139,802,163,10,10 145,802,163,10,10
all strap-frontl castor-front-l D y/12 3 115,38,255,16,15 115,100,255,16,15
all wheel-frontl wheel-front-l K z/2 4 115,38,236,38,38 115,38,274,38,38
all strap-frontr castor-front-r D y/12 3 115,38,-255,16,15 115,100,-255,16,15
all wheel-frontr wheel-front-r K z/2 4 115,38,-274,38,38 115,38,-236,38,38
all strap-rearl castor-rear-l D y/12 3 -165,38,255,16,15 -165,100,255,16,15
all wheel-rearl wheel-rear-l K z/2 4 -165,38,236,38,38 -165,38,274,38,38
all strap-rearr castor-rear-r D y/12 3 -165,38,-255,16,15 -165,100,-255,16,15
all wheel-rearr wheel-rear-r K z/2 4 -165,38,-274,38,38 -165,38,-236,38,38
all stand4 stand K y/2 17 584,4,-636,12,12 448,595,-520,12,12
all stand240 stand K y/2 17 584,4,-400,12,12 448,595,-520,12,12
all rear-leg stand-rear-leg K y/2 17 299,3,-520,10,10 446,600,-520,10,10
all body bass W y/2 10 580,175,-521,23,80 563,237,-521,28,149 542,323,-521,29,163 527,401,-518,26,103 516,457,-523,24,94 497,539,-518,22,121
all upperhorn bass W y/2 10 498,510,-613,18,31 483,594,-634,13,16
all neck bass W y/4 11 502,509,-521,19,30 374,1114,-521,13,20
all headstock bass W y/4 11 376,1101,-521,14,24 355,1230,-532,17,40 339,1320,-537,12,25
50/100/200 wire1 bass K y/2 14 591,258,-536,1.4,1.4 360,1226,-530,1.4,1.4
50/100 wire3 bass K y/2 14 591,258,-526,1.4,1.4 360,1226,-524,1.4,1.4
50/100 wire5 bass K y/2 14 591,258,-516,1.4,1.4 360,1226,-518,1.4,1.4
50/100/200 wire7 bass K y/2 14 591,258,-506,1.4,1.4 360,1226,-512,1.4,1.4
all pickup384 bass K y/12 16 552,384,-521,3,54 552,405,-521,3,54
all pickup433 bass K y/12 16 542.2,433,-521,3,54 542.2,454,-521,3,54
50/100 fret590 bass K z/2 13 496.1,590,-543,2,2 496.1,590,-499,2,2
50/100 fret640 bass K z/2 13 485.6,640,-543,2,2 485.6,640,-499,2,2
50/100 fret695 bass K z/2 13 474.05,695,-543,2,2 474.05,695,-499,2,2
50/100 fret757 bass K z/2 13 461.03,757,-543,2,2 461.03,757,-499,2,2
50/100 fret828 bass K z/2 13 446.12,828,-543,2,2 446.12,828,-499,2,2
50/100 fret903 bass K z/2 13 430.37,903,-543,2,2 430.37,903,-499,2,2
50/100 fret984 bass K z/2 13 413.36,984,-543,2,2 413.36,984,-499,2,2
50/100 fret1067 bass K z/2 13 395.93,1067,-543,2,2 395.93,1067,-499,2,2
50/100 corner cabinet K y/12 2 -209.5,100,302,8.5,16 -209.5,124,302,8.5,16
"""
def draw(a,s):
    plates(Kit("used-electric-bass-and-cabinet",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-electric-bass-and-cabinet",None,m),s,M,PLATES)
