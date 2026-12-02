"""🖋️ An enamel cooker carries four ringed hotplates and a drop-down oven above a pallet."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['enamel-white-aged', 'enamel-hob-stained', 'enamel-oven-dark', 'steel-galvanised', 'cast-iron-aged', 'stainless-dulled', 'door-glass', 'chrome-steel', 'abs-knob-aged', 'pp-black', 'mineral-wool', 'switchgear', 'tubular-element', 'pvc-cable', 'spruce-pallet']
NOTES=text(*["An enamel cooker carries four ringed hotplates and a drop-down oven above a pallet.","Ein Emailherd auf Palette trägt vier Kochplatten und eine abklappbare Ofentür."])
DECISIONS=bilingual_decisions([["Trim rings, six knobs, tray and glass door.","Zierringe, sechs Knöpfe, Blech und Glastür."],["Tray sits inside the open oven cavity.","Das Blech sitzt im offenen Backraum."],["Door window, hob and drawer.","Türfenster, Kochfeld und Schublade."],["Freestanding cooker on pallet slats.","Freistehender Herd auf Palettenbrettern."]],["An enamel cooker carries four ringed hotplates and a drop-down oven above a pallet.","Ein Emailherd auf Palette trägt vier Kochplatten und eine abklappbare Ofentür."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
50/100/200 skid4 pallet L y/12 14 300,0,-341,320,55 300,28,-341,320,55
500 skid4 pallet L y/12 14 287,0,-341,307,55 287,28,-341,307,55
50/100/200 foot4-51 pallet W y/12 14 51,28,-341,49,52 51,119,-341,49,52
500 foot4-51 pallet W y/12 14 51,28,-341,49,52 51,119,-341,49,52
50/100/200 foot4-306 pallet W y/12 14 306,28,-341,49,52 306,119,-341,49,52
500 foot4-306 pallet W y/12 14 306,28,-341,49,52 306,119,-341,49,52
50/100/200 foot4-562 pallet W y/12 14 562,28,-341,49,52 562,119,-341,49,52
500 foot4-562 pallet W y/12 14 556.5,28,-341,43.5,52 556.5,119,-341,43.5,52
50/100/200 skid345 pallet L y/12 14 300,0,0,320,55 300,28,0,320,55
500 skid345 pallet L y/12 14 287,0,0,307,55 287,28,0,307,55
50/100/200 foot345-51 pallet W y/12 14 51,28,0,49,52 51,119,0,49,52
500 foot345-51 pallet W y/12 14 51,28,0,49,52 51,119,0,49,52
50/100/200 foot345-306 pallet W y/12 14 306,28,0,49,52 306,119,0,49,52
500 foot345-306 pallet W y/12 14 306,28,0,49,52 306,119,0,49,52
50/100/200 foot345-562 pallet W y/12 14 562,28,0,49,52 562,119,0,49,52
500 foot345-562 pallet W y/12 14 556.5,28,0,43.5,52 556.5,119,0,43.5,52
50/100/200 skid686 pallet L y/12 14 300,0,341,320,55 300,28,341,320,55
500 skid686 pallet L y/12 14 287,0,341,307,55 287,28,341,307,55
50/100/200 foot686-51 pallet W y/12 14 51,28,341,49,52 51,119,341,49,52
500 foot686-51 pallet W y/12 14 51,28,341,49,52 51,119,341,49,52
50/100/200 foot686-306 pallet W y/12 14 306,28,341,49,52 306,119,341,49,52
500 foot686-306 pallet W y/12 14 306,28,341,49,52 306,119,341,49,52
50/100/200 foot686-562 pallet W y/12 14 562,28,341,49,52 562,119,341,49,52
500 foot686-562 pallet W y/12 14 556.5,28,341,43.5,52 556.5,119,341,43.5,52
50/100/200 board27 pallet-deck W y/12 14 27,119,0,50,400 27,144,0,50,400
500 board27 pallet-deck W y/12 14 27,119,0,50,400 27,144,0,50,400
50/100/200 board162 pallet-deck W y/12 14 162,119,0,50,400 162,144,0,50,400
500 board162 pallet-deck W y/12 14 162,119,0,50,400 162,144,0,50,400
50/100/200 board307 pallet-deck W y/12 14 307,119,0,50,400 307,144,0,50,400
500 board307 pallet-deck W y/12 14 307,119,0,50,400 307,144,0,50,400
50/100/200 board453 pallet-deck W y/12 14 453,119,0,50,400 453,144,0,50,400
500 board453 pallet-deck W y/12 14 453,119,0,50,400 453,144,0,50,400
50/100/200 board586 pallet-deck W y/12 14 586,119,0,50,400 586,144,0,50,400
500 board586 pallet-deck W y/12 14 568,119,0,32,400 568,144,0,32,400
all base carcass K y/12 2 295,144,0,295,248 295,195,0,295,248
all cheek4 carcass W y/12 0 294,192,-241,294,9 294,975,-241,294,9
all cheek486 carcass W y/12 0 294,192,241,294,9 294,975,241,294,9
all back carcass D y/12 2 10,196,0,10,237 10,969,0,10,237
all oven-floor carcass D y/12 2 302,315,0,277,237 302,342,0,277,237
all hob carcass W y/12 1 298.5,953,0,301.5,250 298.5,989,0,301.5,250
all ring152-1 carcass L y/2 5 152,989,-119,88,88 152,995,-119,88,88
all plate152-1 carcass K y/2 4 152,994,-119,83,83 152,1001,-119,83,83
all ring152-235 carcass L y/2 5 152,989,115,73,73 152,995,115,73,73
all plate152-235 carcass K y/2 4 152,994,115,68,68 152,1001,115,68,68
all ring433-1 carcass L y/2 5 433,989,-119,71,71 433,995,-119,71,71
all plate433-1 carcass K y/2 4 433,994,-119,66,66 433,1001,-119,66,66
all ring433-238 carcass L y/2 5 433,989,118,91,91 433,995,118,91,91
all plate433-238 carcass K y/2 4 433,994,118,86,86 433,1001,118,86,86
all drawer drawer W y/12 0 317,180,0,282,239 317,310,0,282,239
50/100/200 frame door W y/12 0 595.5,339,0,14.5,242 595.5,847,0,14.5,242
500 frame door W y/12 0 590.5,339,0,9.5,242 590.5,847,0,9.5,242
50/100/200 glass door D y/12 6 611.5,411,0,2.5,201 611.5,771,0,2.5,201
500 glass door D y/12 6 595.78,411,0,0.5,201 595.78,771,0,0.5,201
50/100/200 pull door K y/12 7 629.5,796,0,15.5,183 629.5,818,0,15.5,183
500 pull door K y/12 7 599.5,796,0,0.5,183 599.5,818,0,0.5,183
all fascia carcass W y/12 0 579,851,0,20,246 579,953,0,20,246
50/100/200 knob0 carcass L x/2 8 597,901,-190,21,21 615,901,-190,19,19
500 knob0 carcass L x/2 8 597,901,-190,21,21 600,901,-190,19,19
50/100/200 knob1 carcass L x/2 8 597,901,-115,21,21 615,901,-115,19,19
500 knob1 carcass L x/2 8 597,901,-115,21,21 600,901,-115,19,19
50/100/200 knob2 carcass L x/2 8 597,901,-40,21,21 615,901,-40,19,19
500 knob2 carcass L x/2 8 597,901,-40,21,21 600,901,-40,19,19
50/100/200 knob3 carcass K x/2 8 597,901,35,21,21 615,901,35,19,19
500 knob3 carcass K x/2 8 597,901,35,21,21 600,901,35,19,19
50/100/200 knob4 carcass L x/2 8 597,901,110,21,21 615,901,110,19,19
500 knob4 carcass L x/2 8 597,901,110,21,21 600,901,110,19,19
50/100/200 knob5 carcass L x/2 8 597,901,185,21,21 615,901,185,19,19
500 knob5 carcass L x/2 8 597,901,185,21,21 600,901,185,19,19
all baking-tray tray L y/12 3 308.5,551,0,246.5,212 308.5,561,0,246.5,212
50/100 scuff door W z/2 6 615,455,21,2,2 615,479,90,2,2
"""
def draw(a,s):
    plates(Kit("used-electric-cooker",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-electric-cooker",None,m),s,M,PLATES)
