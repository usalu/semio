"""🔷 A signer wears luminous gesture gloves with hinged finger contacts."""
from panel_studies import Study
s=Study("person-signing","fleece-sweatshirt")
materials={"thigh":"denim","shank":"denim","foot":"canvas-sneaker","toe":"canvas-sneaker"}
s.fig.bone_mat={b["id"]:next((m for prefix,m in materials.items() if b["id"].startswith(prefix)),"fleece-sweatshirt") for b in s.fig.asset["rig"]["bones"]}
s.panels("""
box torso signal-jacket hull |-.264 -.148 .298 .126 .082 .19|-.264 -.146 .296 .126 .092 .19|-.265 -.147 .297 .127 .104 .191|-.265 -.146 .298 .127 .115 .19
bar pelvis waist hull-deep |-.1 .087 .116 .165|-.102 .088 .116 .166|-.103 .087 .116 .166|-.102 .088 .117 .167
bar neck collar hull-deep |-.04 .114 .057 .058|-.04 .115 .057 .059|-.041 .115 .059 .059|-.041 .116 .059 .06
side head mask hull-lift |-.079 .079 -.072 -.05 -.02 -.101 .109 -.098 .155 -.043 .149 .06 .098 .096 -.034 .094 -.075 .041|-.08 .08 -.074 -.046 -.017 -.1 .113 -.1 .155 -.04 .147 .063 .096 .095 -.032 .095 -.074 .043|-.08 .08 -.075 -.044 -.013 -.1 .111 -.099 .156 -.037 .147 .066 .09 .096 -.031 .096 -.075 .046|-.08 .08 -.074 -.04 -.01 -.1 .116 -.1 .155 -.03 .143 .067 .086 .096 -.029 .095 -.075 .047
side head brow cyan |-.08 .08 .016 -.102 .069 -.104 .082 -.084 .046 -.067 .021 -.073|-.081 .081 .011 -.102 .075 -.103 .086 -.081 .043 -.063 .017 -.07|-.081 .081 .007 -.102 .082 -.104 .094 -.08 .043 -.058 .011 -.067|-
box arm* sleeve* hull |-.026 -.05 .342 .052 .037 .053|-.027 -.05 .342 .052 .045 .054|-.028 -.051 .343 .052 .049 .054|-.029 -.051 .343 .052 .05 .054
tube forearm* undersleeve* hull-deep |.95 -.024 .048 .076 .048 .25 .033|.95 -.025 .049 .25 .033|.96 -.026 .048 .252 .034|.97 -.026 .048 .251 .035
side hand* glove* cyan |-.021 .021 -.01 -.034 .017 -.044 .084 -.036 .1 -.01 .094 .038 .012 .043|-.022 .022 -.009 -.033 .018 -.044 .088 -.037 .104 -.012 .095 .039 .014 .044|-.025 .025 -.009 -.032 .021 -.043 .157 -.037 .18 -.009 .153 .042 .014 .043|-.027 .027 -.01 -.03 .023 -.043 .153 -.038 .18 -.005 .15 .044 .012 .043
box thigh* trousers* hull |-.028 -.091 .439 .09 .044 .08|-.028 -.092 .44 .089 .05 .081|-.029 -.09 .44 .09 .059 .082|-.029 -.091 .44 .09 .066 .083
side shank* calf* hull-deep |-.053 .053 -.024 -.052 .087 -.078 .248 -.063 .428 -.037 .423 .04 .13 .058 .006 .052|-.054 .054 -.024 -.051 .094 -.077 .427 -.038 .424 .041 .126 .057 .005 .053|-.055 .055 -.026 -.048 .102 -.077 .429 -.039 .422 .042 .123 .058 .003 .053|-.056 .056 -.026 -.044 .108 -.078 .428 -.04 .421 .044 .12 .058 .002 .054
floor foot* trainers* hull |-.046 .046 -.065 0 .153 0 .16 .021 .111 .064 .014 .087 -.054 .072|-.046 .046 -.065 0 .154 0 .161 .022 .108 .065 .008 .088 -.054 .071|-.047 .047 -.066 0 .156 0 .162 .025 .102 .067 .005 .088 -.054 .07|-.044 .044 -.066 0 .202 0 .213 .022 .125 .067 .009 .089 -.054 .069
box toe* toecap* hull-lift |-.005 0 .06 .045 .009 .043|-.005 0 .061 .045 .011 .043|-.005 0 .062 .045 .013 .044|-
side torso gesture-recorder hull-deep |-.192 .192 .116 -.143 .173 -.149 .211 -.127 .198 -.092 .13 -.095|-.192 .192 .107 -.142 .178 -.148 .218 -.122 .19 -.085 .121 -.089|-|-
bar forearm* haptic-band* magenta |.173 .215 .043 .042|.176 .22 .044 .042|-|-
bar thumb-metacarpal* thumb-base* hull-deep |-.009 .044 .01 .01|-.008 .046 .011 .011|-|-
bar thumb-proximal* thumb-coupling* hull-lift |-.008 .042 .009 .01|-.008 .043 .01 .01|-|-
bar thumb-distal* thumb-sensor* cyan |-.006 .031 .009 .008|-.006 .031 .01 .009|-|-
bar index-proximal* index-link* hull-lift |-.007 .044 .008 .009|-.007 .046 .009 .009|-|-
bar index-middle* index-joint* hull-deep |-.006 .029 .007 .008|-.006 .03 .008 .008|-|-
bar index-distal* index-contact* cyan |-.005 .022 .006 .007|-.006 .023 .007 .008|-|-
bar middle-proximal* middle-link* hull-lift |-.008 .047 .009 .009|-.007 .048 .01 .009|-|-
bar middle-middle* middle-joint* hull-deep |-.006 .033 .007 .008|-.006 .034 .008 .009|-|-
bar middle-distal* middle-contact* cyan |-.005 .023 .007 .007|-.006 .024 .008 .007|-|-
bar ring-proximal* ring-link* hull-lift |-.007 .044 .008 .009|-.007 .045 .009 .009|-|-
bar ring-middle* ring-joint* hull-deep |-.006 .03 .007 .008|-.006 .031 .008 .008|-|-
bar ring-distal* ring-contact* cyan |-.005 .021 .006 .007|-.005 .021 .007 .007|-|-
bar little-proximal* little-link* hull-lift |-.006 .036 .007 .007|-.006 .037 .007 .008|-|-
bar little-middle* little-joint* hull-deep |-.005 .023 .006 .007|-.005 .024 .007 .007|-|-
bar little-distal* little-contact* cyan |-.004 .019 .005 .006|-.005 .019 .006 .006|-|-
""")
s.write(["A signer wears luminous gesture gloves with hinged finger contacts.","Eine gebärdende Person trägt leuchtende Gestenhandschuhe mit beweglichen Fingerkontakten."],["The upright chest leaves room for both hands to articulate in front of the face.","Vor dem aufrechten Oberkörper können beide Hände bis auf Gesichtshöhe gebärden."],[["Each digit has hinged contacts and a wrist transmitter.","Jeder Finger besitzt bewegliche Kontakte und am Handgelenk sitzt ein Sender.","Fabric stitching.","Stoffnähte."],["Shorter link assemblies keep the signing phrase articulated.","Kurze Glieder lassen die Gebärden beweglich.","Knuckle markings.","Knöchelmarkierungen."],["Cyan palm plates carry the gesture.","Cyanfarbene Handplatten zeichnen die Gebärde.","Individual finger links.","Einzelne Fingerglieder."],["The two signal gloves frame the upper body.","Die beiden Signalhandschuhe rahmen den Oberkörper.","Wrist electronics.","Handgelenkelektronik."]])
