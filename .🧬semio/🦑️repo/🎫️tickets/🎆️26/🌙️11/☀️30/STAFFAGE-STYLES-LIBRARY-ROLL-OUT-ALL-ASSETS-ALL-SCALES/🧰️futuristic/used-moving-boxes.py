"""🧊 Three sealed cartons stand on a flattened board with lifting flaps at the top."""
from plant_studio import Plant
s=Plant("used-moving-boxes","kraft-board","packing-tape","🪑️objects")
s.cut("""
crystal flat-box flat L@kraft-board-worn|-.48 .48 0 .014 -.35 .35 .012 .18|-.48 .48 0 .014 -.35 .35 .018 .18|-.48 .48 0 .014 -.35 .35 .024 .18|-.48 .48 0 .014 -.35 .35 .030 .18
crystal box-1 carton-1 H|-.307 .307 0.014 0.356 -.172 .172 .009 .15|-.307 .307 0.014 0.356 -.172 .172 .014 .15|-.307 .307 0.014 0.356 -.172 .172 .020 .15|-.307 .307 0.014 0.356 -.172 .172 .027 .15
crystal box-1 label-1 C@paper-label|.303 .308 0.084 0.17400000000000002 -.104 .026 .006 .17|.303 .308 0.084 0.17400000000000002 -.104 .026 .009 .17|.303 .308 0.084 0.17400000000000002 -.104 .026 .011 .17|.303 .308 0.084 0.17400000000000002 -.104 .026 .014 .17
crystal box-1 seal-1 O|-.308 .308 0.35 0.357 -.021 .018 .003 .16|-.308 .308 0.35 0.357 -.021 .018 .004 .16|-.308 .308 0.35 0.357 -.021 .018 .005 .16|-.308 .308 0.35 0.357 -.021 .018 .007 .16
crystal box-2 carton-2 H|-.307 .307 0.356 0.71 -.172 .172 .009 .15|-.307 .307 0.356 0.71 -.172 .172 .014 .15|-.307 .307 0.356 0.71 -.172 .172 .020 .15|-.307 .307 0.356 0.71 -.172 .172 .027 .15
crystal box-2 label-2 C@paper-label|.303 .308 0.426 0.516 -.104 .026 .006 .17|.303 .308 0.426 0.516 -.104 .026 .009 .17|.303 .308 0.426 0.516 -.104 .026 .011 .17|.303 .308 0.426 0.516 -.104 .026 .014 .17
crystal box-2 seal-2 O|-.308 .308 0.704 0.711 -.021 .018 .003 .16|-.308 .308 0.704 0.711 -.021 .018 .004 .16|-.308 .308 0.704 0.711 -.021 .018 .005 .16|-.308 .308 0.704 0.711 -.021 .018 .007 .16
crystal box-3 carton-3 H|-.307 .307 0.71 1.05 -.172 .172 .009 .15|-.307 .307 0.71 1.05 -.172 .172 .014 .15|-.307 .307 0.71 1.05 -.172 .172 .020 .15|-.307 .307 0.71 1.05 -.172 .172 .027 .15
crystal box-3 label-3 C@paper-label|.303 .308 0.78 0.87 -.104 .026 .006 .17|.303 .308 0.78 0.87 -.104 .026 .009 .17|.303 .308 0.78 0.87 -.104 .026 .011 .17|.303 .308 0.78 0.87 -.104 .026 .014 .17
crystal flap-r right O|-.307 .307 1.057 1.064 -.165 -.001 .003 .18|-.307 .307 1.057 1.064 -.165 -.001 .004 .18|-.307 .307 1.057 1.064 -.165 -.001 .005 .18|-.307 .307 1.057 1.064 -.165 -.001 .006 .18
crystal flap-l left L|-.307 .307 1.057 1.064 .001 .165 .003 .18|-.307 .307 1.057 1.064 .001 .165 .004 .18|-.307 .307 1.057 1.064 .001 .165 .005 .18|-.307 .307 1.057 1.064 .001 .165 .006 .18
""")
s.finish(["Three sealed cartons stand on a flattened board with lifting flaps at the top.","Drei verschlossene Kartons stehen auf einem flachen Zuschnitt mit aufklappbaren Deckellaschen.","The broken horizontal seams distinguish each carton in the narrow stack.","Unterbrochene waagerechte Fugen trennen die Kartons im schlanken Stapel."],[["Tape bands and labels","Klebebänder und Etiketten","Print marks","Druckmarken"],["Three cartons and lid flaps","Drei Kartons und Deckellaschen","Handwritten notes","Handschrift"],["Stepped base sheet","Abgesetzter Bodenzuschnitt","Fold scores","Rilllinien"],["Vertical stack","Senkrechter Stapel","Tape wrinkles","Klebebandfalten"]])
