"""🖋️ A close-coupled pan with hinged seat and cistern lid rests on its half pallet."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['vitreous-china-pan', 'vitreous-china-cistern', 'duroplast-seat', 'rubber-buffer', 'chromed-zinc', 'pp-fittings', 'pe-cap', 'spruce-pallet', 'corrugated-board']
NOTES=text(*["A close-coupled pan with hinged seat and cistern lid rests on its half pallet.","Ein Stand-WC mit Klappsitz und Spülkastendeckel steht auf einer Halbpalette."])
DECISIONS=bilingual_decisions([["Cistern button, rear cap and seat ring.","Spültaste, Abflusskappe und Sitzring."],["Separate cistern lid and bowl rim.","Getrennter Spülkastendeckel und Beckenrand."],["Ceramic pedestal and hinged seat.","Keramiksockel und Klappsitz."],["Pan, cistern and pallet.","Becken, Kasten und Palette."]],["A close-coupled pan with hinged seat and cistern lid rests on its half pallet.","Ein Stand-WC mit Klappsitz und Spülkastendeckel steht auf einer Halbpalette."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all runner-240 pallet L y/12 7 0,0,-240,400,54 0,21,-240,400,54
all block-240at1 pallet W y/12 7 -316,21,-240,66,54 -316,119,-240,66,54
all block-240at616 pallet W y/12 7 299,21,-240,66,54 299,119,-240,66,54
all runner0 pallet L y/12 7 0,0,0,400,54 0,21,0,400,54
all block0at1 pallet W y/12 7 -316,21,0,66,54 -316,119,0,66,54
all block0at616 pallet W y/12 7 299,21,0,66,54 299,119,0,66,54
all runner240 pallet L y/12 7 0,0,240,400,54 0,21,240,400,54
all block240at1 pallet W y/12 7 -316,21,240,66,54 -316,119,240,66,54
all block240at616 pallet W y/12 7 299,21,240,66,54 299,119,240,66,54
all slat0 pallet W y/12 7 -332,119,0,68,300 -332,144,0,68,300
all slat1 pallet W y/12 7 -166,119,0,68,300 -166,144,0,68,300
all slat2 pallet W y/12 7 0,119,0,68,300 0,144,0,68,300
all slat3 pallet W y/12 7 166,119,0,68,300 166,144,0,68,300
all slat4 pallet W y/12 7 332,119,0,68,300 332,144,0,68,300
all cardboard pallet L y/12 8 3.5,144,0,352.5,213 3.5,149,0,352.5,213
all foot pan W y/4 0 -10,149,0,180,118 -14,179,0,173,110 -49,301,0,116,91 -35,388,0,127,99
all bowl pan W y/2 0 -27,335,0,143,98 2,391,0,180,124 34,465,0,222,158 49,536,0,237,182 46,562,0,240,184
all throat pan D y/2 0 52,557,0,166,115 52,565,0,173,121
all seat-side-145 seat W x/2 2 -140,579,-94.25,10,26 -64,580,-145,11,25 69,580,-149.35,11,25 166,580,-133.4,11,26 250,579,-60.9,10,30
all seat-side145 seat W x/2 2 -140,579,94.25,10,26 -64,580,145,11,25 69,580,149.35,11,25 166,580,133.4,11,26 250,579,60.9,10,30
all seat-nose seat W y/3 2 234,573,0,38,86 235,586,0,38,88
all lid lid W y/2 2 49,588,0,227,170 52,602,0,226,169 52,608,0,199,147
all outlet pan K x/2 6 -266,325,0,50,50 -179,325,0,53,53
all cistern cistern W y/7 1 -243,545,0,86,151 -252,598,0,89,158 -250,917,0,94,172
all tank-cover cistern-lid W y/7 1 -249,915,0,99,176 -249,938,0,99,176
all button button K y/2 4 -255,937,0,25,25 -255,944,0,25,25
50/100 tape-63 cistern-lid L y/12 8 -249,938,-63,96,11 -249,940,-63,96,11
50/100 tape63 cistern-lid L y/12 8 -249,938,63,96,11 -249,940,63,96,11
50 flush-split button W y/12 4 -255.5,943,0,20.5,2 -255.5,945,0,20.5,2
"""
def draw(a,s):
    plates(Kit("used-wc-pan-cistern",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-wc-pan-cistern",None,m),s,M,PLATES)
