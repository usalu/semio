"""🧊 Room thermostat with a recessed dial"""
from plant_studio import Plant
s=Plant("room-thermostat","abs-plastic","lcd-glass","🔌️appliances")
s.cut("""
crystal housing wall-pad H|-.045 .045 -.045 .045 -.002 .014 .006 .17|-.045 .045 -.045 .045 -.002 .014 .008 .17|-.045 .045 -.045 .045 -.002 .014 .01 .17|-.045 .045 -.045 .045 -.002 .014 .013 .17
crystal housing display V|-.031 .031 .01 .032 -.005 -.001 .003 .15|-.031 .031 .01 .032 -.005 -.001 .003 .15|-.031 .031 .01 .032 -.005 -.001 .003 .15|-.031 .031 .01 .032 -.005 -.001 .003 .15
crystal dial dial L|-.021 .021 -.035 .007 -.013 .002 .006 .2|-.021 .021 -.035 .007 -.013 .002 .007 .2|-.021 .021 -.035 .007 -.013 .002 .009 .2|-.021 .021 -.035 .007 -.013 .002 .01 .2
crystal dial witness C|-.002 .003 -.029 -.014 -.013 -.011 .0007 .15|-.002 .003 -.029 -.014 -.013 -.011 .0007 .15|-.002 .003 -.029 -.014 -.013 -.011 .0007 .15|-.002 .003 -.029 -.014 -.013 -.011 .0007 .15
""")
s.finish(["Room thermostat with a recessed dial","Raumthermostat mit eingelassenem Drehrad","Square backplate with a register above the control","Quadratische Rückenplatte mit Anzeige über dem Regler"],[["Independent dial witness","Eigene Reglermarke","Digits","Ziffern"],["Flush glass window","Bündiges Glasfenster","Temperature scale","Temperaturskala"],["Broad plate corners","Breite Plattenecken","Dial grooves","Drehrillen"],["Strong control bevel","Kräftige Reglerfase","Fine screen marks","Feine Anzeigemarken"]])
