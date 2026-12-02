"""🔷 A traveller carries a bright segmented white cane with a rolling tip and a side satchel."""
from panel_studies import Study
s=Study("person-with-white-cane","denim-jacket")
materials={"cane":"cane-alu-white","thigh":"denim-jeans","shank":"denim-jeans","foot":"leather-boot","toe":"leather-boot"}
s.fig.bone_mat={b["id"]:next((m for prefix,m in materials.items() if b["id"].startswith(prefix)),"denim-jacket") for b in s.fig.asset["rig"]["bones"]}
s.panels("""
side torso split-jacket hull |-.193 .193 -.19 -.079 -.141 -.144 .301 -.151 .47 -.075 .466 .066 .326 .143 -.126 .143 -.191 .08|-.194 .194 -.191 -.076 -.137 -.145 .306 -.151 .47 -.071 .463 .07 .321 .144 -.123 .144 -.192 .078|-.195 .195 -.193 -.074 -.132 -.146 .31 -.152 .471 -.067 .459 .074 .317 .145 -.12 .145 -.193 .077|-.196 .196 -.195 -.071 -.127 -.146 .314 -.152 .471 -.064 .455 .079 .314 .145 -.117 .145 -.194 .076
side torso satchel hull-deep |-.274 -.162 -.191 -.06 -.147 -.1 .058 -.092 .092 -.048 .09 .083 .044 .132 -.142 .14 -.191 .092|-.274 -.162 -.191 -.057 -.143 -.1 .058 -.093 .093 -.047 .09 .086 .042 .132 -.141 .14 -.192 .09|-.274 -.162 -.192 -.054 -.138 -.099 .06 -.094 .095 -.045 .089 .089 .04 .133 -.138 .141 -.193 .088|-.274 -.162 -.194 -.051 -.134 -.1 .061 -.095 .096 -.042 .088 .092 .039 .134 -.135 .142 -.194 .087
box pelvis hips hull-deep |-.078 -.103 .12 .126 .045 .184|-.078 -.103 .12 .127 .05 .185|-.079 -.103 .121 .127 .055 .185|-.079 -.103 .121 .127 .059 .186
bar neck collar hull-lift |-.036 .1 .054 .055|-.037 .1 .055 .055|-.038 .1 .056 .056|-
bar torso high-collar hull-lift |-|-|-|.433 .571 .056 .056
box head helmet hull |-.072 -.108 .16 .108 .051 .088|-.073 -.109 .161 .108 .056 .089|-.073 -.11 .161 .109 .063 .089|-.073 -.11 .161 .109 .069 .089
side head shades visor |-.09 .09 .011 -.113 .086 -.112 .101 -.089 .054 -.06 .008 -.071|-.09 .09 .006 -.113 .09 -.113 .107 -.087 .052 -.053 .003 -.067|-.091 .091 0 -.113 .094 -.113 .113 -.085 .052 -.047 -.002 -.063|-
bar arm* sleeves* hull |-.022 .348 .06 .056|-.023 .349 .06 .057|-.023 .349 .061 .057|-.023 .349 .061 .058
tube forearm* cuffs* hull-lift |.94 -.035 .05 .092 .052 .239 .034|.95 -.036 .051 .24 .034|.95 -.036 .052 .24 .035|.96 -.037 .052 .24 .036
box hand-r palm-r hull-deep |-.012 -.04 .161 .046 .027 .039|-.013 -.04 .161 .047 .029 .04|-.014 -.04 .161 .047 .032 .041|-.014 -.04 .161 .047 .034 .041
box hand-l palm-l hull-deep |-.012 -.035 .112 .037 .021 .028|-.013 -.036 .114 .037 .024 .029|-.014 -.037 .115 .038 .027 .03|-.014 -.04 .161 .047 .034 .041
box thigh* trousers* hull |0 -.102 .446 .091 .048 .086|0 -.104 .447 .091 .055 .087|0 -.106 .447 .092 .06 .087|0 -.107 .447 .093 .064 .088
bar shank* bootshaft* hull-deep |-.034 .425 .064 .056|-.034 .425 .065 .057|-.035 .425 .066 .057|-.035 .425 .066 .058
floor foot* boot* hull |-.05 .05 -.068 0 .153 0 .165 .026 .096 .076 .001 .098 -.061 .073|-.05 .05 -.068 0 .154 0 .166 .027 .09 .078 -.002 .098 -.062 .072|-.05 .05 -.069 0 .154 0 .166 .028 .085 .08 -.004 .098 -.062 .071|-.05 .05 -.069 0 .207 0 .218 .026 .142 .074 -.005 .098 -.063 .071
box toe* tip* hull-lift |-.007 0 .065 .048 .011 .048|-.008 0 .064 .048 .014 .048|-.008 0 .065 .049 .017 .049|-
bar cane shaft cyan |.073 1.197 .006 .006|.07 1.197 .006 .006|.066 1.201 .006 .006|.058 1.204 .007 .007
bar cane insulated-grip hull-deep |-.078 .081 .013 .012|-.078 .081 .013 .012|-.078 .078 .013 .013|-.078 .076 .014 .013
bar cane roller hull-lift |1.186 1.222 .013 .014|1.184 1.222 .014 .014|1.183 1.222 .015 .014|1.18 1.222 .015 .015
bar cane fold-lock magenta |.591 .623 .009 .009|.587 .627 .01 .01|-|-
bar cane upper-joint hull-deep |.309 .325 .008 .008|-|-|-
side torso bag-clasp cyan |-.276 -.271 -.068 -.013 -.044 -.029 -.019 -.005 -.042 .02 -.065 .012|-|-|-
""")
s.write(["A traveller carries a bright segmented white cane with a rolling tip and a side satchel.","Eine reisende Person führt einen hellen gegliederten Langstock mit Rollspitze und trägt eine seitliche Tasche."],["The long cane pivots at the lowered hand while a rigid bag projects from the opposite hip.","Der lange Stock dreht sich an der gesenkten Hand, eine feste Tasche steht an der gegenüberliegenden Hüfte vor."],[["Two folding couplings divide the illuminated shaft.","Zwei Faltgelenke gliedern den leuchtenden Schaft.","Textile stitching.","Stoffnähte."],["Grip, central coupling and roller remain distinct.","Griff, Mittelgelenk und Rolle bleiben getrennt.","Secondary coupling.","Zweites Gelenk."],["The light shaft separates grip from rolling tip.","Der Leuchtschaft trennt Griff und Rollspitze.","Fold locks.","Faltverschlüsse."],["A single luminous rod connects hand to ground.","Ein einzelner Leuchtstab verbindet Hand und Boden.","Eye shield and latch.","Augenschild und Verschluss."]])
