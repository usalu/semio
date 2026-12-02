"""🧊 Palletised dishwasher with tilting front"""
from plant_studio import Plant
s=Plant("used-dishwasher","painted-steel","panel-abs","🔌️appliances")
s.cut("""
crystal pallet pallet D@pallet-spruce|-.1 .7 0 .144 -.3 .3 .027 .18|-.1 .7 0 .144 -.3 .3 .033 .18|-.1 .7 0 .144 -.3 .3 .04 .18|-.1 .7 0 .144 -.3 .3 .05 .18
crystal base base D|.001 .525 .144 .255 -.299 .299 .025 .17|.001 .525 .144 .255 -.299 .299 .025 .17|.001 .525 .144 .255 -.299 .299 .025 .17|.001 .525 .144 .255 -.299 .299 .025 .17
crystal side-l left-side H|.001 .545 .164 .964 .28 .3 .007 .15|.001 .545 .164 .964 .28 .3 .007 .15|.001 .545 .164 .964 .28 .3 .007 .15|.001 .545 .164 .964 .28 .3 .007 .15
crystal side-r right-side H|.001 .545 .164 .964 -.30 -.28 .007 .15|.001 .545 .164 .964 -.30 -.28 .007 .15|.001 .545 .164 .964 -.30 -.28 .007 .15|.001 .545 .164 .964 -.30 -.28 .007 .15
crystal back bac D|0 .022 .164 .964 -.298 .298 .006 .15|0 .022 .164 .964 -.298 .298 .006 .15|0 .022 .164 .964 -.298 .298 .006 .15|0 .022 .164 .964 -.298 .298 .006 .15
crystal worktop worktop L|0 .6 .964 .994 -.3 .3 .009 .16|0 .6 .964 .994 -.3 .3 .009 .16|0 .6 .964 .994 -.3 .3 .009 .16|0 .6 .964 .994 -.3 .3 .009 .16
crystal basket-lower basket L@coated-wire|.069 .526 .269 .46 -.269 .27 .036 .18|.069 .526 .269 .46 -.269 .27 .036 .18|.069 .526 .269 .46 -.269 .27 .036 .18|.069 .526 .269 .46 -.269 .27 .036 .18
crystal basket-upper tray H@coated-wire|.07 .519 .599 .768 -.262 .262 .029 .18|.07 .519 .599 .768 -.262 .262 .029 .18|.07 .519 .599 .768 -.262 .262 .029 .18|.07 .519 .599 .768 -.262 .262 .029 .18
crystal door door L|.545 .622 .269 .959 -.299 .299 .026 .19|.545 .622 .269 .959 -.299 .299 .033 .19|.545 .622 .269 .959 -.299 .299 .04 .19|.545 .622 .269 .959 -.299 .299 .049 .19
crystal door controls O|.612 .622 .862 .929 -.21 .213 .004 .16|.612 .622 .862 .929 -.21 .213 .004 .16|.612 .622 .862 .929 -.21 .213 .004 .16|.612 .622 .862 .929 -.21 .213 .004 .16
crystal plinth plinth D|.525 .545 .154 .269 -.299 .299 .006 .16|.525 .545 .154 .269 -.299 .299 .006 .16|.525 .545 .154 .269 -.299 .299 .006 .16|.525 .545 .154 .269 -.299 .299 .006 .16
""")
s.finish(["Palletised dishwasher with tilting front","Geschirrspüler auf Palette mit kippender Front","Recessed plinth and projecting worktop frame the folding door","Eingezogener Sockel und Arbeitsplatte rahmen die Klapptür"],[["Two independent basket trays","Zwei getrennte Korbwannen","Wire mesh","Drahtgitter"],["Separate upper fascia","Getrennte obere Blende","Dial marks","Knopfmarken"],["Wide door bevel","Breite Türfase","Hose loops","Schlauchschleifen"],["Broad pallet and door frame","Breite Palette und Türrahmen","Packing tape","Packband"]])
