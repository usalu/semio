"""🖋️ Three pearl buttons and a flared brass bell share a plush-lined case with two mutes."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['case-ply-tolex', 'tolex-torn', 'plush-foam', 'nickel-steel', 'handle-pvc', 'brass-lacquer', 'brass-worn', 'nickel-silver', 'button-pearl', 'silver-plate', 'aluminium-spun', 'cork', 'fibre-painted', 'pe-bottle', 'microfibre']
NOTES=text(*["Three pearl buttons and a flared brass bell share a plush-lined case with two mutes.","Drei Perlmuttknöpfe und ein geschweifter Messingtrichter liegen mit zwei Dämpfern im ausgekleideten Koffer."])
DECISIONS=bilingual_decisions([["Perinet casings, moving slides, mute fittings and mouthpiece.","Périnetventile, bewegliche Züge, Dämpferbesätze und Mundstück."],["Three buttons and a flared bell with dark bore.","Drei Knöpfe und Schalltrichter mit dunkler Öffnung."],["Looped tubing, mute pair and mouth cup.","Rohrschleifen, Dämpferpaar und Mundstück."],["Valve bank and trumpet profile in its case.","Ventilgruppe und Trompetenkontur im Koffer."]],["Three pearl buttons and a flared brass bell share a plush-lined case with two mutes.","Drei Perlmuttknöpfe und ein geschweifter Messingtrichter liegen mit zwei Dämpfern im ausgekleideten Koffer."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all bottom case L y/12 2 0,0,-10.5,320,180.5 0,17,-10.5,320,180.5
all rail-186 case K y/12 0 0,7,-186,321,6 0,120,-186,321,6
all rail166 case K y/12 0 0,7,166,321,6 0,120,166,321,6
all case-end-315 case K y/12 0 -315,10,-10.5,6,179.5 -315,120,-10.5,6,179.5
all case-end315 case K y/12 0 315,10,-10.5,6,179.5 315,120,-10.5,6,179.5
all open-lid lid W y/12 0 0,119,175,320,8 0,448,234,320,8
all lid-wall-310 lid K y/12 0 -310,113,196,10,28 -310,439,255,10,28
all lid-wall310 lid K y/12 0 310,113,196,10,28 310,439,255,10,28
all case-grip case K y/12 4 0,71,-193.5,73,7.5 0,86,-193.5,73,7.5
all leadpipe trumpet W x/2 5 -177,42,-90,7,7 224,42,-90,7,7
all bell-tube bell W x/2 5 -177,82,-90,8,8 22,82,-90,9,9 145,82,-90,12,12 211,82,-90,21,21 262,82,-90,39,39 297,82,-90,61,61
all bell-inside bell K x/2 6 297,82,-90,56,56 298,82,-90,55,55
all mouthpiece mouthpiece W x/2 9 -243,42,-90,13,13 -234,42,-90,17,17 -215,42,-90,8,8 -172,42,-90,5,5
all cylinder1 casing-1 W z/2 7 23,61,-122,10,10 23,61,-47,10,10
all stem1 piston-1 K z/2 7 23,61,-149,3,3 23,61,-114,3,3
all button1 piston-1 W z/2 8 23,61,-152,8,8 23,61,-146,8,8
all cylinder2 casing-2 W z/2 7 47,61,-122,10,10 47,61,-47,10,10
all stem2 piston-2 K z/2 7 47,61,-149,3,3 47,61,-114,3,3
all button2 piston-2 W z/2 8 47,61,-152,8,8 47,61,-146,8,8
all cylinder3 casing-3 W z/2 7 71,61,-122,10,10 71,61,-47,10,10
all stem3 piston-3 K z/2 7 71,61,-149,3,3 71,61,-114,3,3
all button3 piston-3 W z/2 8 71,61,-152,8,8 71,61,-146,8,8
all main-slide-a main-slide W x/2 7 63,42,-90,5,5 232,42,-90,5,5
all main-slide-b main-slide W x/2 7 63,42,-50,5,5 232,42,-50,5,5
all main-slide-bow main-slide W z/2 7 232,42,-90,6,6 232,42,-50,6,6
all slide-1-a slide-1 W x/2 7 -27,49,-69,5,5 24,49,-69,5,5
all slide-1-b slide-1 W x/2 7 -27,49,-40,5,5 24,49,-40,5,5
all slide-1-bow slide-1 W z/2 7 -27,49,-69,6,6 -27,49,-40,6,6
all slide-2-a slide-2 W x/2 7 46,58,-48,5,5 95,58,-48,5,5
all slide-2-b slide-2 W x/2 7 46,58,-20,5,5 95,58,-20,5,5
all slide-2-bow slide-2 W z/2 7 95,58,-48,6,6 95,58,-20,6,6
all slide-3-a slide-3 W x/2 7 -58,82,-62,5,5 68,82,-62,5,5
all slide-3-b slide-3 W x/2 7 -58,82,-28,5,5 68,82,-28,5,5
all slide-3-bow slide-3 W z/2 7 -58,82,-62,6,6 -58,82,-28,6,6
all straight-mute straight-mute W x/2 10 -295,69,84,38,38 -279,69,84,38,38 -200,69,84,11,11 -185,69,84,9,9
all cup-mute cup-mute W x/2 12 -144,84,84,54,54 -128,84,84,54,54 -49,84,84,11,11 -34,84,84,9,9
all oil oil-bottle W y/12 13 7.5,21,107.5,20.5,16.5 7.5,73,107.5,20.5,16.5
50/100 oil-cap oil-bottle K y/12 13 8,71,108,10,10 8,87,108,10,10
50 school-mark lid L y/12 0 173,371,221,57,4 173,404,221,57,4
50/100 cap23 casing-1 K z/2 7 23,61,-124,12,12 23,61,-119,12,12
50/100 cap47 casing-2 K z/2 7 47,61,-124,12,12 47,61,-119,12,12
50/100 cap71 casing-3 K z/2 7 71,61,-124,12,12 71,61,-119,12,12
"""
def draw(a,s):
    plates(Kit("used-trumpet",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-trumpet",None,m),s,M,PLATES)
