"""🖋️ Twin pressed panels and folded fins sit on wall brackets above two floor pipes."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['painted-steel', 'brass', 'abs-plastic']
NOTES=text(*["Twin pressed panels and folded fins sit on wall brackets above two floor pipes.","Zwei Pressblechplatten und Faltbleche sitzen auf Wandhaltern über zwei Bodenrohren."])
DECISIONS=bilingual_decisions([["Water channels, valve ribs and top grille slots.","Wasserkanäle, Ventilrippen und Deckgitter."],["Two skins and the fin cavity remain separate.","Platten und Konvektorraum bleiben getrennt."],["Side section shows bracket stand-off.","Im Schnitt bleibt der Wandabstand sichtbar."],["Broad panel with a single projecting valve.","Breite Platte mit vorstehendem Ventil."]],["Twin pressed panels and folded fins sit on wall brackets above two floor pipes.","Zwei Pressblechplatten und Faltbleche sitzen auf Wandhaltern über zwei Bodenrohren."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all panel44 radiator W y/12 0 44,110,0,8,500 44,710,0,8,500
50/100 channel44-5 radiator L y/2 0 35,149,-465,2.5,2.5 35,668,-465,2.5,2.5
50/100 channel44-55 radiator L y/2 0 35,149,-415,2.5,2.5 35,668,-415,2.5,2.5
50/100/200/500 channel44-105 radiator L y/2 0 35,149,-365,2.5,2.5 35,668,-365,2.5,2.5
50/100 channel44-155 radiator L y/2 0 35,149,-315,2.5,2.5 35,668,-315,2.5,2.5
50/100 channel44-205 radiator L y/2 0 35,149,-265,2.5,2.5 35,668,-265,2.5,2.5
50/100 channel44-255 radiator L y/2 0 35,149,-215,2.5,2.5 35,668,-215,2.5,2.5
50/100/200/500 channel44-305 radiator L y/2 0 35,149,-165,2.5,2.5 35,668,-165,2.5,2.5
50/100 channel44-355 radiator L y/2 0 35,149,-115,2.5,2.5 35,668,-115,2.5,2.5
50/100 channel44-405 radiator L y/2 0 35,149,-65,2.5,2.5 35,668,-65,2.5,2.5
50/100 channel44-455 radiator L y/2 0 35,149,-15,2.5,2.5 35,668,-15,2.5,2.5
50/100/200/500 channel44-505 radiator L y/2 0 35,149,35,2.5,2.5 35,668,35,2.5,2.5
50/100 channel44-555 radiator L y/2 0 35,149,85,2.5,2.5 35,668,85,2.5,2.5
50/100 channel44-605 radiator L y/2 0 35,149,135,2.5,2.5 35,668,135,2.5,2.5
50/100 channel44-655 radiator L y/2 0 35,149,185,2.5,2.5 35,668,185,2.5,2.5
50/100/200/500 channel44-705 radiator L y/2 0 35,149,235,2.5,2.5 35,668,235,2.5,2.5
50/100 channel44-755 radiator L y/2 0 35,149,285,2.5,2.5 35,668,285,2.5,2.5
50/100 channel44-805 radiator L y/2 0 35,149,335,2.5,2.5 35,668,335,2.5,2.5
50/100 channel44-855 radiator L y/2 0 35,149,385,2.5,2.5 35,668,385,2.5,2.5
50/100/200/500 channel44-905 radiator L y/2 0 35,149,435,2.5,2.5 35,668,435,2.5,2.5
all panel126 radiator W y/12 0 126,110,0,8,500 126,710,0,8,500
50/100 channel126-5 radiator L y/2 0 135,149,-465,2.5,2.5 135,668,-465,2.5,2.5
50/100 channel126-55 radiator L y/2 0 135,149,-415,2.5,2.5 135,668,-415,2.5,2.5
50/100/200/500 channel126-105 radiator L y/2 0 135,149,-365,2.5,2.5 135,668,-365,2.5,2.5
50/100 channel126-155 radiator L y/2 0 135,149,-315,2.5,2.5 135,668,-315,2.5,2.5
50/100 channel126-205 radiator L y/2 0 135,149,-265,2.5,2.5 135,668,-265,2.5,2.5
50/100 channel126-255 radiator L y/2 0 135,149,-215,2.5,2.5 135,668,-215,2.5,2.5
50/100/200/500 channel126-305 radiator L y/2 0 135,149,-165,2.5,2.5 135,668,-165,2.5,2.5
50/100 channel126-355 radiator L y/2 0 135,149,-115,2.5,2.5 135,668,-115,2.5,2.5
50/100 channel126-405 radiator L y/2 0 135,149,-65,2.5,2.5 135,668,-65,2.5,2.5
50/100 channel126-455 radiator L y/2 0 135,149,-15,2.5,2.5 135,668,-15,2.5,2.5
50/100/200/500 channel126-505 radiator L y/2 0 135,149,35,2.5,2.5 135,668,35,2.5,2.5
50/100 channel126-555 radiator L y/2 0 135,149,85,2.5,2.5 135,668,85,2.5,2.5
50/100 channel126-605 radiator L y/2 0 135,149,135,2.5,2.5 135,668,135,2.5,2.5
50/100 channel126-655 radiator L y/2 0 135,149,185,2.5,2.5 135,668,185,2.5,2.5
50/100/200/500 channel126-705 radiator L y/2 0 135,149,235,2.5,2.5 135,668,235,2.5,2.5
50/100 channel126-755 radiator L y/2 0 135,149,285,2.5,2.5 135,668,285,2.5,2.5
50/100 channel126-805 radiator L y/2 0 135,149,335,2.5,2.5 135,668,335,2.5,2.5
50/100 channel126-855 radiator L y/2 0 135,149,385,2.5,2.5 135,668,385,2.5,2.5
50/100/200/500 channel126-905 radiator L y/2 0 135,149,435,2.5,2.5 135,668,435,2.5,2.5
all end4 radiator W y/12 0 85,112,-501,50,5 85,706,-501,50,5
all end1006 radiator W y/12 0 85,112,501,50,5 85,706,501,50,5
all grille radiator L y/12 0 85,700,0,49,498 85,710,0,49,498
50/100 slot2 radiator K y/12 0 86,709,-453,32,5 86,711,-453,32,5
50/100 slot34 radiator K y/12 0 86,709,-421,32,5 86,711,-421,32,5
50/100 slot66 radiator K y/12 0 86,709,-389,32,5 86,711,-389,32,5
50/100 slot98 radiator K y/12 0 86,709,-357,32,5 86,711,-357,32,5
50/100 slot130 radiator K y/12 0 86,709,-325,32,5 86,711,-325,32,5
50/100 slot162 radiator K y/12 0 86,709,-293,32,5 86,711,-293,32,5
50/100 slot194 radiator K y/12 0 86,709,-261,32,5 86,711,-261,32,5
50/100 slot226 radiator K y/12 0 86,709,-229,32,5 86,711,-229,32,5
50/100 slot258 radiator K y/12 0 86,709,-197,32,5 86,711,-197,32,5
50/100 slot290 radiator K y/12 0 86,709,-165,32,5 86,711,-165,32,5
50/100 slot322 radiator K y/12 0 86,709,-133,32,5 86,711,-133,32,5
50/100 slot354 radiator K y/12 0 86,709,-101,32,5 86,711,-101,32,5
50/100 slot386 radiator K y/12 0 86,709,-69,32,5 86,711,-69,32,5
50/100 slot418 radiator K y/12 0 86,709,-37,32,5 86,711,-37,32,5
50/100 slot450 radiator K y/12 0 86,709,-5,32,5 86,711,-5,32,5
50/100 slot482 radiator K y/12 0 86,709,27,32,5 86,711,27,32,5
50/100 slot514 radiator K y/12 0 86,709,59,32,5 86,711,59,32,5
50/100 slot546 radiator K y/12 0 86,709,91,32,5 86,711,91,32,5
50/100 slot578 radiator K y/12 0 86,709,123,32,5 86,711,123,32,5
50/100 slot610 radiator K y/12 0 86,709,155,32,5 86,711,155,32,5
50/100 slot642 radiator K y/12 0 86,709,187,32,5 86,711,187,32,5
50/100 slot674 radiator K y/12 0 86,709,219,32,5 86,711,219,32,5
50/100 slot706 radiator K y/12 0 86,709,251,32,5 86,711,251,32,5
50/100 slot738 radiator K y/12 0 86,709,283,32,5 86,711,283,32,5
50/100 slot770 radiator K y/12 0 86,709,315,32,5 86,711,315,32,5
50/100 slot802 radiator K y/12 0 86,709,347,32,5 86,711,347,32,5
50/100 slot834 radiator K y/12 0 86,709,379,32,5 86,711,379,32,5
50/100 slot866 radiator K y/12 0 86,709,411,32,5 86,711,411,32,5
50/100 slot898 radiator K y/12 0 86,709,443,32,5 86,711,443,32,5
all bracket239-4 radiator D y/12 0 22.5,239,-326,22.5,15 22.5,260,-326,22.5,15
all bracket605-4 radiator D y/12 0 22.5,605,-326,22.5,15 22.5,626,-326,22.5,15
all bracket239-656 radiator D y/12 0 22.5,239,326,22.5,15 22.5,260,326,22.5,15
all bracket605-656 radiator D y/12 0 22.5,605,326,22.5,15 22.5,626,326,22.5,15
all tail5 radiator L y/2 1 85,0,-420,9,9 85,112,-420,9,9
all tail56 radiator L y/2 1 85,0,-369,9,9 85,112,-369,9,9
all valve-block radiator D y/12 1 82,73,-395.5,23,43.5 82,118,-395.5,23,43.5
all head valve-head W z/3 2 85,660,-595,25,25 85,660,-584,27,27 85,660,-530,25,25 85,660,-507,15,15
50/100/200 convect5 radiator L y/2 0 61,152,-425,3,3 108,678,-406,3,3
50/100/200 convect51 radiator L y/2 0 61,152,-379,3,3 108,678,-360,3,3
50/100/200 convect97 radiator L y/2 0 61,152,-333,3,3 108,678,-314,3,3
50/100/200 convect143 radiator L y/2 0 61,152,-287,3,3 108,678,-268,3,3
50/100/200 convect189 radiator L y/2 0 61,152,-241,3,3 108,678,-222,3,3
50/100/200 convect235 radiator L y/2 0 61,152,-195,3,3 108,678,-176,3,3
50/100/200 convect281 radiator L y/2 0 61,152,-149,3,3 108,678,-130,3,3
50/100/200 convect327 radiator L y/2 0 61,152,-103,3,3 108,678,-84,3,3
50/100/200 convect373 radiator L y/2 0 61,152,-57,3,3 108,678,-38,3,3
50/100/200 convect419 radiator L y/2 0 61,152,-11,3,3 108,678,8,3,3
50/100/200 convect465 radiator L y/2 0 61,152,35,3,3 108,678,54,3,3
50/100/200 convect511 radiator L y/2 0 61,152,81,3,3 108,678,100,3,3
50/100/200 convect557 radiator L y/2 0 61,152,127,3,3 108,678,146,3,3
50/100/200 convect603 radiator L y/2 0 61,152,173,3,3 108,678,192,3,3
50/100/200 convect649 radiator L y/2 0 61,152,219,3,3 108,678,238,3,3
50/100/200 convect695 radiator L y/2 0 61,152,265,3,3 108,678,284,3,3
50/100/200 convect741 radiator L y/2 0 61,152,311,3,3 108,678,330,3,3
50/100/200 convect787 radiator L y/2 0 61,152,357,3,3 108,678,376,3,3
50/100/200 convect833 radiator L y/2 0 61,152,403,3,3 108,678,422,3,3
50/100/200 convect879 radiator L y/2 0 61,152,449,3,3 108,678,468,3,3
"""
def draw(a,s):
    plates(Kit("panel-radiator",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("panel-radiator",None,m),s,M,PLATES)
