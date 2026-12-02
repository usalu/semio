"""🌿 A faceted drake carries a jade head, a spoon bill and two paddle feet."""
from plant_studio import Plant
s=Plant("mallard-duck","plumage","wing-feathers", folder="🐕️animals")
s.cut("""
crystal trunk hull L |-.148 .180 -.087 .039 -.062 .062 .041 .17|-.15 .181 -.089 .041 -.064 .064 .043 .19|-.154 .184 -.089 .042 -.065 .065 .047 .21|-.157 .187 -.091 .045 -.069 .069 .052 .23
blade tail curl H |-.015 .023 .043 .033 .082 .008 .010|-.019 .026 .045 .036 .083 .009 .011|-.022 .031 .048 .039 .083 .011 .012|-.027 .035 .052 .042 .082 .013 .014
turn neck-1 breast H |.93 -.026 .052 .073 .029|.95 -.029 .054 .075 .030|.97 -.033 .056 .077 .032|1 -.038 .058 .082 .034
turn neck-2 collar C@plumage |.96 -.013 .028 .057 .024|.97 -.016 .030 .060 .026|.98 -.020 .032 .063 .028|1 -.025 .034 .068 .030
turn neck-3 jade H |.97 -.012 .024 .060 .031|.98 -.015 .025 .063 .032|.99 -.019 .027 .066 .033|1 -.024 .029 .070 .034
turn head crown L |.94 -.031 .017 -.011 .034 .015 .032 .040 .015|.95 -.033 .019 -.011 .034 .017 .032 .042 .017|.97 -.035 .021 -.012 .035 .017 .033 .044 .019|1 -.039 .022 -.013 .036 .018 .034 .046 .021
blade head bill O@bill-keratin |.027 .012 .078 .020 .105 .012 .006|.026 .013 .080 .021 .105 .013 .007|.023 .015 .082 .022 .106 .014 .008|.021 .017 .083 .024 .105 .016 .010
turn humerus-n cover-n H |.44 -.014 .020 .047 .032 .104 .018|.45 -.017 .022 .048 .033 .106 .019|.46 -.019 .024 .051 .034 .108 .021|.48 -.023 .026 .054 .036 .111 .022
turn humerus-f cover-f H |.44 -.014 .020 .047 .032 .104 .018|.45 -.017 .022 .048 .033 .106 .019|.46 -.019 .024 .051 .034 .108 .021|.48 -.023 .026 .054 .036 .111 .022
turn forearm-n speculum-n M |.31 -.015 .023 .044 .025 .086 .014|.33 -.017 .024 .046 .026 .087 .016|.34 -.021 .026 .048 .027 .089 .018|.36 -.024 .029 .050 .028 .092 .021
turn forearm-f speculum-f M |.31 -.015 .023 .044 .025 .086 .014|.33 -.017 .024 .046 .026 .087 .016|.34 -.021 .026 .048 .027 .089 .018|.36 -.024 .029 .050 .028 .092 .021
turn hand-n pinion-n O |.41 -.014 .016 .063 .026 .173 .006|.42 -.017 .018 .065 .026 .177 .007|.43 -.020 .021 .069 .027 .18 .009|.44 -.024 .024 .073 .028 .184 .011
turn hand-f pinion-f O |.41 -.014 .016 .063 .026 .173 .006|.42 -.017 .018 .065 .026 .177 .007|.43 -.020 .021 .069 .027 .18 .009|.44 -.024 .024 .073 .028 .184 .011
turn shank-n leg-n H |.89 -.009 .012 .091 .006|.9 -.011 .013 .093 .007|.94 -.014 .014 .096 .008|.98 -.017 .016 .099 .009
turn shank-f leg-f H |.89 -.009 .012 .091 .006|.9 -.011 .013 .093 .007|.94 -.014 .014 .096 .008|.98 -.017 .016 .099 .009
turn tarsus-n ankle-n M@scaled-skin |.91 -.008 .006 .049 .004|.93 -.010 .007 .051 .005|.96 -.013 .008 .053 .006|1 -.017 .009 .056 .007
turn tarsus-f ankle-f M@scaled-skin |.91 -.008 .006 .049 .004|.93 -.010 .007 .051 .005|.96 -.013 .008 .053 .006|1 -.017 .009 .056 .007
blade foot-n web-n V@scaled-skin |-.010 .008 .039 .020 .061 .014 .005|-.012 .009 .040 .021 .063 .015 .006|-.015 .011 .043 .022 .065 .016 .007|-.018 .013 .046 .023 .068 .017 .008
blade foot-f web-f V@scaled-skin |-.010 .008 .039 .020 .061 .014 .005|-.012 .009 .040 .021 .063 .015 .006|-.015 .011 .043 .022 .065 .016 .007|-.018 .013 .046 .023 .068 .017 .008
""")
s.finish(["A faceted drake carries a jade head, a spoon bill and two paddle feet.","Ein facettierter Erpel trägt einen jadefarbenen Kopf, einen Löffelschnabel und zwei Schwimmfüße.","A floating hull extends behind the raised neck and broad bill.","Ein schwimmender Rumpf erstreckt sich hinter dem aufgerichteten Hals und breiten Schnabel."],[["Cut wing panels and a curled tail","Geschnittene Flügelfelder und gekräuselter Schwanz","Barbules","Federstrahlen"],["Broad speculum with collar","Breiter Spiegel mit Halsring","Individual toe joints","Einzelne Zehengelenke"],["Folded pinions over the hull","Gefaltete Schwingen über dem Rumpf","Facial plumage","Gesichtsbefiederung"],["Large bill and webbed feet","Großer Schnabel und Schwimmfüße","Flight feather divisions","Schwungfederteilungen"]])
