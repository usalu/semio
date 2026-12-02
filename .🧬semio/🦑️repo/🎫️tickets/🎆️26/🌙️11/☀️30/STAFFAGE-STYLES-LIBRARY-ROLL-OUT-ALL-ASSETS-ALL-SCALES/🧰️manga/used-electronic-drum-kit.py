"""🖋️ Two rack posts carry mesh drums and folding cymbal pads opposite a detached throne and pedals."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['alu-anodised', 'zinc-die-cast', 'steel-chrome', 'steel-black', 'alu-cast', 'abs-shell', 'abs-module', 'rubber-epdm', 'mesh-polyester', 'display-glass', 'felt', 'pvc-vinyl', 'paper-card']
NOTES=text(*["Two rack posts carry mesh drums and folding cymbal pads opposite a detached throne and pedals.","Zwei Rackständer tragen Mesh-Trommeln und klappbare Becken gegenüber Hocker und Pedalen."])
DECISIONS=bilingual_decisions([["Head rims, pedal hinges, module and clamps.","Spannreifen, Pedalgelenke, Modul und Klemmen."],["Separate snare, toms and cymbal booms.","Getrennte Snare, Toms und Beckenarme."],["Stool and kick pedal establish the playing position.","Hocker und Fußmaschine zeigen die Spielseite."],["Rack, cymbals and separate throne.","Rack, Becken und freier Hocker."]],["Two rack posts carry mesh drums and folding cymbal pads opposite a detached throne and pedals.","Zwei Rackständer tragen Mesh-Trommeln und klappbare Becken gegenüber Hocker und Pedalen."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all post5 rack W y/2 0 30,19,-520,21,21 30,1000,-520,21,21
all shoe5 rack K x/2 3 -195,18,-520,17,17 292,18,-520,17,17
all post1045 rack W y/2 0 30,19,520,21,21 30,1000,520,21,21
all shoe1045 rack K x/2 3 -195,18,520,17,17 292,18,520,17,17
all rail rack L z/2 0 23,735,-533,24,24 23,735,534,24,24
all arm-snare rack K x/2 2 -294,594,291,12,12 18,728,291,12,12
all shell-snare rack K y/2 5 -294,569,291,142,142 -294,620,291,151,151
all mesh-snare rack W y/2 8 -294,620,291,147,147 -294,624,291,147,147
50/100 wear-snare rack L y/2 8 -294,624.1,291,34.73,43.79 -294,625,291,34.73,43.79
all arm-tom-a rack K x/2 2 -104,770,253,12,12 18,728,253,12,12
all shell-tom-a rack K y/2 5 -104,745,253,94,94 -104,796,253,103,103
all mesh-tom-a rack W y/2 8 -104,796,253,99,99 -104,800,253,99,99
50/100 wear-tom-a rack L y/2 8 -104,800.1,253,23.69,29.87 -104,801,253,23.69,29.87
all arm-tom-b rack K x/2 2 -97,786,-20,12,12 18,728,-20,12,12
all shell-tom-b rack K y/2 5 -97,761,-20,93,93 -97,812,-20,102,102
all mesh-tom-b rack W y/2 8 -97,812,-20,98,98 -97,816,-20,98,98
50/100 wear-tom-b rack L y/2 8 -97,816.1,-20,23.46,29.58 -97,817,-20,23.46,29.58
all arm-floor rack K x/2 2 -222,639,-348,12,12 18,728,-348,12,12
all shell-floor rack K y/2 5 -222,614,-348,99,99 -222,665,-348,108,108
all mesh-floor rack W y/2 8 -222,665,-348,104,104 -222,669,-348,104,104
50/100 wear-floor rack L y/2 8 -222,669.1,-348,24.84,31.32 -222,670,-348,24.84,31.32
all boom-crash crash-boom L y/2 2 0,676,600,10,10 22,970,516,10,10
all pad-crash crash K y/2 7 0,664,600,150,150 0,676,600,150,150 0,696,600,56,56 0,712,600,18,18
all boom-ride ride-boom L y/2 2 0,676,-620,10,10 22,970,-533.2,10,10
all pad-ride ride K y/2 7 0,664,-620,164,164 0,676,-620,164,164 0,696,-620,56,56 0,712,-620,18,18
all hihat rack D y/2 7 -410,730,497,123,123 -410,750,497,117,117 -410,759,497,28,28
all hat-arm rack K x/2 2 -410,710,497,10,10 24,729,502,10,10
all module rack W y/12 6 -113,792,-510,71,94 -113,852,-510,71,94
50/100 lcd rack D y/12 9 -129.5,852,-518.5,30.5,47.5 -129.5,855,-518.5,30.5,47.5
all kick kick-tower K x/2 5 -38,220,0,131,131 43,220,0,137,137
all kick-skin kick-tower W x/2 8 -40,220,0,110,110 -37,220,0,110,110
all tower-upright kick-tower W y/6 3 19,24,0,20,33 19,138,0,19,32
all kick-base kick-tower K y/12 3 64,0,0,128,108 64,28,0,128,108
all kick-pedal kick-pedal D y/12 3 -356,0,0,164,43 -356,28,0,164,43
all kick-board kick-footboard W x/5 4 -504,29,0,7,30 -191,71,0,8,39
all hihat-pedal hihat-pedal D y/12 3 -356,0,250,164,43 -356,28,250,164,43
all hihat-board hihat-footboard W x/5 4 -504,29,250,7,30 -191,71,250,8,39
all beater kick-beater K y/2 2 -156,89,0,7,7 -100,236,0,7,7
all felt kick-beater W x/2 10 -119,237,0,22,18 -88,237,0,22,18
all cushion throne-seat K y/2 11 -850,357,0,163,163 -850,421,0,170,170
all spindle throne-base L y/2 2 -850,22,0,18,18 -850,369,0,18,18
all leg0 throne-base K x/2 3 -1151,4,0,12,12 -850,155,0,12,12
all leg1 throne-base K z/2 3 -850,155,0,12,12 -701,4,248,12,12
all leg2 throne-base K z/2 3 -701,4,-248,12,12 -850,155,0,12,12
"""
def draw(a,s):
    plates(Kit("used-electronic-drum-kit",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-electronic-drum-kit",None,m),s,M,PLATES)
