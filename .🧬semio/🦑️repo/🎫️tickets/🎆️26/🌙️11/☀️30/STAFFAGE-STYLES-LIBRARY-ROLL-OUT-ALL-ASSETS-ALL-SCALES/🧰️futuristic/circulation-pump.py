"""🧊 Twin-port circulation pump with a terminal cap"""
from plant_studio import Plant
s=Plant("circulation-pump","cast-iron","aluminium","🔌️appliances")
s.cut("""
crystal housing volute H|-.052 .054 .002 .095 .009 .067 .019 .21|-.052 .054 .002 .095 .009 .067 .022 .21|-.052 .054 .002 .095 .009 .067 .024 .21|-.052 .054 .002 .095 .009 .067 .028 .21
crystal housing inlet L|-.11 -.042 .023 .078 .012 .064 .009 .18|-.11 -.042 .023 .078 .012 .064 .011 .18|-.11 -.042 .023 .078 .012 .064 .013 .18|-.11 -.042 .023 .078 .012 .064 .016 .18
crystal housing outlet D|.043 .11 .021 .081 .011 .064 .009 .19|.043 .11 .021 .081 .011 .064 .011 .19|.043 .11 .021 .081 .011 .064 .013 .19|.043 .11 .021 .081 .011 .064 .015 .19
sail motor motor-cap D|-.067 .013 -.041 .031 -.021 .009 .02 .012 .041 .032 .042 .068 .018 .093 -.018 .09 -.042 .069|-.067 .013 -.041 .031 -.021 .009 .02 .012 .041 .032 .042 .068 .018 .093 -.018 .09 -.042 .069|-.067 .013 -.041 .031 -.021 .009 .02 .012 .041 .032 .042 .068 .018 .093 -.018 .09 -.042 .069|-.067 .013 -.041 .031 -.021 .009 .02 .012 .041 .032 .042 .068 .018 .093 -.018 .09 -.042 .069
rim rotor impeller C|-.064 .034 .031 .014 12|-.064 .034 .031 .013 12|-.064 .034 .031 .012 8|-.064 .034 .031 .011 8
crystal terminal controller L@polyamide|-.046 .031 .079 .126 -.062 .006 .009 .17|-.046 .031 .079 .126 -.062 .006 .011 .17|-.046 .031 .079 .126 -.062 .006 .013 .17|-.046 .031 .079 .126 -.062 .006 .015 .17
crystal terminal readout O@window-glass|-.033 .017 .115 .125 -.064 -.060 .003 .2|-.033 .017 .115 .125 -.064 -.060 .003 .2|-.033 .017 .115 .125 -.064 -.060 .003 .2|-.033 .017 .115 .125 -.064 -.060 .003 .2
""")
s.finish(["Twin-port circulation pump with a terminal cap","Zweistutzen-Umwälzpumpe mit Klemmenhaube","Horizontal inlet and outlet bracket a projecting motor","Waagerechte Stutzen rahmen einen vorstehenden Motor ein"],[["Eight sided motor end","Achtseitiger Motordeckel","Terminal screws","Klemmenschrauben"],["Inset controller window","Eingesetztes Anzeigefenster","Wire glands","Kabelverschraubungen"],["Wide terminal face","Breite Klemmenfront","Gasket grooves","Dichtungsnuten"],["Octagonal impeller","Achteckiges Laufrad","Casting marks","Gussmarken"]])
