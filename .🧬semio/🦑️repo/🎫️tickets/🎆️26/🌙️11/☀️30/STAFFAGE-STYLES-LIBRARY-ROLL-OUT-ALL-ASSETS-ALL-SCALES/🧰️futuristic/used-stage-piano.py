"""🧊 Stage piano in an open gig bag"""
from plant_studio import Plant
s=Plant("used-stage-piano","housing-steel","lcd-glass","🔌️appliances")
s.cut("""
crystal case gigbag D@case-nylon|-.78 -.356 0 .09 -.7 .7 .024 .17|-.78 -.356 0 .09 -.7 .7 .03 .17|-.78 -.356 0 .09 -.7 .7 .038 .17|-.78 -.356 0 .09 -.7 .7 .045 .17
crystal case-lid flap L@case-nylon|-1.16 -.78 0 .09 -.7 .7 .026 .15|-1.16 -.78 0 .09 -.7 .7 .033 .15|-1.16 -.78 0 .09 -.7 .7 .04 .15|-1.16 -.78 0 .09 -.7 .7 .047 .15
crystal piano keyboard H|-.755 -.425 .012 .17 -.665 .665 .023 .18|-.755 -.425 .012 .17 -.665 .665 .029 .18|-.755 -.425 .012 .162 -.665 .665 .034 .18|-.755 -.425 .012 .162 -.665 .665 .038 .18
crystal piano keys L@key-acrylic|-.545 -.426 .107 .149 -.637 .637 .009 .14|-.545 -.426 .107 .149 -.637 .637 .009 .14|-.545 -.426 .107 .149 -.637 .637 .009 .14|-.545 -.426 .107 .149 -.637 .637 .009 .14
crystal piano register O|-.704 -.582 .151 .163 -.119 .119 .004 .16|-.704 -.582 .151 .163 -.119 .119 .004 .16|-.704 -.582 .151 .162 -.119 .119 .004 .16|-.704 -.582 .151 .162 -.119 .119 .004 .16
beam stand-leg-a cross-leg-a D|-.461 .461 -.15 .15 .018 .018 .012|-.461 .461 -.15 .15 .018 .018 .012|-.461 .461 -.15 .15 .018 .018 .012|-.461 .461 -.15 .15 .018 .018 .012
beam stand-leg-b cross-leg-b L|-.461 .461 -.15 .15 .018 .018 .012|-.461 .461 -.15 .15 .018 .018 .012|-.461 .461 -.15 .15 .018 .018 .012|-.461 .461 -.15 .15 .018 .018 .012
crystal stand-hub stand-base D|-.21 .21 .016 .052 -.025 .025 .011 .18|-.21 .21 .016 .052 -.025 .025 .011 .18|-.21 .21 .016 .052 -.025 .025 .011 .18|-.21 .215 .016 .052 -.025 .025 .011 .18
crystal pedal sustain L|-.1e1 -.88 .015 .075 .10 .20 .011 .19|-.1e1 -.88 .015 .075 .10 .20 .011 .19|-.1e1 -.88 .015 .075 .10 .20 .011 .19|-.1e1 -.88 .015 .075 .10 .20 .011 .19
crystal psu transformer D|-1.04 -.985 .015 .05 -.51 -.39 .009 .17|-1.04 -.985 .015 .05 -.51 -.39 .009 .17|-1.04 -.985 .015 .05 -.51 -.39 .009 .17|-1.04 -.985 .015 .05 -.51 -.39 .009 .17
""")
s.finish(["Stage piano in an open gig bag","Bühnenpiano in offener Tragetasche","Long keyboard alongside folded stand and sustain pedal","Lange Tastatur neben Klappständer und Haltepedal"],[["Separate keyboard and display","Getrennte Tastatur und Anzeige","Key lettering","Tastenbeschriftung"],["Folded crossed frame","Zusammengelegter Kreuzrahmen","Bag stitching","Taschennähte"],["Lower instrument crest","Niedrigerer Instrumentenrücken","Socket legends","Buchsenbeschriftung"],["Broader bag corners","Breitere Taschenecken","Zipper links","Reißverschlussglieder"]])
