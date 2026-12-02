"""🌿 Long dark primaries taper past the white gull body, opposite a short bright hooked bill."""
from plant_studio import Plant
s=Plant("herring-gull","plumage","wing-feathers", folder="🐕️animals")
s.cut("""
crystal trunk body L |-.156 .157 -.087 .044 -.054 .054 .043 .16|-.157 .159 -.087 .044 -.056 .056 .045 .18|-.158 .161 -.088 .045 -.055 .055 .047 .21|-.160 .164 -.089 .046 -.055 .055 .050 .24
sail neck-1 breast L |-.029 .029 .069 -.032 .105 .030 .155 .061 .191 .044 .18 .007 .13 -.024|-.030 .030 .066 -.034 .104 .032 .155 .063 .193 .044 .182 .006 .129 -.026|-.032 .032 .062 -.037 .103 .035 .155 .066 .195 .044 .185 .004 .127 -.029|-.034 .034 .057 -.041 .101 .039 .155 .070 .198 .044 .189 .001 .124 -.033
turn neck-2 upneck L |1 -.025 .025 .077 .021|1 -.028 .027 .080 .023|1 -.032 .030 .084 .025|1 -.037 .034 .089 .028
crystal head cap L |.158 .228 .056 .125 -.020 .020 .018 .16|.156 .230 .054 .125 -.021 .021 .020 .18|.153 .233 .051 .128 -.022 .022 .022 .21|.149 .237 .047 .129 -.024 .024 .025 .24
sail head beak C@bill-keratin |-.014 .014 .209 .085 .243 .083 .297 .057 .29 .041 .255 .055 .215 .060|-.015 .015 .206 .087 .244 .085 .297 .057 .289 .039 .255 .053 .213 .058|-.017 .017 .202 .09 .246 .088 .297 .057 .287 .036 .255 .050 .210 .055|-.019 .019 .197 .094 .249 .092 .297 .057 .284 .032 .255 .046 .206 .051
blade tail tail-fan H |-.026 .013 .07 .029 .174 .017 .011|-.030 .015 .07 .031 .176 .019 .012|-.036 .018 .07 .033 .179 .021 .014|-.044 .022 .07 .036 .183 .024 .017
turn humerus-n wing-arm-n H |.69 -.015 .022 .094 .032 .179 .018|.72 -.018 .024 .095 .034 .182 .020|.75 -.022 .026 .096 .032 .186 .022|.78 -.027 .029 .098 .031 .191 .025
turn humerus-f wing-arm-f H |.69 -.015 .022 .094 .032 .179 .018|.72 -.018 .024 .095 .034 .182 .020|.75 -.022 .026 .096 .032 .186 .022|.78 -.027 .029 .098 .031 .191 .025
turn forearm-n wing-bow-n V |.70 -.018 .021 .079 .037 .144 .018|.74 -.021 .023 .080 .036 .147 .020|.78 -.025 .025 .082 .029 .151 .022|.82 -.030 .027 .084 .028 .156 .024
turn forearm-f wing-bow-f V |.70 -.018 .021 .079 .037 .144 .018|.74 -.021 .023 .080 .036 .147 .020|.78 -.025 .025 .082 .029 .151 .022|.82 -.030 .027 .084 .028 .156 .024
blade p9-n long-primary-n V |-.015 .006 .12 .016 .291 .007 .009|-.018 .007 .12 .017 .291 .008 .010|-.022 .008 .12 .014 .291 .009 .011|-.027 .010 .12 .015 .291 .011 .012
blade p9-f long-primary-f V |-.015 .006 .12 .016 .291 .007 .009|-.018 .007 .12 .017 .291 .008 .010|-.022 .008 .12 .014 .291 .009 .011|-.027 .010 .12 .015 .291 .011 .012
blade p3-n inner-primary-n O |-.014 .007 .08 .016 .226 .006 .008|-.017 .008 .08 .018 .229 .007 .009|-.021 .009 .08 .013 .233 .008 .010|-.026 .011 .08 .013 .238 .010 .012
blade p3-f inner-primary-f O |-.014 .007 .08 .016 .226 .006 .008|-.017 .008 .08 .018 .229 .007 .009|-.021 .009 .08 .013 .233 .008 .010|-.026 .011 .08 .013 .238 .010 .012
turn shank-n leg-n H@scaled-skin |.85 -.014 .015 .112 .005|.88 -.017 .017 .115 .006|.92 -.021 .019 .119 .007|.96 -.026 .022 .124 .009
turn shank-f leg-f H@scaled-skin |.85 -.014 .015 .112 .005|.88 -.017 .017 .115 .006|.92 -.021 .019 .119 .007|.96 -.026 .022 .124 .009
turn tarsus-n ankle-n H@scaled-skin |1 -.01 .005 .071 .004|1 -.012 .006 .073 .0045|1 -.015 .007 .076 .005|1 -.019 .008 .080 .006
turn tarsus-f ankle-f H@scaled-skin |1 -.01 .005 .071 .004|1 -.012 .006 .073 .0045|1 -.015 .007 .076 .005|1 -.019 .008 .080 .006
blade foot-n web-n C@scaled-skin |-.005 .005 .037 .014 .055 .013 .004|-.007 .006 .038 .016 .056 .014 .005|-.010 .008 .039 .018 .058 .015 .006|-.014 .010 .040 .021 .060 .017 .007
blade foot-f web-f C@scaled-skin |-.005 .005 .037 .014 .055 .013 .004|-.007 .006 .038 .016 .056 .014 .005|-.010 .008 .039 .018 .058 .015 .006|-.014 .010 .040 .021 .060 .017 .007
""")
s.finish(["Long dark primaries taper past the white gull body, opposite a short bright hooked bill.","Lange dunkle Handschwingen ragen hinter dem hellen Möwenrumpf hervor, gegenüber einem kurzen hellen Hakenschnabel.","The folded wings extend almost a body length behind the upright head and neck.","Die gefalteten Flügel ragen fast eine Rumpflänge hinter Kopf und aufrechtem Hals hinaus."],[["Two primary tiers and webbed feet.","Zwei Schwungfederlagen und Schwimmfüße.","Individual feather barbs.","Einzelne Federäste."],["A short hooked bill marks the head.","Ein kurzer Hakenschnabel zeichnet den Kopf.","Tail feather seams.","Schwanzfedernähte."],["Dark wings enclose the lighter body.","Dunkle Flügel umschließen den helleren Rumpf.","Small markings.","Kleine Zeichnungen."],["Folded wings and bright bill remain legible in volume.","Gefaltete Flügel und heller Schnabel bleiben im Volumen erkennbar.","Drawn views at this scale.","Gezeichnete Ansichten in diesem Maßstab."]])
