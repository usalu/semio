"""🔷 A guide dog with articulated plated limbs leads its handler through a luminous rigid harness."""
from panel_studies import Study
s=Study("person-with-guide-dog","denim-jacket")
materials={"dog-harness":"harness-leather","dog":"dog-short-fur","thigh":"denim-jeans","shank":"denim-jeans","foot":"leather-boot","toe":"leather-boot"}
s.fig.bone_mat={b["id"]:next((m for prefix,m in materials.items() if b["id"].startswith(prefix)),"denim-jacket") for b in s.fig.asset["rig"]["bones"]}
s.panels("""
box torso handler-jacket hull |-.192 -.149 .468 .141 .079 .193|-.193 -.15 .469 .142 .086 .194|-.194 -.151 .47 .143 .097 .195|-.195 -.152 .471 .144 .105 .196
side torso document-pocket hull-deep |-.274 -.174 -.186 -.08 -.153 -.12 .066 -.1 .09 -.049 .084 .106 .046 .139 -.139 .14 -.186 .091|-.274 -.174 -.188 -.076 -.149 -.12 .067 -.1 .092 -.048 .083 .107 .044 .14 -.135 .14 -.189 .088|-.274 -.174 -.19 -.072 -.145 -.119 .069 -.1 .095 -.046 .081 .11 .042 .141 -.132 .141 -.191 .085|-.274 -.174 -.192 -.069 -.14 -.119 .07 -.1 .098 -.043 .079 .112 .04 .142 -.129 .141 -.193 .082
tube pelvis waist hull-lift |1.48 -.078 .119 .02 .125 .122 .109|1.48 -.079 .12 .02 .125 .121 .11|1.49 -.079 .124 .121 .111|1.5 -.079 .124 .121 .111
bar neck collar hull-deep |-.036 .1 .052 .055|-.037 .1 .053 .056|-.038 .1 .053 .056|-
side head brow-shell hull-lift |-.088 .088 -.072 -.049 -.031 -.109 .111 -.109 .16 -.046 .151 .064 .091 .108 -.036 .106 -.072 .056|-.089 .089 -.073 -.046 -.027 -.11 .115 -.11 .161 -.043 .148 .07 .087 .108 -.034 .107 -.073 .056|-.089 .089 -.073 -.044 -.024 -.11 .119 -.11 .161 -.039 .146 .074 .083 .108 -.032 .107 -.073 .057|-.089 .089 -.073 -.04 -.02 -.111 .123 -.11 .161 -.036 .143 .079 .079 .109 -.03 .108 -.073 .059
side head navigation-visor cyan |-.091 .091 .001 -.112 .089 -.113 .103 -.085 .052 -.064 -.004 -.079|-.091 .091 -.004 -.112 .092 -.113 .11 -.08 .05 -.059 -.009 -.075|-.092 .092 -.009 -.113 .096 -.114 .117 -.075 .049 -.053 -.014 -.071|-
tube arm* sleeves* hull |.96 -.022 .059 .063 .063 .349 .043|.97 -.023 .06 .349 .043|.97 -.023 .061 .349 .044|.98 -.023 .061 .349 .045
box forearm* gloves* hull-lift |-.034 -.051 .24 .047 .029 .044|-.035 -.052 .24 .047 .034 .045|-.036 -.052 .24 .047 .038 .045|-.037 -.053 .24 .047 .04 .045
bar hand* palm* hull-deep |-.012 .158 .042 .04|-.013 .16 .043 .04|-.014 .161 .043 .041|-.014 .161 .044 .041
tube thigh* jeans* hull-deep |.86 .001 .098 .113 .1 .447 .062|.86 .001 .099 .447 .063|.87 0 .1 .447 .063|.88 0 .101 .447 .064
box shank* bootshaft* hull |-.033 -.063 .426 .066 .046 .055|-.034 -.063 .425 .067 .052 .056|-.035 -.063 .425 .067 .057 .057|-.035 -.063 .425 .067 .06 .057
floor foot* boot* hull-deep |-.05 .05 -.066 0 .152 0 .166 .028 .091 .073 .004 .098 -.061 .072|-.05 .05 -.067 0 .154 0 .167 .029 .087 .075 0 .098 -.062 .071|-.05 .05 -.067 0 .155 0 .168 .03 .083 .077 -.003 .098 -.062 .07|-.05 .05 -.068 0 .207 0 .218 .023 .137 .074 -.004 .098 -.062 .07
box toe* toe* hull-lift |-.006 0 .066 .047 .011 .048|-.007 0 .065 .048 .014 .048|-.008 0 .065 .049 .017 .049|-
side dog-thorax breastplate hull |-.122 .122 -.078 -.132 -.027 -.215 .197 -.218 .306 -.143 .314 -.041 .237 .071 .079 .077 -.077 .024|-.123 .123 -.079 -.128 -.023 -.216 .202 -.219 .308 -.138 .315 -.039 .234 .073 .075 .077 -.078 .022|-.124 .124 -.08 -.123 -.019 -.217 .206 -.22 .308 -.133 .315 -.036 .23 .075 .07 .078 -.079 .02|-.125 .125 -.081 -.119 -.015 -.219 .21 -.22 .31 -.128 .315 -.034 .226 .076 .066 .078 -.08 .018
box dog-lumbar flank hull-deep |-.156 -.202 .235 .051 .045 .102|-.157 -.202 .236 .051 .052 .103|-.158 -.203 .237 .051 .058 .104|-.158 -.203 .237 .051 .062 .105
box dog-neck dog-collar hull-lift |-.102 -.113 .252 .092 .039 .1|-.103 -.114 .252 .092 .045 .101|-.104 -.115 .253 .093 .05 .102|-.105 -.115 .253 .093 .054 .103
side dog-head muzzle hull |-.068 .068 -.029 -.025 .025 -.039 .099 -.037 .155 -.016 .245 -.013 .247 .026 .198 .042 .104 .071 .017 .068 -.028 .04|-.069 .069 -.03 -.024 .029 -.04 .106 -.038 .16 -.017 .247 -.014 .248 .027 .193 .044 .1 .071 .015 .069 -.029 .042|-.069 .069 -.03 -.024 .03 -.04 .108 -.039 .164 -.018 .251 -.015 .251 .028 .189 .047 .096 .071 .013 .07 -.029 .042|-.069 .069 -.03 -.031 .031 -.055 .11 -.052 .16 -.024 .236 -.019 .237 .03 .183 .049 .094 .071 .012 .07 -.029 .042
bar dog-tail-1 tail-root hull-deep |-.043 .14 .034 .035|-.044 .14 .034 .035|-|-
side dog-tail-2 tail hull-lift |-.029 .029 -.02 -.026 .083 -.027 .136 -.015 .134 .017 .082 .029 -.019 .024|-.029 .029 -.022 -.027 .087 -.028 .136 -.013 .131 .019 .08 .029 -.02 .024|-.034 .034 -.161 -.018 -.125 -.044 .087 -.037 .228 -.014 .222 .015 .083 .028 -.135 .018|-.037 .037 -.155 -.019 -.121 -.046 .089 -.039 .227 -.014 .221 .017 .079 .03 -.131 .019
bar dog-tail-3 tail-tip hull |-.017 .107 .02 .02|-.018 .106 .021 .021|-|-
bar dog-harness-handle handle cyan |0 .374 .009 .009|0 .375 .01 .01|0 .375 .011 .011|0 .375 .012 .012
bar dog-harness-handle handgrip hull-deep |.28 .375 .014 .013|.274 .375 .015 .014|-|-
box dog-thorax harness-saddle hull-lift |.017 -.218 .118 .079 .019 .129|.013 -.219 .12 .079 .026 .129|.011 -.219 .122 .08 .032 .129|.009 -.219 .124 .08 .037 .128
box dog-thorax beacon magenta |.043 .042 .09 .084 .008 .066|-|-|-
box dog-thigh-hn rear-thigh-hn hull |-.052 -.1 .231 .083 .043 .053|-.053 -.101 .232 .084 .047 .054|-.054 -.102 .233 .085 .051 .054|-.054 -.103 .233 .085 .055 .054
bar dog-shank-hn hock-hn hull-deep |-.038 .214 .039 .033|-.039 .215 .04 .034|-.04 .215 .04 .034|-.04 .215 .041 .034
bar dog-metatarsus-hn hind-ankle-hn hull-lift |-.021 .13 .02 .02|-.022 .131 .02 .021|-.022 .131 .021 .021|-.022 .131 .021 .021
box dog-humerus-fn shoulder-fn hull |-.026 -.079 .207 .033 .025 .032|-.027 -.08 .208 .033 .029 .033|-.028 -.081 .208 .033 .033 .033|-.028 -.081 .208 .033 .036 .034
bar dog-forearm-fn foreleg-fn hull-deep |-.041 .197 .036 .029|-.042 .198 .037 .03|-.042 .198 .038 .03|-.042 .198 .039 .031
bar dog-metacarpus-fn fore-ankle-fn hull-lift |-.017 .082 .025 .025|-.018 .083 .025 .026|-.018 .083 .026 .026|-.018 .083 .026 .026
box dog-paw-fn paw-fn hull |-.026 -.021 .071 .028 .013 .035|-.027 -.022 .072 .028 .016 .036|-.027 -.022 .072 .028 .019 .036|-.027 -.022 .072 .028 .02 .036
box dog-paw-hn paw-hn hull |-.026 -.023 .066 .024 .013 .031|-.027 -.024 .067 .025 .015 .032|-.027 -.024 .067 .025 .018 .032|-.027 -.024 .067 .025 .02 .032
box dog-ear-n ear-n hull-deep |-.009 -.034 .107 .034 .02 .014|-.01 -.035 .107 .035 .024 .015|-.01 -.035 .107 .035 .027 .015|-.01 -.035 .107 .035 .03 .015
box dog-thigh-hf rear-thigh-hf hull |-.052 -.1 .231 .083 .043 .053|-.053 -.101 .232 .084 .047 .054|-.054 -.102 .233 .085 .051 .054|-.054 -.103 .233 .085 .055 .054
bar dog-shank-hf hock-hf hull-deep |-.038 .214 .039 .033|-.039 .215 .04 .034|-.04 .215 .04 .034|-.04 .215 .041 .034
bar dog-metatarsus-hf hind-ankle-hf hull-lift |-.021 .13 .02 .02|-.022 .131 .02 .021|-.022 .131 .021 .021|-.022 .131 .021 .021
box dog-humerus-ff shoulder-ff hull |-.026 -.079 .207 .033 .025 .032|-.027 -.08 .208 .033 .029 .033|-.028 -.081 .208 .033 .033 .033|-.028 -.081 .208 .033 .036 .034
bar dog-forearm-ff foreleg-ff hull-deep |-.041 .197 .036 .029|-.042 .198 .037 .03|-.042 .198 .038 .03|-.042 .198 .039 .031
bar dog-metacarpus-ff fore-ankle-ff hull-lift |-.017 .082 .025 .025|-.018 .083 .025 .026|-.018 .083 .026 .026|-.018 .083 .026 .026
box dog-paw-ff paw-ff hull |-.026 -.021 .071 .028 .013 .035|-.027 -.022 .072 .028 .016 .036|-.027 -.022 .072 .028 .019 .036|-.027 -.022 .072 .028 .02 .036
box dog-paw-hf paw-hf hull |-.026 -.023 .066 .024 .013 .031|-.027 -.024 .067 .025 .015 .032|-.027 -.024 .067 .025 .018 .032|-.027 -.024 .067 .025 .02 .032
box dog-ear-f ear-f hull-deep |-.009 -.034 .107 .034 .02 .014|-.01 -.035 .107 .035 .024 .015|-.01 -.035 .107 .035 .027 .015|-.01 -.035 .107 .035 .03 .015
""")
s.write(["A guide dog with articulated plated limbs leads its handler through a luminous rigid harness.","Ein Führhund mit gegliederten Beinschalen führt seine Begleitperson an einem leuchtenden Führbügel."],["The dog's shoulder harness connects to the lowered hand, with muzzle and tail defining its direction of travel.","Der Führbügel verbindet die Hundeschulter mit der gesenkten Hand. Schnauze und Schwanz zeigen die Bewegungsrichtung."],[["The tail has three hinges and the saddle carries a beacon.","Der Schwanz besitzt drei Gelenke und der Sattel trägt ein Signallicht.","Fur and stitching.","Fell und Nähte."],["The handler's visor, muzzle, grip and three tail segments remain distinct.","Visier, Schnauze, Griff und drei Schwanzsegmente bleiben getrennt.","Beacon.","Signallicht."],["Flanks and paws retain their articulation under a single tail shell.","Flanken und Pfoten bleiben unter einer Schwanzschale gegliedert.","Tail hinges.","Schwanzgelenke."],["The long guide handle and separate paws identify the working pair.","Der lange Führbügel und getrennte Pfoten kennzeichnen das Gespann.","Visor and handgrip insert.","Visier und Griffeinsatz."]])
