"""🔷 A bright forearm brace rests inside a dark cradle suspended from a diagonal shoulder strap."""
from panel_studies import Study
s=Study("person-with-arm-sling","wool-coat")
materials={"forearm-r":"fibreglass-cast","thigh":"wool-trouser","shank":"wool-trouser","foot":"leather-shoe","toe":"leather-shoe"}
s.fig.bone_mat={b["id"]:next((m for prefix,m in materials.items() if b["id"].startswith(prefix)),"wool-coat") for b in s.fig.asset["rig"]["bones"]}
s.panels("""
side pelvis lower-coat hull |-.169 .169 -.402 -.111 -.358 -.145 .07 -.144 .123 -.081 .119 .096 .072 .143 -.341 .146 -.4 .116|-.169 .169 -.403 -.106 -.351 -.145 .068 -.144 .122 -.078 .12 .098 .071 .145 -.337 .146 -.402 .113|-.169 .169 -.403 -.102 -.346 -.145 .065 -.144 .121 -.075 .119 .1 .069 .145 -.332 .146 -.402 .11|-.168 .168 -.403 -.1 -.34 -.146 .061 -.144 .12 -.072 .118 .102 .066 .146 -.33 .146 -.402 .109
box lumbar inner-coat hull-deep |-.084 -.136 .204 .138 .06 .19|-|-|-
box torso coat-lining hull-deep |-|-.264 -.137 .024 .138 .067 .191|-.265 -.137 .024 .139 .071 .191|-.265 -.137 .024 .139 .075 .192
box torso shoulder-coat hull |-.032 -.143 .318 .148 .063 .21|-.033 -.143 .316 .148 .069 .211|-.033 -.142 .316 .148 .075 .212|-.033 -.142 .316 .146 .08 .212
top torso diagonal-strap hull-lift |-.151 -.142 -.028 -.125 -.015 -.174 .313 .118 .32 .162 .293 .169|-.151 -.142 -.031 -.125 -.016 -.176 .314 .114 .321 .164 .291 .17|-.15 -.142 -.029 -.123 -.017 -.177 .306 .104 .314 .163 .282 .164|-.15 -.142 -.028 -.12 -.018 -.179 .3 .097 .314 .162 .277 .163
top torso clasp magenta |-.155 -.15 .114 -.039 .128 -.052 .15 -.032 .137 -.016|-.156 -.15 .109 -.039 .127 -.054 .154 -.031 .136 -.014|-|-
bar neck scarf hull-deep |-.012 .094 .092 .092|-.013 .094 .093 .092|-.013 .094 .094 .093|-.013 .094 .094 .094
side head cap hull-lift |-.079 .079 -.086 -.052 -.036 -.1 .098 -.101 .151 -.046 .145 .069 .085 .104 -.048 .103 -.085 .052|-.08 .08 -.087 -.047 -.03 -.102 .102 -.101 .15 -.042 .143 .072 .082 .104 -.044 .104 -.087 .055|-.08 .08 -.087 -.045 -.025 -.102 .106 -.102 .15 -.038 .141 .075 .077 .104 -.041 .104 -.087 .057|-.08 .08 -.087 -.041 -.021 -.102 .108 -.102 .151 -.035 .139 .077 .074 .105 -.038 .105 -.087 .06
tube arm* coat-sleeves* hull |.98 -.024 .067 .084 .069 .373 .051|.98 -.025 .067 .373 .052|.99 -.025 .068 .373 .052|.99 -.026 .068 .373 .053
box forearm-l free-sleeve hull-deep |-.041 -.061 .251 .054 .043 .057|-.042 -.062 .251 .055 .047 .058|-.042 -.063 .251 .055 .051 .058|-.043 -.063 .25 .055 .054 .059
box hand-l hand-l hull-lift |-.013 -.042 .174 .05 .025 .04|-.014 -.042 .175 .05 .028 .041|-.014 -.042 .175 .05 .031 .042|-.014 -.042 .175 .05 .033 .042
side forearm-r brace cyan |-.052 .052 -.051 -.036 -.025 -.06 .223 -.061 .267 -.029 .261 .044 .219 .059 -.018 .059 -.052 .03|-.054 .054 -.053 -.034 -.024 -.061 .225 -.061 .268 -.025 .261 .046 .215 .06 -.017 .06 -.054 .032|-.055 .055 -.054 -.032 -.022 -.062 .223 -.061 .261 -.022 .255 .046 .212 .061 -.016 .06 -.054 .034|-.057 .057 -.054 -.031 -.019 -.062 .303 -.061 .343 -.02 .335 .046 .291 .061 -.015 .061 -.055 .035
side forearm-r sling-cradle hull-deep |-.062 .061 -.055 -.023 -.035 -.06 .226 -.062 .273 -.029 .265 -.012 .218 -.027 -.022 -.028 -.047 .004|-.062 .062 -.055 -.021 -.033 -.061 .229 -.062 .276 -.027 .263 -.008 .217 -.025 -.021 -.026 -.048 .008|-.062 .062 -.055 -.02 -.031 -.062 .217 -.062 .261 -.027 .252 -.004 .206 -.024 -.02 -.025 -.05 .01|-.062 .062 -.055 -.019 -.029 -.062 .281 -.062 .331 -.027 .319 -.002 .267 -.023 -.018 -.025 -.05 .012
box hand-r exposed-fingers hull-lift |-.011 -.041 .112 .041 .017 .04|-.012 -.041 .112 .041 .021 .041|-.012 -.042 .112 .042 .024 .041|-
bar forearm-r brace-cuff hull-lift |.173 .202 .062 .061|.17 .205 .062 .062|-|-
box thigh* trouser* hull |-.032 -.091 .47 .091 .049 .087|-.033 -.092 .471 .091 .053 .087|-.035 -.092 .473 .091 .058 .088|-.036 -.093 .473 .091 .064 .089
tube shank* shin* hull-deep |.91 -.037 .068 .117 .071 .428 .051|.92 -.038 .07 .428 .051|.92 -.039 .07 .428 .052|.93 -.039 .071 .428 .052
floor foot* walking-shoes* hull |-.052 .052 -.072 0 .172 0 .184 .024 .121 .082 .014 .107 -.065 .081|-.053 .053 -.062 0 .172 0 .185 .026 .117 .083 .009 .107 -.06 .08|-.053 .053 -.073 0 .173 0 .186 .028 .115 .084 .006 .107 -.067 .078|-.052 .052 -.074 0 .221 0 .234 .025 .16 .078 .005 .107 -.067 .078
box toe* toe* hull-deep |-.018 0 .066 .056 .012 .053|-.019 0 .065 .057 .015 .053|-.019 0 .065 .057 .017 .053|-
""")
for sheet in s.fig.sheets.values():
    for solid in sheet.body:
        if solid['id'] in ('sling-cradle','diagonal-strap'):
            solid['material']='sling-fabric'
s.write(["A bright forearm brace rests inside a dark cradle suspended from a diagonal shoulder strap.","Eine helle Unterarmschiene ruht in einer dunklen Schale an einem diagonalen Schultergurt."],["The injured right arm remains cradled across the coat while the free left hand hangs below its sleeve.","Der verletzte rechte Arm liegt vor dem Mantel in der Schale, die freie linke Hand hängt unter dem Ärmel."],[["The brace cuff, cradle, clasp and exposed fingers remain distinct.","Schienenmanschette, Schale, Schnalle und freie Finger sind getrennt.","Wool texture.","Wollstruktur."],["The diagonal sling and its clasp cross the upper coat.","Die diagonale Schlinge mit Schnalle quert den Mantel.","Cloth seams.","Stoffnähte."],["An open cradle separates the cast from the jacket.","Eine offene Schale trennt den Gips vom Mantel.","Strap clasp.","Gurtschnalle."],["One elongated brace carries the wrist silhouette under the diagonal strap.","Unter dem Diagonalgurt zeichnet eine lange Schiene das Handgelenk.","Individual fingers.","Einzelne Finger."]])
