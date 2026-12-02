"""🔷 A maintenance worker pushes a powered broom with a broad luminous blade and a service lock on the shaft."""
from panel_studies import Study
s=Study("person-sweeping","fleece-sweatshirt")
materials={"broom-head":"pp-bristle","broom":"beech-handle","thigh":"denim","shank":"denim","foot":"canvas-sneaker","toe":"canvas-sneaker"}
s.fig.bone_mat={b["id"]:next((m for prefix,m in materials.items() if b["id"].startswith(prefix)),"fleece-sweatshirt") for b in s.fig.asset["rig"]["bones"]}
s.panels("""
side torso apron hull |-.19 .19 -.266 -.114 -.224 -.146 .164 -.15 .296 -.078 .294 .057 .224 .124 -.203 .127 -.264 .094|-.19 .19 -.266 -.108 -.217 -.146 .17 -.149 .297 -.074 .291 .062 .222 .126 -.197 .127 -.265 .089|-.19 .19 -.266 -.103 -.211 -.147 .178 -.148 .297 -.068 .286 .071 .217 .127 -.193 .127 -.265 .084|-.191 .191 -.266 -.099 -.203 -.147 .186 -.146 .297 -.063 .282 .075 .211 .127 -.19 .128 -.266 .08
bar pelvis apron-seat hull-deep |-.1 .087 .116 .165|-.102 .087 .116 .165|-.102 .088 .117 .166|-.103 .087 .118 .166
bar neck collar hull-lift |-.041 .115 .06 .058|-.041 .116 .06 .059|-.041 .117 .06 .059|-.041 .116 .061 .059
box head filter-helmet hull-lift |-.074 -.098 .155 .095 .051 .079|-.075 -.1 .155 .095 .057 .079|-.074 -.1 .155 .096 .063 .08|-.075 -.1 .156 .096 .069 .08
side head filter hull-deep |-.08 .08 -.057 -.078 -.012 -.1 .038 -.101 .021 -.058 -.037 -.032|-.081 .081 -.058 -.077 -.014 -.102 .038 -.102 .021 -.056 -.036 -.029|-|-
bar arm* sleeves* hull |-.026 .341 .052 .054|-.028 .342 .052 .054|-.029 .342 .053 .054|-.029 .342 .052 .055
box forearm* work-glove* hull-lift |-.026 -.048 .25 .045 .031 .045|-.027 -.048 .251 .045 .035 .046|-.027 -.048 .251 .045 .038 .046|-.028 -.048 .251 .045 .041 .046
box hand* grip* hull-deep |-.012 -.043 .115 .045 .021 .037|-.013 -.044 .119 .044 .024 .038|-.014 -.044 .12 .044 .027 .039|-.015 -.044 .121 .044 .03 .04
tube thigh* coverall* hull |.91 -.029 .085 .065 .093 .442 .057|.92 -.029 .086 .072 .092 .442 .058|.92 -.029 .09 .442 .058|.93 -.03 .091 .441 .059
box shank* boot* hull-deep |-.025 -.078 .429 .055 .049 .054|-.026 -.078 .429 .056 .052 .055|-.026 -.078 .429 .056 .056 .055|-.027 -.078 .428 .056 .06 .056
floor foot* sole* hull |-.047 .047 -.064 0 .153 0 .164 .022 .11 .059 .016 .091 -.061 .062|-.047 .047 -.065 0 .155 0 .165 .024 .105 .064 .013 .091 -.061 .061|-.047 .047 -.065 0 .156 0 .165 .026 .103 .065 .01 .091 -.061 .06|-.043 .043 -.065 0 .202 0 .212 .025 .139 .065 .009 .09 -.061 .059
box toe* tip* hull-lift |-.005 0 .062 .044 .012 .043|-.006 0 .061 .045 .014 .043|-.006 0 .062 .045 .017 .043|-
bar broom drive-shaft hull-lift |-.398 1.048 .013 .013|-.399 1.049 .014 .014|-.4 1.05 .015 .015|-.4 1.05 .018 .018
bar broom rear-grip hull-deep |-.398 -.203 .021 .02|-.399 -.184 .02 .02|-.4 -.161 .021 .02|-
bar broom ferrule cyan |.889 1.05 .02 .02|.873 1.05 .021 .021|.858 1.05 .022 .022|-
cap broom-head manifold hull-deep |.001 .052 -.035 -.198 -.035 .181 -.021 .2 .021 .2 .037 .181 .037 -.18 .021 -.2 -.019 -.2|.001 .055 -.036 -.18 -.036 .18 -.021 .2 .021 .2 .037 .18 .037 -.18 .021 -.2 -.02 -.2|0 .057 -.036 -.179 -.036 .179 -.02 .2 .021 .2 .038 .179 .038 -.179 .021 -.2 -.02 -.2|0 .062 -.037 -.178 -.037 .178 -.019 .2 .02 .2 .038 .178 .038 -.178 .02 -.2 -.02 -.2
cap broom-head blade cyan |.051 .109 -.026 -.193 -.026 .193 -.014 .2 .018 .2 .031 .18 .031 -.179 .018 -.2 -.014 -.2|.054 .109 -.028 -.191 -.028 .192 -.013 .2 .018 .2 .032 .178 .032 -.178 .018 -.2 -.013 -.2|.055 .11 -.029 -.19 -.029 .19 -.012 .2 .018 .2 .033 .178 .033 -.178 .018 -.2 -.012 -.2|.059 .11 -.031 -.19 -.031 .19 -.012 .2 .019 .2 .034 .177 .034 -.177 .019 -.2 -.012 -.2
bar broom service-lock magenta |.391 .432 .018 .018|.381 .435 .019 .019|-|-
box torso battery-pocket hull-deep |-.135 -.148 .016 -.107 .012 .118|-.143 -.148 .021 -.106 .015 .119|-|-
""")
s.write(["A maintenance worker pushes a powered broom with a broad luminous blade and a service lock on the shaft.","Eine Reinigungskraft führt einen Elektrobesen mit breiter Leuchtkante und Wartungsverschluss am Stiel."],["A long shaft reaches from the worker’s gloves to a broad transverse cleaning head.","Ein langer Stiel verbindet die Handschuhe mit dem breiten querliegenden Besenkopf."],[["The drive shaft shows grip, ferrule and service lock.","Am Antriebsschaft sind Griff, Zwinge und Wartungsverschluss sichtbar.","Individual bristles.","Einzelne Borsten."],["Handle grip and bright cleaning edge remain separate.","Stielgriff und leuchtende Reinigungskante bleiben getrennt.","Apron seams.","Schürzennähte."],["A two-piece head caps the handle.","Ein zweiteiliger Kopf schließt den Stiel ab.","Service lock.","Wartungsverschluss."],["A shaft ends in a transverse luminous shoe.","Der Schaft endet in einem leuchtenden Querstück.","Shaft bands and filter insert.","Stielringe und Filtereinsatz."]])
