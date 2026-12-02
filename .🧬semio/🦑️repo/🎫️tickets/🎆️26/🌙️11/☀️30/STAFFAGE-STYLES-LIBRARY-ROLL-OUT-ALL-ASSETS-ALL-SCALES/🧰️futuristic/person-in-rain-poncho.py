"""☔ A rain shell with an overhanging gutter, rear vent and a floating storm visor."""
from panel_studies import Study
s=Study("person-in-rain-poncho","pvc-poncho")
s.fig.bone_mat={b["id"]:("rubber-boot" if b["id"].startswith(("foot","toe","shank")) else "wool-trouser" if b["id"].startswith(("thigh","pelvis")) else "pvc-poncho") for b in s.fig.asset["rig"]["bones"]}
s.sheet(50,"""
tube torso rain-bell hull 1.33 -.607 .254 -.55 .277 -.31 .253 .096 .205 .245 .183 .319 .095
box lumbar inner-lining hull-deep -.084 -.136 .205 .137 .048 .184
box pelvis suit-seat hull-deep -.102 -.11 .119 .114 .04 .163
tube neck cowl hull-deep 1.1 -.034 .06 .104 .065
side head storm-hood hull-lift -.126 .126 -.11 -.037 -.059 -.099 .077 -.102 .173 -.059 .183 .044 .116 .112 -.038 .114 -.109 .064
side head visor cyan -.128 .128 -.025 -.1 .098 -.106 .123 -.065 .055 -.043 -.014 -.061
tube arm* sleeve* hull 1.03 -.02 .068 .06 .074 .372 .046
tube forearm* glove-sleeve* hull-deep .98 -.036 .065 .206 .051 .252 .043
box hand* hand* hull -.01 -.043 .173 .048 .022 .039
tube thigh* shorts* hull-deep .91 .002 .099 .47 .072
tube shank* rain-boot* hull .89 -.03 .077 .086 .081 .445 .059
floor foot* boot* hull-deep -.051 .051 -.077 0 .153 0 .176 .033 .119 .087 .03 .113 -.064 .09
box toe* toe* hull -.003 0 .077 .062 .015 .052
tube torso drain-gutter hull-lift 1.34 -.597 .26 -.556 .276
side torso rear-vent magenta -.14 .14 -.44 .24 -.29 .22 -.274 .234 -.413 .255
side torso throat-panel hull-lift -.184 .184 .114 -.207 .224 -.192 .259 -.146 .148 -.148
side torso closure-light cyan -.187 .187 .122 -.209 .21 -.199 .219 -.183 .143 -.183
bar forearm* sleeve-lock* hull-lift .172 .207 .056 .05
""")
s.sheet(100,"""
tube torso storm-panel hull 1.33 -.61 .25 -.552 .275 -.11 .224 .238 .181 .321 .096
box lumbar lining hull-deep -.08 -.135 .2 .137 .055 .182
box pelvis seat hull-deep -.101 -.11 .119 .112 .045 .163
bar neck collar hull-deep -.028 .105 .064 .066
side head hood hull-lift -.126 .126 -.114 -.035 -.052 -.102 .091 -.104 .18 -.049 .181 .05 .106 .116 -.042 .11 -.113 .05
side head sensor cyan -.13 .13 -.024 -.1 .106 -.104 .126 -.064 .053 -.033 -.014 -.057
tube arm* upper* hull .99 -.02 .07 .375 .049
tube forearm* lower* hull-deep .98 -.035 .065 .252 .045
box hand* palm* hull -.009 -.041 .174 .047 .026 .039
tube thigh* leg* hull-deep .91 .002 .1 .472 .075
tube shank* gaiter* hull .89 -.03 .077 .443 .059
floor foot* boot* hull-deep -.052 .052 -.077 0 .157 0 .174 .032 .116 .092 .029 .114 -.064 .088
box toe* toe* hull -.004 0 .085 .06 .018 .052
tube torso gutter hull-lift 1.286 -.601 .258 -.551 .286
side torso vent magenta -.148 .148 -.438 .239 -.29 .219 -.271 .243 -.415 .265
""")
s.sheet(200,"""
tube torso canopy hull 1.33 -.604 .251 -.542 .277 .204 .188 .316 .092
box lumbar core hull-deep -.081 -.131 .198 .132 .063 .18
box pelvis lining hull-deep -.1 -.109 .118 .113 .049 .162
bar neck neck hull-deep -.029 .101 .065 .066
side head hood hull-lift -.126 .126 -.111 -.038 -.044 -.104 .094 -.105 .181 -.047 .18 .052 .1 .116 -.046 .108 -.114 .047
side head visor cyan -.13 .13 -.026 -.103 .105 -.107 .13 -.06 .049 -.026 -.022 -.054
box arm* sleeve* hull -.022 -.065 .369 .068 .04 .063
box forearm* glove* hull-deep -.031 -.059 .254 .052 .032 .049
box hand* palm* hull -.009 -.042 .175 .049 .03 .039
bar thigh* thigh* hull-deep .002 .471 .086 .081
tube shank* bootshaft* hull .89 -.029 .078 .441 .058
floor foot* boot* hull-deep -.053 .053 -.078 0 .155 0 .174 .033 .099 .089 .018 .115 -.066 .085
box toe* toe* hull -.004 0 .077 .059 .021 .052
""")
s.sheet(500,"""
tube torso rain-shell hull 1.34 -.606 .253 -.531 .276 .19 .188 .317 .095
box lumbar lining hull-deep -.08 -.131 .197 .131 .065 .18
box pelvis suit hull-deep -.1 -.108 .115 .113 .052 .162
side head storm-glyph hull -.125 .125 -.115 -.037 -.044 -.103 .096 -.105 .182 -.044 .173 .064 .08 .117 -.053 .104 -.113 .042
side head visor cyan -.13 .13 -.03 -.104 .111 -.107 .14 -.056 .047 -.018 -.028 -.052
bar arm* sleeve* hull -.019 .369 .068 .063
bar forearm* wrist* hull-deep -.03 .255 .058 .05
box hand-l hand-l hull -.011 -.042 .175 .049 .033 .04
bar thigh* thigh* hull-deep 0 .473 .088 .082
tube shank* greave* hull .89 -.028 .078 .443 .058
floor foot* boot* hull-deep -.053 .053 -.078 0 .218 0 .237 .022 .175 .071 .027 .111 -.068 .082
""")
s.write(("A storm poncho sheds water from the flared lower rim beneath a floating cyan visor.","Ein Sturmponcho leitet Wasser am ausgestellten Saum unter einem schwebenden cyanfarbenen Visier ab."),("The poncho flares widest below the hips; the rain boots are narrow below the bell.","Der Poncho ist unter den Hüften am breitesten, die Regenstiefel darunter sind schmal."),[("Separate gutter, rear vent and shoulder closure.","Separate Regenrinne, Rückenlüftung und Schulterverschluss.","Fabric folds.","Stofffalten."),("The gutter and vent remain visible on the rain shell.","Rinne und Lüftung bleiben auf der Regenhülle lesbar.","Closure seams.","Verschlussfugen."),("A continuous shell joins the hood and boots.","Eine durchgehende Hülle verbindet Kapuze und Stiefel.","Vent and rim inserts.","Lüftungs- und Saumeinsätze."),("One bright visor crowns the wide rain bell.","Ein helles Visier überragt die breite Regenglocke.","Fine hems and split toes.","Feine Säume und geteilte Zehen.")])
