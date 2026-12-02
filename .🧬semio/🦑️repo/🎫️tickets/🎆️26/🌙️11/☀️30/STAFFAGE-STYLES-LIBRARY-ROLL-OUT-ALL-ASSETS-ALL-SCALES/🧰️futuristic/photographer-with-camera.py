"""🔷 A photographer sights through a compact rangefinder with a luminous lens and a long peaked cap."""
from panel_studies import Study
s=Study("photographer-with-camera","softshell")
materials={"camera":"camera-body","thigh":"cotton-clothing","shank":"cotton-clothing","foot":"leather-shoe","toe":"leather-shoe"}
s.fig.bone_mat={b["id"]:next((m for prefix,m in materials.items() if b["id"].startswith(prefix)),"softshell") for b in s.fig.asset["rig"]["bones"]}
s.panels("""
tube torso photographer-vest hull |1.46 -.187 .101 -.131 .128 .247 .136 .406 .119 .475 .073|1.47 -.188 .102 -.119 .128 .246 .136 .474 .074|1.46 -.189 .103 .242 .137 .475 .075|1.46 -.189 .104 .24 .137 .475 .075
box pelvis tool-belt hull-deep |-.129 -.101 .03 .127 .04 .174|-.13 -.101 .03 .127 .044 .175|-.13 -.102 .03 .128 .049 .175|-.13 -.102 .03 .128 .054 .176
bar neck collar hull-lift |-.039 .09 .06 .063|-.039 .091 .061 .063|-.04 .091 .061 .064|-.04 .091 .061 .064
side head cap hull |-.091 .091 -.06 -.043 -.018 -.109 .113 -.121 .165 -.077 .191 -.024 .181 .099 .122 .115 .115 .166 .074 .169 .069 .097 -.023 .092 -.059 .056|-.091 .091 -.061 -.041 -.014 -.11 .115 -.123 .17 -.072 .19 -.022 .178 .101 .122 .117 .113 .17 .071 .17 .065 .098 -.021 .093 -.06 .056|-.092 .092 -.061 -.04 -.011 -.111 .118 -.124 .17 -.07 .191 -.021 .176 .104 .12 .119 .111 .171 .068 .171 .061 .099 -.02 .094 -.06 .057|-.092 .092 -.061 -.038 -.008 -.112 .12 -.124 .173 -.067 .191 -.019 .174 .106 .119 .121 .109 .171 .065 .171 .058 .1 -.019 .094 -.06 .058
box upper-arm* sleeves* hull |-.009 -.057 .363 .058 .039 .064|-.01 -.058 .364 .058 .046 .064|-.01 -.058 .364 .058 .05 .065|-.008 -.055 .354 .054 .051 .054
bar forearm* raised-cuff* hull-lift |-.037 .22 .055 .053|-.038 .22 .055 .054|-.039 .22 .056 .054|-.039 .22 .056 .054
box hand* camera-grip* hull-deep |-.029 -.041 .11 .05 .021 .046|-.03 -.042 .11 .05 .025 .046|-.03 -.042 .11 .05 .028 .047|-.03 -.042 .11 .05 .031 .047
box thigh* utility-trouser* hull |.038 -.103 .444 .095 .049 .087|.039 -.104 .443 .096 .055 .088|.04 -.104 .443 .096 .06 .089|.04 -.104 .443 .096 .064 .089
tube shank* high-boot* hull-deep |.86 -.036 .073 .093 .076 .417 .049|.87 -.036 .074 .418 .05|.88 -.037 .074 .418 .051|.89 -.037 .075 .418 .051
floor foot* boot* hull |-.052 .052 -.074 -.925 .16 -.925 .172 -.901 .101 -.855 .006 -.834 -.065 -.856|-.053 .053 -.074 -.925 .162 -.925 .174 -.899 .096 -.852 .002 -.833 -.067 -.857|-.053 .053 -.075 -.925 .163 -.925 .175 -.897 .094 -.85 0 -.833 -.068 -.858|-.053 .053 -.075 -.925 .23 -.925 .24 -.901 .141 -.855 -.001 -.833 -.068 -.858
box toe* toe* hull-lift |-.009 0 .098 .049 .011 .05|-.01 0 .098 .05 .014 .05|-.011 0 .098 .05 .016 .051|-
side camera rangefinder hull-deep |-.091 .055 -.01 -.034 .002 -.049 .079 -.049 .089 -.035 .088 .049 .074 .064 .005 .064 -.01 .043|-.091 .055 -.01 -.033 .004 -.05 .08 -.05 .091 -.033 .089 .049 .074 .065 .005 .065 -.01 .041|-.092 .055 -.01 -.032 .005 -.05 .08 -.05 .093 -.031 .09 .05 .074 .065 .005 .065 -.01 .04|-.092 .055 -.01 -.03 .006 -.05 .081 -.05 .095 -.03 .091 .05 .074 .065 .006 .065 -.01 .039
bar camera optical-barrel hull-lift |.071 .173 .042 .043|.072 .173 .043 .044|.073 .175 .044 .044|.074 .176 .045 .045
bar camera lens cyan |.161 .18 .035 .035|.159 .18 .036 .036|.157 .18 .038 .038|.155 .18 .04 .04
bar camera focus-ring hull-deep |.113 .128 .045 .046|.109 .131 .046 .046|-|-
side torso film-magazine magenta |-.19 -.159 -.127 -.107 -.073 -.117 -.051 -.076 -.052 .001 -.117 .004 -.131 -.036|-|-|-
""")
s.write(["A photographer sights through a compact rangefinder with a luminous lens and a long peaked cap.","Eine fotografierende Person blickt durch eine kompakte Sucherkamera mit Leuchtlinse unter einer langen Schirmmütze."],["Both raised hands frame the camera body. The barrel projects ahead of the eye.","Beide erhobenen Hände rahmen das Kameragehäuse, das Objektiv ragt vor das Auge."],[["The lens, barrel, focus ring and hip magazine remain distinct.","Linse, Tubus, Fokusring und Hüftmagazin bleiben getrennt.","Fabric texture.","Stoffstruktur."],["A focus ring surrounds the forward barrel.","Ein Fokusring umgibt den vorderen Tubus.","Hip magazine.","Hüftmagazin."],["The luminous front lens caps a short two-part camera.","Die leuchtende Frontlinse schließt eine kurze zweiteilige Kamera ab.","Focus ring.","Fokusring."],["A compact lens and cap silhouette mark the shooting stance.","Eine kompakte Linse und der Mützenschirm kennzeichnen die Aufnahmehaltung.","Toe inserts.","Schuhkappen."]])
