"""🌿 A low faceted spine shell surrounds a pointed face and four short articulated paws."""
from plant_studio import Plant
s=Plant("hedgehog","belly-fur","spines", folder="🐕️animals")
s.cut("""
crystal trunk spine-shell V |-.059 .115 -.038 .059 -.078 .078 .029 .17|-.058 .116 -.038 .062 -.076 .076 .031 .19|-.048 .116 -.039 .057 -.073 .073 .032 .21|-.048 .119 -.041 .057 -.073 .073 .034 .24
crystal chest shoulder H |.070 .169 -.040 .054 -.073 .073 .030 .16|.068 .169 -.040 .054 -.073 .073 .032 .18|.065 .169 -.040 .052 -.070 .070 .033 .21|.061 .17 -.041 .052 -.070 .070 .035 .24
sail trunk quill-edge O |-.05 .05 -.065 .012 -.040 .026 -.048 .044 -.020 .036 -.021 .053 .004 .043 .003 .057 .035 .049 .046 .059 .066 .046 .10 .040 .087 .016|-.05 .05 -.064 .012 -.041 .027 -.047 .044 -.020 .037 -.021 .052 .004 .044 .003 .060 .035 .052 .046 .062 .067 .046 .101 .040 .088 .014|-.049 .049 -.048 .010 -.035 .024 -.041 .039 -.017 .034 -.017 .047 .007 .041 .007 .054 .035 .048 .048 .057 .068 .042 .103 .039 .09 .01|-.051 .051 -.048 .008 -.033 .022 -.040 .039 -.015 .033 -.014 .047 .009 .040 .009 .054 .035 .047 .049 .057 .070 .042 .105 .038 .092 .007
sail head face L@face-fur |-.026 .026 .145 -.016 .154 .009 .177 .011 .211 -.014 .226 -.025 .218 -.035 .175 -.030|-.027 .027 .143 -.017 .153 .010 .179 .012 .213 -.014 .226 -.025 .217 -.036 .173 -.031|-.029 .029 .14 -.018 .151 .011 .181 .013 .215 -.014 .226 -.025 .216 -.037 .170 -.032|-.031 .031 .136 -.020 .148 .013 .184 .015 .218 -.014 .226 -.025 .214 -.039 .166 -.034
sail head nose D@bare-skin |-.011 .011 .213 -.020 .225 -.022 .226 -.030 .218 -.035 .211 -.029|-.012 .012 .212 -.019 .225 -.021 .226 -.031 .217 -.036 .210 -.030|-.014 .014 .210 -.017 .225 -.020 .226 -.032 .216 -.037 .208 -.031|-.016 .016 .207 -.015 .225 -.018 .226 -.034 .214 -.039 .205 -.033
turn forearm-n fore-shin-n H |1 -.01 .013 .039 .007|1 -.012 .014 .04 .008|1 -.015 .016 .041 .009|1 -.019 .018 .042 .01
turn forearm-f fore-shin-f H |1 -.01 .013 .039 .007|1 -.012 .014 .04 .008|1 -.015 .016 .041 .009|1 -.019 .018 .042 .01
turn forepaw-n fore-paw-n L |1 -.007 .006 .029 .005|1 -.008 .0065 .03 .0055|1 -.01 .007 .031 .006|1 -.013 .008 .033 .006
turn forepaw-f fore-paw-f L |1 -.007 .006 .029 .005|1 -.008 .0065 .03 .0055|1 -.01 .007 .031 .006|1 -.013 .008 .033 .006
turn shank-n hind-shin-n H |1 -.010 .014 .045 .008|1 -.012 .015 .046 .009|1 -.015 .017 .047 .010|1 -.019 .019 .048 .011
turn shank-f hind-shin-f H |1 -.010 .014 .045 .008|1 -.012 .015 .046 .009|1 -.015 .017 .047 .010|1 -.019 .019 .048 .011
turn hindpaw-n rear-paw-n L |1 -.007 .007 .040 .005|1 -.008 .007 .041 .0055|1 -.010 .0075 .042 .006|1 -.013 .008 .044 .006
turn hindpaw-f rear-paw-f L |1 -.007 .007 .040 .005|1 -.008 .007 .041 .0055|1 -.010 .0075 .042 .006|1 -.013 .008 .044 .006
""")
s.finish(["A low faceted spine shell surrounds a pointed face and four short articulated paws.","Ein niedriger kantiger Stachelpanzer umgibt ein spitzes Gesicht und vier kurze gegliederte Pfoten.","The long nose projects beyond a broad oval back just above ground level.","Die lange Nase ragt vor einem breiten ovalen Rücken knapp über dem Boden hervor."],[["Serrated dorsal strip and small black nose.","Gezackter Rückenstreifen und kleine schwarze Nase.","Individual spines.","Einzelne Stacheln."],["Layered shoulders taper toward the face.","Gestufte Schultern verjüngen sich zum Gesicht.","Toe claws.","Zehenkrallen."],["A low volume with a clearly pointed snout.","Ein niedriges Volumen mit deutlich spitzer Schnauze.","Drawn views at this scale.","Gezeichnete Ansichten in diesem Maßstab."],["The dark nose leads the angular shell.","Die dunkle Nase führt den kantigen Panzer an.","Fine coat divisions.","Feine Fellteilungen."]])
