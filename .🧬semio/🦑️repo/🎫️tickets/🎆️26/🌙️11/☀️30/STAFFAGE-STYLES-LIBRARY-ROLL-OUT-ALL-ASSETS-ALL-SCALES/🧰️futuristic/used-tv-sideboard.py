"""🪑 Two flip-down doors flank a central drawer and open electronics bay."""
from plant_studio import Plant
s=Plant("used-tv-sideboard","chipboard-white-foil","aluminium-handle","🛋️furniture")
s.cut("""
crystal carcass plinth D@pp-feet|.025 .365 0 .047 -.853 .853 .016 .14|.025 .365 0 .052 -.853 .853 .021 .17|.025 .365 0 .06 -.853 .853 .027 .20|.025 .365 0 .07 -.853 .853 .035 .23
crystal carcass top L|0 .4 .426 .45 -.9 .9 .009 .13|0 .4 .421 .45 -.9 .9 .012 .16|0 .4 .414 .45 -.9 .9 .016 .19|0 .4 .405 .45 -.9 .9 .021 .23
crystal carcass bottom H|0 .4 .032 .061 -.9 .9 .009 .13|0 .4 .032 .066 -.9 .9 .012 .16|0 .4 .032 .074 -.9 .9 .016 .19|0 .4 .032 .085 -.9 .9 .021 .23
crystal carcass right H|0 .4 .042 .436 -.9 -.874 .009 .13|0 .4 .042 .436 -.9 -.87 .012 .16|0 .4 .042 .436 -.9 -.864 .016 .19|0 .4 .042 .436 -.9 -.856 .020 .23
crystal carcass left H|0 .4 .042 .436 .874 .90 .009 .13|0 .4 .042 .436 .87 .90 .012 .16|0 .4 .042 .436 .864 .90 .016 .19|0 .4 .042 .436 .856 .90 .020 .23
crystal carcass bay-r H|0 .4 .042 .436 -.312 -.288 .008 .13|0 .4 .042 .436 -.312 -.285 .011 .16|0 .4 .042 .436 -.312 -.28 .014 .19|0 .4 .042 .436 -.312 -.272 .018 .23
crystal carcass bay-l H|0 .4 .042 .436 .288 .312 .008 .13|0 .4 .042 .436 .285 .312 .011 .16|0 .4 .042 .436 .28 .312 .014 .19|0 .4 .042 .436 .272 .312 .018 .23
crystal flap-l door-left O@chipboard-yellowed-foil|.38 .4 .041 .433 .299 .897 .008 .13|.376 .4 .041 .433 .299 .897 .010 .16|.37 .4 .041 .433 .299 .897 .014 .19|.36 .4 .041 .433 .299 .897 .018 .23
crystal flap-r door-right H|.38 .4 .041 .433 -.897 -.299 .008 .13|.376 .4 .041 .433 -.897 -.299 .010 .16|.37 .4 .041 .433 -.897 -.299 .014 .19|.36 .4 .041 .433 -.897 -.299 .018 .23
crystal drawer drawer H|.03 .402 .042 .184 -.297 .298 .021 .14|.03 .402 .042 .184 -.297 .298 .026 .17|.03 .402 .042 .184 -.297 .298 .032 .20|.03 .402 .042 .184 -.297 .298 .039 .23
crystal drawer pull C|.396 .428 .091 .135 -.09 .09 .008 .14|.392 .425 .087 .135 -.10 .10 .011 .17|.385 .425 .081 .135 -.117 .117 .014 .20|.376 .425 .074 .135 -.139 .139 .018 .23
""")
s.finish(["Two flip-down doors flank a central drawer and open electronics bay.","Zwei Klapptüren flankieren eine mittlere Schublade und ein offenes Gerätefach.","The low horizontal case extends across three bays on a recessed plinth.","Der niedrige waagerechte Korpus überspannt drei Fächer auf einem zurückgesetzten Sockel."],[["Separate flaps and central drawer","Getrennte Klappen und Mittelschub","Packing label","Packzettel"],["Open electronics shelf","Offenes Gerätefach","Runner tracks","Auszugsschienen"],["Three long horizontal bays","Drei waagerechte Fächer","Foil stains","Folienflecken"],["Low case and central light","Flacher Korpus und mittiges Licht","Small hardware","Kleine Beschläge"]])
