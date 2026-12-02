"""🧊 Electronic drum rack and separate throne"""
from plant_studio import Plant
s=Plant("used-electronic-drum-kit","alu-anodised","mesh-polyester","🔌️appliances")
s.cut("""
crystal rack left-upright H|-.028 .028 0 1.0 .579 .62 .007 .15|-.028 .028 0 1.0 .579 .62 .007 .15|-.028 .028 0 1.0 .579 .62 .007 .15|-.028 .028 0 1.0 .579 .62 .007 .15
crystal rack right-upright L|-.028 .028 0 1.0 -.646 -.604 .007 .15|-.028 .028 0 1.0 -.646 -.604 .007 .15|-.028 .028 0 1.0 -.646 -.604 .007 .15|-.028 .028 0 1.0 -.646 -.604 .007 .15
crystal rack crossbar D|-.03 .031 .626 .681 -.625 .60 .012 .18|-.03 .031 .626 .681 -.625 .60 .012 .18|-.03 .031 .626 .681 -.625 .60 .012 .18|-.03 .031 .626 .681 -.625 .60 .012 .18
crystal rack feet D|-.464 .30 0 .037 -.63 .609 .012 .15|-.464 .30 0 .037 -.63 .609 .012 .15|-.464 .30 0 .037 -.63 .609 .012 .15|-.464 .30 0 .037 -.63 .609 .012 .15
crystal rack tom-a V|-.15 .121 .676 .774 -.39 -.12 .029 .19|-.15 .121 .676 .774 -.39 -.12 .035 .19|-.15 .121 .676 .774 -.39 -.12 .041 .19|-.15 .121 .676 .774 -.39 -.12 .049 .19
crystal rack tom-b L|-.17 .104 .695 .786 .15 .396 .026 .19|-.17 .104 .695 .786 .15 .396 .031 .19|-.17 .104 .695 .786 .15 .396 .037 .19|-.17 .104 .695 .786 .15 .396 .045 .19
crystal rack snare O|-.396 -.14 .546 .61 .208 .48 .023 .22|-.396 -.14 .546 .61 .208 .48 .023 .22|-.396 -.14 .546 .61 .208 .48 .023 .22|-.396 -.14 .546 .61 .208 .48 .023 .22
crystal crash crash-pad L|-.006 .075 .525 .825 .454 .75 .028 .22|-.006 .075 .525 .825 .454 .746 .035 .22|-.006 .075 .525 .825 .454 .75 .043 .22|-.006 .075 .525 .825 .454 .75 .05 .22
crystal ride ride-pad V|-.006 .079 .51 .836 -.785 -.456 .031 .24|-.006 .079 .51 .836 -.784 -.456 .038 .24|-.006 .079 .51 .836 -.785 -.456 .045 .24|-.006 .079 .51 .836 -.785 -.456 .053 .24
crystal kick-tower bass-pad D|-.109 .218 .023 .42 -.195 .195 .046 .23|-.109 .218 .023 .42 -.195 .195 .046 .23|-.109 .218 .023 .42 -.195 .195 .046 .23|-.109 .218 .023 .42 -.195 .195 .046 .23
crystal kick-footboard pedal L|-.512 -.21 .026 .125 -.045 .045 .025 .2|-.512 -.21 .026 .125 -.045 .045 .025 .2|-.512 -.21 .026 .125 -.045 .045 .025 .2|-.512 -.21 .026 .125 -.045 .045 .025 .2
crystal kick-beater beater C|-.243 -.131 .146 .348 -.024 .024 .014 .16|-.243 -.131 .146 .348 -.024 .024 .014 .16|-.243 -.131 .146 .348 -.024 .024 .014 .16|-.243 -.131 .146 .348 -.024 .024 .014 .16
crystal throne-base stool-base D|-1.151 -.694 .0 .046 -.262 .262 .011 .19|-1.151 -.694 .0 .046 -.262 .262 .011 .19|-1.151 -.694 .0 .046 -.262 .262 .011 .19|-1.151 -.694 .0 .046 -.262 .262 .011 .19
crystal throne-base stool-stem L|-.88 -.817 .008 .359 -.024 .024 .009 .15|-.88 -.817 .008 .359 -.024 .024 .009 .15|-.88 -.817 .008 .359 -.024 .024 .009 .15|-.88 -.817 .008 .359 -.024 .024 .009 .15
crystal throne-seat stool H|-1.015 -.685 .32 .48 -.162 .166 .042 .22|-1.015 -.685 .32 .48 -.162 .166 .042 .22|-1.015 -.685 .32 .48 -.162 .166 .042 .22|-1.015 -.685 .32 .48 -.162 .166 .042 .22
""")
s.finish(["Electronic drum rack and separate throne","Elektronisches Schlagzeugrack mit separatem Hocker","Twin cymbal pads frame the drum pads and kick pedal","Zwei Beckenpads rahmen Trommelpads und Fußmaschine"],[["Separate beater and stool","Getrennter Schlägel und Hocker","Pad wiring","Padverkabelung"],["Individual tom housings","Einzelne Tomgehäuse","Rack clamps","Rackklemmen"],["Broad cymbal edges","Breitere Beckenränder","Felt washers","Filzscheiben"],["Heavy faceted drum pads","Kräftige facettierte Trommelpads","Surface seams","Oberflächenfugen"]])
