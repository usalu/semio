"""🔷 A traveller holds a cyan camera slate at arm’s length and carries a clipped rear pod."""
from panel_studies import Study
s=Study("person-taking-selfie","fleece-sweatshirt")
materials={"phone":"phone-glass-metal","daypack":"pack-nylon","thigh":"denim","shank":"denim","foot":"canvas-sneaker","toe":"canvas-sneaker"}
s.fig.bone_mat={b["id"]:next((m for prefix,m in materials.items() if b["id"].startswith(prefix)),"fleece-sweatshirt") for b in s.fig.asset["rig"]["bones"]}
s.panels("""
side torso travel-tunic hull |-.187 .187 -.133 -.086 -.081 -.153 .327 -.145 .486 -.053 .479 .072 .351 .137 -.072 .14 -.132 .079|-.188 .188 -.133 -.082 -.079 -.151 .329 -.146 .485 -.052 .477 .074 .348 .138 -.071 .14 -.131 .078|-.188 .188 -.133 -.079 -.075 -.15 .333 -.145 .481 -.048 .474 .077 .345 .139 -.07 .14 -.131 .076|-.189 .189 -.133 -.077 -.073 -.148 .336 -.144 .478 -.045 .469 .08 .344 .137 -.069 .137 -.132 .073
box pelvis hips hull-deep |-.105 -.1 .122 .118 .04 .166|-.105 -.099 .116 .119 .044 .166|-.104 -.1 .113 .119 .048 .167|-.103 -.1 .109 .12 .05 .167
tube neck flex-scarf hull-lift |1.04 -.057 .064 .036 .068 .122 .055|1.04 -.059 .066 .122 .056|1.03 -.06 .066 .123 .057|1.03 -.061 .066 .123 .058
box head crown hull |-.072 -.104 .161 .103 .055 .087|-.071 -.104 .163 .104 .061 .088|-.071 -.104 .164 .105 .067 .088|-.071 -.104 .164 .105 .07 .088
side head eye-guard hull-lift |-.089 .089 .013 -.104 .081 -.105 .097 -.086 .043 -.061 .007 -.077|-.09 .09 .009 -.104 .085 -.106 .103 -.082 .039 -.058 .003 -.074|-|-
box arm* sleeve* hull |-.035 -.063 .338 .056 .041 .056|-.036 -.064 .338 .055 .047 .057|-.037 -.066 .338 .055 .052 .057|-.038 -.066 .338 .055 .057 .058
tube forearm* forearm* hull-lift |.93 -.027 .049 .084 .05 .248 .034|.94 -.027 .05 .249 .035|.95 -.027 .05 .249 .036|.96 -.026 .05 .249 .037
box hand-l hand-l hull-lift |-.012 -.041 .17 .054 .023 .027|-.012 -.042 .167 .055 .027 .027|-.012 -.043 .166 .056 .029 .026|-.013 -.043 .165 .057 .032 .026
side hand-r camera-grip hull-deep |-.019 .037 -.015 -.033 .028 -.046 .133 -.028 .178 .006 .165 .041 .058 .045 .003 .033|-.019 .035 -.015 -.03 .029 -.041 .131 -.027 .171 .006 .157 .043 .057 .046 .003 .033|-.019 .021 -.014 -.029 .031 -.038 .128 -.025 .169 .007 .154 .041 .055 .044 .002 .032|-.026 .026 -.012 -.032 .032 -.044 .124 -.026 .165 .011 .148 .051 .053 .056 .001 .033
box thigh* trousers* hull-deep |-.067 -.1 .454 .085 .052 .082|-.068 -.101 .453 .085 .058 .083|-.068 -.102 .453 .086 .062 .084|-.069 -.103 .453 .086 .067 .084
bar shank* shin* hull |-.037 .382 .068 .055|-.037 .382 .069 .055|-.038 .382 .07 .056|-.038 .382 .071 .056
floor foot* trainers* hull-deep |-.05 .05 -.068 0 .153 0 .164 .025 .103 .069 .003 .091 -.06 .067|-.05 .05 -.067 0 .154 0 .165 .026 .1 .071 .001 .091 -.061 .066|-.05 .05 -.067 0 .155 0 .165 .027 .096 .073 0 .091 -.061 .065|-.05 .05 -.067 0 .155 0 .166 .028 .094 .074 -.002 .091 -.061 .064
box toe* toecap* hull-lift |-.006 0 .054 .053 .012 .05|-.006 0 .054 .053 .014 .05|-.007 0 .055 .054 .016 .05|-.007 0 .055 .055 .018 .05
side daypack rear-pod hull-deep |-.13 .13 0 .019 .025 .001 .235 0 .29 .036 .281 .098 .239 .12 .036 .119 .004 .089|-.13 .13 0 .021 .03 .001 .234 0 .29 .039 .281 .096 .235 .12 .038 .119 .004 .087|-.13 .13 0 .024 .034 .001 .231 0 .29 .042 .279 .093 .231 .12 .041 .119 .003 .084|-.13 .13 0 .026 .037 .001 .229 0 .29 .044 .277 .091 .229 .12 .043 .119 .003 .082
box phone slate hull-deep |0 -.036 .147 .036 .005 .004|0 -.036 .147 .036 .007 .005|0 -.036 .147 .036 .009 .006|-
side phone screen cyan |.004 .006 .009 -.03 .132 -.03 .139 -.023 .139 .026 .132 .031 .009 .029|.005 .007 .007 -.031 .131 -.031 .141 -.022 .14 .028 .13 .032 .007 .029|.006 .009 .005 -.032 .131 -.032 .142 -.021 .14 .029 .13 .033 .005 .029|-
side hand-r wrist-display cyan |-|-|-|.025 .03 .068 -.037 .111 -.039 .165 .012 .149 .045 .106 .047
bar phone camera magenta |.131 .143 .007 .007|-|-|-
box daypack top-lock hull-lift |.184 .102 .239 .125 .007 .084|.18 .102 .245 .125 .009 .087|-|-
""")
s.write(["A traveller holds a cyan camera slate at arm’s length and carries a clipped rear pod.","Eine reisende Person hält eine cyanfarbene Kameraplatte am ausgestreckten Arm und trägt eine Rückenkapsel mit Verschluss."],["The raised handset and compact daypack sit on opposite sides of the torso.","Das erhobene Mobilgerät und der kleine Tagesrucksack liegen auf gegenüberliegenden Seiten des Rumpfs."],[["The slate has a luminous face and separate camera.","Die Platte besitzt ein Leuchtfeld und eine separate Kamera.","Pack textile.","Rucksackgewebe."],["The screen, frame and pack latch remain legible.","Bildschirm, Rahmen und Kapselverschluss bleiben lesbar.","Separate camera.","Separate Kamera."],["A single luminous face occupies the slate.","Ein einzelnes Leuchtfeld füllt die Platte.","Pack latch.","Kapselverschluss."],["The handset is condensed into a luminous display on the raised grip.","Das Mobilgerät erscheint als Leuchtfläche an der erhobenen Hand.","Separate phone frame.","Separater Geräterahmen."]])
