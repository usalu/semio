"""🧊 Axial duct fan with swept triangular vanes"""
from plant_studio import Plant
s=Plant("duct-fan","abs-plastic","motor-housing","🔌️appliances")
s.cut("""
crystal plate mount H|-.11 .11 -.11 .11 -.045 -.033 .01 .14|-.11 .11 -.11 .11 -.045 -.033 .016 .14|-.11 .11 -.11 .11 -.045 -.033 .022 .14|-.11 .11 -.11 .11 -.045 -.033 .031 .14
rim ring housing D|-.045 .045 .104 .089 16|-.045 .045 .104 .086 12|-.045 .045 .104 .081 8|-.045 .045 .104 .077 8
crystal rotor core C|-.024 .024 -.024 .024 -.049 .026 .007 .19|-.024 .024 -.024 .024 -.049 .026 .008 .19|-.024 .024 -.024 .024 -.049 .026 .01 .19|-.024 .024 -.024 .024 -.049 .026 .013 .19
facet rotor vane-top O|-.037 .017 -.015 .01 -.032 .034 -.068 .068 -.035 .085 .002 .052 .017 .013|-.037 .017 -.015 .01 -.032 .034 -.068 .068 -.035 .085 .002 .052 .017 .013|-.037 .017 -.015 .01 -.032 .034 -.068 .068 -.035 .085 .002 .052 .017 .013|-.037 .017 -.015 .01 -.032 .034 -.068 .068 -.035 .085 .002 .052 .017 .013
facet rotor vane-starboard L|-.037 .017 .012 .013 .044 .026 .085 .012 .075 -.023 .036 -.014 .014 -.01|-.037 .017 .012 .013 .044 .026 .085 .012 .075 -.023 .036 -.014 .014 -.01|-.037 .017 .012 .013 .044 .026 .085 .012 .075 -.023 .036 -.014 .014 -.01|-.037 .017 .012 .013 .044 .026 .085 .012 .075 -.023 .036 -.014 .014 -.01
facet rotor vane-lower C|-.037 .017 .008 -.014 .006 -.052 -.024 -.087 -.061 -.072 -.044 -.043 -.013 -.01|-.037 .017 .008 -.014 .006 -.052 -.024 -.087 -.061 -.072 -.044 -.043 -.013 -.01|-.037 .017 .008 -.014 .006 -.052 -.024 -.087 -.061 -.072 -.044 -.043 -.013 -.01|-.037 .017 .008 -.014 .006 -.052 -.024 -.087 -.061 -.072 -.044 -.043 -.013 -.01
""")
s.finish(["Axial duct fan with swept triangular vanes","Rohrventilator mit sichelförmigen Dreiecksflügeln","Square plate surrounds a circular intake and a forward hub","Quadratische Platte umgibt einen runden Einlass und eine vorstehende Nabe"],[["Sixteen intake sectors","Sechzehn Einlassfelder","Fasteners","Befestigungen"],["Twelve intake sectors","Zwölf Einlassfelder","Cable marks","Kabelmarken"],["Octagonal fan shroud","Achteckige Lüfterhaube","Mounting holes","Montagelöcher"],["Broadened fan hub","Verbreiterte Lüfternabe","Rim seams","Randfugen"]])
