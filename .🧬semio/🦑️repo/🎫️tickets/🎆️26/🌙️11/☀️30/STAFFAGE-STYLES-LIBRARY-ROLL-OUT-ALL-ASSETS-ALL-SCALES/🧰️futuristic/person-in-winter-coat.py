"""🔷 A thermal parka wraps the figure in four padded shell plates beneath a narrow heater visor."""
from panel_studies import Study
s=Study("person-in-winter-coat","down-parka")
materials={"neck":"wool-scarf","hand":"knit-glove","head":"knit-wool","foot":"nubuck-boot","toe":"nubuck-boot","shank":"wool-trouser"}
s.fig.bone_mat={b["id"]:next((m for prefix,m in materials.items() if b["id"].startswith(prefix)),"down-parka") for b in s.fig.asset["rig"]["bones"]}
s.panels("""
tube torso insulated-chest hull |1.4 -.032 .135 .06 .162 .206 .163 .314 .101|1.42 -.03 .14 .097 .162 .31 .109|1.43 -.032 .15 .191 .162 .309 .108|1.43 -.031 .154 .182 .162 .31 .11
box lumbar quilted-waist hull-lift |-.08 -.153 .201 .155 .043 .202|-.081 -.153 .201 .156 .05 .201|-.082 -.152 .201 .156 .062 .201|-.082 -.15 .2 .155 .071 .202
tube pelvis coat-tails hull-deep |.98 -.397 .153 -.35 .168 .024 .142 .113 .127|.99 -.397 .151 -.338 .167 .108 .13|1 -.396 .149 -.324 .166 .111 .133|.99 -.399 .153 -.307 .165 .11 .131
tube thigh* side-quilt* hull |.88 -.028 .145 .045 .163 .326 .168 .398 .14|.88 -.03 .146 .102 .164 .395 .143|.89 -.026 .15 .285 .167 .396 .14|.89 -.025 .15 .282 .164 .394 .143
tube shank* lined-leg* hull-deep |.87 -.029 .072 .084 .077 .428 .055|.88 -.03 .074 .095 .077 .429 .055|.88 -.031 .075 .433 .054|.89 -.033 .076 .432 .055
floor foot* boot* hull |-.051 .051 -.07 0 .153 0 .17 .027 .103 .073 .01 .102 -.062 .087|-.052 .052 -.07 0 .154 0 .169 .028 .096 .076 -.006 .105 -.064 .081|-.051 .051 -.07 0 .156 0 .171 .026 .089 .079 -.013 .105 -.064 .075|-.053 .053 -.074 0 .219 0 .235 .023 .163 .068 .012 .103 -.062 .081
box toe* toecap* hull-deep |-.011 0 .079 .069 .013 .051|-.012 0 .078 .069 .018 .052|-.011 0 .078 .067 .021 .052|-
tube arm* upper-sleeve* hull |.97 -.025 .074 .062 .083 .346 .066|.97 -.024 .079 .074 .081 .351 .065|.98 -.025 .08 .353 .066|.99 -.026 .081 .354 .067
tube forearm* fore-sleeve* hull-deep |.96 -.034 .075 .11 .071 .247 .057|.97 -.033 .075 .244 .058|.97 -.034 .076 .244 .057|.98 -.033 .075 .247 .06
box hand* mitten* hull |-.011 -.041 .169 .047 .022 .044|-.011 -.041 .169 .048 .027 .044|-.012 -.04 .168 .047 .032 .044|-
box hand-l mitten-l hull |-|-|-|-.012 -.041 .169 .048 .033 .045
bar neck scarf hull-deep |-.009 .092 .101 .102|-.008 .091 .102 .101|-.01 .092 .102 .102|-.008 .092 .103 .103
box head thermal-helmet hull |-.083 -.104 .153 .109 .05 .084|-.082 -.104 .155 .109 .056 .084|-.083 -.105 .156 .11 .061 .084|-.082 -.104 .155 .11 .068 .085
side head thermal-visor cyan |-.087 .087 -.012 -.106 .086 -.108 .108 -.064 .03 -.046 -.015 -.066|-.088 .088 -.014 -.106 .091 -.107 .11 -.061 .032 -.041 -.015 -.064|-.087 .087 -.016 -.107 .094 -.107 .114 -.059 .03 -.033 -.016 -.059|-.089 .089 -.02 -.107 .103 -.108 .12 -.054 .028 -.021 -.023 -.057
bar arm* pauldron* hull-lift |.013 .083 .085 .079|.017 .1 .086 .078|-|-
bar forearm* cuff-lock* magenta |.182 .211 .069 .063|.172 .207 .072 .064|-|-
side torso heated-yoke cyan |-.204 .204 .127 -.152 .227 -.148 .245 -.124 .163 -.119|-.204 .204 .117 -.154 .229 -.149 .247 -.116 .154 -.115|-|-
bar shank* storm-boot-cuff* hull-lift |.252 .313 .075 .063|-|-|-
tube pelvis padded-hem hull-lift |1 -.392 .16 -.365 .17|-|-|-
side head brow hull-lift |-.088 .088 .069 -.105 .112 -.113 .157 -.069 .158 .056 .13 .097 .09 .107|-|-|-
""")
s.write(["A thermal parka wraps the figure in four padded shell plates beneath a narrow heater visor.","Ein Thermoparka hüllt die Figur unter einem schmalen Heizvisier in vier gepolsterte Schalenplatten."],["The overhanging coat hem covers both knees. The boots and insulated mittens stay separate.","Der überstehende Mantelsaum bedeckt beide Knie. Stiefel und isolierte Fäustlinge bleiben getrennt."],[["Separate sleeve collars, shoulder heaters and rigid lower hem.","Getrennte Ärmelkragen, Schulterheizer und steifer unterer Saum.","Stitching and fur.","Nähte und Fell."],["Broad panels retain two heat zones.","Breite Platten erhalten zwei Heizzonen.","Boot cuff inserts.","Stiefelmanschetteneinsätze."],["Collar and skirt form large modules.","Kragen und Schöße bilden große Module.","Heating cables.","Heizkabel."],["A single visor remains above the wide quilted coat.","Ein einzelnes Visier bleibt über dem breiten Steppmantel.","Toe plates and small lights.","Zehenplatten und kleine Leuchten."]])
