"""🔷 A stretching athlete wears a ribbed compression vest, spring-soled trainers and a bright wraparound headband."""
from panel_studies import Study
s=Study("person-stretching","training-fleece")
materials={"thigh":"track-jersey","shank":"track-jersey","foot":"running-shoe","toe":"running-shoe"}
s.fig.bone_mat={b["id"]:next((m for prefix,m in materials.items() if b["id"].startswith(prefix)),"training-fleece") for b in s.fig.asset["rig"]["bones"]}
s.panels("""
tube torso ribbed-vest hull |1.36 -.265 .109 -.163 .131 .109 .142 .232 .126 .296 .096|1.36 -.265 .11 -.15 .132 .105 .142 .295 .097|1.35 -.266 .112 .097 .142 .296 .1|1.35 -.265 .112 .101 .142 .297 .099
box pelvis running-shorts hull-lift |-.102 -.092 .087 .119 .044 .165|-.102 -.093 .088 .12 .05 .165|-.103 -.093 .088 .12 .054 .166|-.103 -.094 .087 .12 .057 .166
tube neck flex-collar hull-deep |.95 -.041 .06 .033 .057 .117 .058|.97 -.04 .061 .116 .058|.97 -.041 .061 .117 .059|.98 -.042 .06 .117 .059
box head training-cap hull |-.075 -.1 .155 .095 .053 .079|-.075 -.1 .155 .096 .059 .08|-.075 -.1 .156 .096 .066 .08|-.075 -.1 .155 .096 .072 .08
side head brow-band cyan |-.081 .081 .036 -.101 .082 -.101 .095 -.074 .06 .094 .038 .095 .056 -.064|-.081 .081 .03 -.101 .083 -.101 .098 -.072 .062 .096 .035 .095 .053 -.065|-.082 .082 .023 -.102 .087 -.102 .102 -.07 .064 .097 .032 .096 .05 -.068|-.082 .082 .017 -.102 .091 -.102 .106 -.068 .065 .098 .03 .097 .048 -.07
tube arm* compression-sleeve* hull-lift |1.02 -.028 .047 .068 .054 .286 .043 .342 .039|1.03 -.028 .049 .085 .053 .342 .039|1.02 -.029 .052 .342 .041|1.03 -.029 .052 .342 .042
box forearm* flex-guard* hull |-.027 -.047 .249 .044 .034 .043|-.027 -.048 .25 .045 .036 .044|-.028 -.048 .25 .045 .039 .045|-.028 -.048 .25 .045 .041 .045
side hand* glove* hull-lift |-.034 .022 -.009 -.027 .024 -.045 .131 -.038 .174 -.015 .169 .027 .058 .045 .005 .039|-.035 .023 -.009 -.028 .026 -.045 .139 -.038 .177 -.014 .17 .027 .057 .045 .005 .039|-.036 .024 -.01 -.029 .028 -.044 .145 -.039 .179 -.012 .17 .029 .055 .044 .004 .039|-.037 .025 -.01 -.03 .029 -.044 .152 -.039 .181 -.01 .17 .03 .053 .044 .003 .039
tube thigh* track-pants* hull-deep |.91 -.029 .082 .076 .092 .335 .067 .441 .055|.91 -.029 .084 .08 .092 .441 .056|.92 -.029 .091 .441 .058|.92 -.03 .091 .441 .059
bar shank* shin-strut* hull |-.025 .429 .072 .055|-.026 .428 .073 .055|-.026 .429 .074 .056|-.026 .428 .075 .056
floor foot* sprung-runner* hull-lift |-.048 .048 -.065 0 .151 0 .168 .02 .117 .057 .028 .091 -.038 .08 -.063 .042|-.047 .047 -.065 0 .153 0 .168 .023 .114 .06 .022 .091 -.044 .077 -.063 .04|-.047 .047 -.066 0 .154 0 .169 .025 .111 .063 .019 .092 -.048 .075 -.064 .039|-.043 .043 -.066 0 .207 0 .213 .025 .15 .056 .018 .093 -.048 .074 -.064 .039
box toe* toe-spring* hull-deep |-.006 0 .061 .043 .011 .043|-.006 0 .061 .044 .014 .044|-.006 0 .062 .044 .016 .044|-
tube torso lower-rib hull-lift |1.34 -.184 .13 -.159 .134|1.34 -.19 .13 -.153 .135|-|-
tube torso upper-rib hull-lift |1.36 .064 .143 .087 .144|-|-|-
bar shank* knee-sensor* magenta |-.008 .055 .076 .057|-.009 .063 .076 .057|-|-
bar arm* elbow-coupler* hull-deep |.24 .287 .049 .05|-|-|-
""")
s.write(["A stretching athlete wears a ribbed compression vest, spring-soled trainers and a bright wraparound headband.","Eine sich dehnende Sportlerin trägt eine gerippte Kompressionsweste, federnde Laufschuhe und ein leuchtendes Stirnband."],["The raised arm and the opposite elbow extend beyond the narrow running vest.","Der erhobene Arm und der gegenüberliegende Ellenbogen ragen über die schmale Laufweste hinaus."],[["Two vest ribs and bilateral knee sensors articulate the outfit.","Zwei Westenrippen und Kniesensoren gliedern den Anzug.","Jersey weave.","Trikotgewebe."],["A floating rib and two sensors mark the torso and knees.","Eine Rippe und zwei Sensoren markieren Rumpf und Knie.","Upper vest rib.","Obere Westenrippe."],["The headband remains continuous above the paired arm shells.","Das Stirnband bleibt über den beiden Armschalen durchgehend.","Knee sensors.","Kniesensoren."],["One bright band identifies the runner in the raised-arm pose.","Ein helles Band kennzeichnet den Läufer mit erhobenem Arm.","Independent toe spring.","Getrennte Zehenfeder."]])
