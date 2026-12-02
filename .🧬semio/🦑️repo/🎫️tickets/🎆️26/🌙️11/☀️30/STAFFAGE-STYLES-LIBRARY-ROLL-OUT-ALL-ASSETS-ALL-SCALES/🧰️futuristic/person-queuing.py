"""🔷 A waiting commuter wears a rear hard-case pack with a hinged compartment and narrow signal visor."""
from panel_studies import Study
s=Study("person-queuing","fleece-sweatshirt")
materials={"backpack":"polyester-pack","thigh":"denim","shank":"denim","foot":"canvas-sneaker","toe":"canvas-sneaker"}
s.fig.bone_mat={b["id"]:next((m for prefix,m in materials.items() if b["id"].startswith(prefix)),"fleece-sweatshirt") for b in s.fig.asset["rig"]["bones"]}
s.panels("""
side torso pocket-coat hull |-.193 .193 -.272 -.088 -.215 -.146 .187 -.148 .306 -.071 .3 .066 .224 .124 -.206 .129 -.274 .074|-.193 .193 -.271 -.083 -.211 -.148 .192 -.148 .305 -.068 .297 .067 .218 .126 -.204 .131 -.274 .071|-.191 .191 -.274 -.08 -.207 -.149 .198 -.148 .305 -.064 .293 .075 .211 .127 -.198 .13 -.276 .067|-.192 .192 -.274 -.076 -.203 -.149 .202 -.147 .307 -.061 .289 .082 .206 .129 -.192 .13 -.276 .063
box pelvis hips hull-deep |-.101 -.095 .088 .12 .034 .164|-.101 -.094 .088 .121 .04 .163|-.102 -.096 .089 .119 .044 .165|-.102 -.096 .088 .121 .049 .164
bar neck collar hull-deep |-.039 .114 .061 .058|-.038 .115 .061 .059|-.039 .115 .062 .059|-.04 .115 .062 .06
side head commuter-helmet hull |-.079 .079 -.076 -.034 -.032 -.099 .102 -.101 .16 -.046 .157 .05 .096 .095 -.036 .095 -.073 .056|-.079 .079 -.076 -.033 -.03 -.1 .106 -.1 .157 -.042 .156 .05 .092 .097 -.031 .095 -.075 .053|-.08 .08 -.076 -.028 -.025 -.1 .105 -.102 .16 -.039 .152 .058 .084 .099 -.029 .095 -.075 .049|-.08 .08 -.077 -.025 -.02 -.101 .108 -.1 .159 -.034 .147 .065 .077 .097 -.029 .097 -.077 .047
side head visor cyan |-.082 .082 -.012 -.1 .076 -.102 .093 -.073 .031 -.051 -.009 -.069|-.082 .082 -.015 -.101 .083 -.103 .1 -.068 .031 -.044 -.012 -.063|-.083 .083 -.018 -.102 .091 -.104 .104 -.061 .029 -.037 -.015 -.057|-.083 .083 -.022 -.102 .099 -.104 .113 -.053 .028 -.021 -.02 -.052
tube arm* sleeves* hull |1.1 -.027 .054 .055 .059 .348 .039|1.1 -.027 .056 .35 .041|1.1 -.029 .054 .35 .042|1.12 -.029 .055 .349 .043
tube forearm* cuffs* hull-lift |.96 -.026 .048 .089 .052 .254 .037|.97 -.025 .051 .256 .038|.97 -.026 .051 .256 .039|.98 -.027 .05 .256 .04
box hand* pocket-hand* hull-deep |-.008 -.04 .165 .042 .021 .037|-.009 -.041 .17 .043 .024 .038|-.009 -.043 .182 .042 .028 .039|-.01 -.043 .185 .043 .03 .039
box thigh* trousers* hull |-.026 -.093 .454 .091 .041 .084|-.028 -.093 .453 .091 .047 .083|-.027 -.093 .454 .093 .054 .083|-.029 -.093 .455 .091 .059 .084
tube shank* shin* hull-deep |.8 -.023 .078 .124 .078 .444 .053|.81 -.023 .076 .443 .053|.82 -.024 .076 .445 .051|.83 -.024 .075 .444 .053
floor foot* trainers* hull |-.043 .043 -.061 0 .153 0 .166 .021 .092 .073 -.009 .093 -.058 .064|-.044 .044 -.062 0 .155 0 .167 .024 .09 .075 -.013 .093 -.059 .063|-.043 .043 -.063 0 .156 0 .168 .025 .083 .075 -.014 .094 -.06 .061|-.045 .045 -.064 0 .208 0 .222 .023 .144 .065 -.008 .095 -.059 .065
box toe* toe* hull-deep |-.005 0 .061 .048 .009 .043|-.006 0 .062 .046 .012 .043|-.006 0 .062 .046 .014 .043|-
side backpack travel-pack hull-deep |-.137 .137 .017 .03 .05 .002 .339 .001 .413 .051 .416 .121 .37 .167 .096 .175 .018 .109|-.137 .137 .016 .032 .056 .002 .339 .002 .416 .051 .416 .124 .37 .167 .095 .175 .016 .104|-.139 .139 .014 .034 .063 .001 .337 .001 .417 .05 .417 .128 .361 .172 .095 .177 .014 .101|-.14 .14 .015 .037 .068 .001 .331 .001 .418 .055 .415 .131 .355 .176 .092 .179 .014 .096
side backpack access-pocket hull-lift |-.1 .1 .081 .13 .129 .101 .271 .105 .287 .143 .25 .18 .122 .182|-.105 .105 .078 .134 .131 .103 .27 .104 .291 .142 .25 .181 .122 .183|-|-
side backpack status magenta |-.108 .108 .145 .175 .225 .172 .239 .185 .156 .19|-.107 .107 .138 .17 .235 .17 .25 .185 .15 .19|-|-
bar forearm* sleeve-lock* hull-deep |.178 .222 .052 .048|.177 .229 .053 .048|-|-
side torso pocket-rim cyan |-.194 .194 -.18 -.143 -.053 -.146 -.037 -.127 -.148 -.113|-|-|-
""")
s.write(["A waiting commuter wears a rear hard-case pack with a hinged compartment and narrow signal visor.","Eine wartende Person trägt einen Hartschalenrucksack mit Klappfach und schmalem Signalvisier."],["The pack projects behind the torso; the arms fold down toward the front pockets.","Der Rucksack steht hinter dem Rumpf vor. Die Arme falten sich zu den vorderen Taschen."],[["The compartment, charge indicator and sleeve locks separate.","Fach, Ladeanzeige und Ärmelverschlüsse bleiben getrennt.","Knitted texture.","Strickstruktur."],["The pack keeps a single pocket and indicator.","Der Rucksack behält ein Fach und eine Anzeige.","Pocket seams.","Taschennähte."],["A single navy pack defines the back profile.","Ein dunkelblauer Rucksack bestimmt das Rückenprofil.","Secondary lights.","Zusatzlichter."],["The upright silhouette retains the pack and one visor.","Die aufrechte Silhouette behält Rucksack und Visier.","Separate forefoot.","Separater Vorderfuß."]])
