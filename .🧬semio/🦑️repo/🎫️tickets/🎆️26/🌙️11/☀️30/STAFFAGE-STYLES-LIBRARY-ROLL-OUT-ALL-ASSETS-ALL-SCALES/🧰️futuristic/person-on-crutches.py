"""🔷 A rehabilitation worker in a rigid walking boot grips a pair of articulated telescopic supports."""
from panel_studies import Study
s=Study("person-on-crutches","fleece-hoodie")
materials={"crutch":"alu-anodised","shank-l":"boot-shell","foot-l":"boot-shell","foot-r":"sneaker-mesh","toe":"sneaker-mesh","thigh":"polyester-short","head":"hair-dark"}
s.fig.bone_mat={b["id"]:next((m for prefix,m in materials.items() if b["id"].startswith(prefix)),"fleece-hoodie") for b in s.fig.asset["rig"]["bones"]}
s.panels("""
side torso split-hoodie hull |-.19 .19 -.346 -.074 -.28 -.131 .198 -.135 .341 -.048 .333 .11 .257 .182 -.24 .142 -.35 .072|-.19 .19 -.346 -.07 -.273 -.132 .204 -.138 .342 -.047 .327 .119 .242 .181 -.241 .14 -.348 .065|-.188 .188 -.344 -.067 -.265 -.134 .209 -.138 .343 -.04 .316 .132 .221 .183 -.232 .139 -.347 .06|-.189 .189 -.348 -.062 -.257 -.133 .213 -.137 .345 -.034 .313 .133 .216 .185 -.225 .14 -.348 .057
box pelvis shorts hull-deep |-.151 -.105 .065 .104 .033 .16|-.152 -.106 .066 .104 .04 .159|-.152 -.105 .065 .105 .047 .16|-.15 -.106 .068 .104 .05 .161
bar neck collar hull-deep |-.031 .114 .064 .066|-.032 .114 .064 .067|-.034 .114 .065 .066|-.033 .115 .065 .067
box head helmet hull |-.075 -.098 .158 .1 .045 .08|-.075 -.098 .158 .102 .053 .081|-.076 -.098 .157 .102 .06 .08|-.076 -.099 .158 .101 .065 .081
side head brow cyan |-.085 .085 -.022 -.1 .082 -.101 .102 -.069 .039 -.04 -.017 -.065|-.086 .086 -.024 -.1 .091 -.101 .111 -.065 .039 -.034 -.019 -.06|-.085 .085 -.024 -.1 .099 -.102 .116 -.058 .033 -.029 -.019 -.059|-.086 .086 -.026 -.1 .106 -.102 .119 -.055 .031 -.018 -.021 -.055
tube arm* upper* hull |1.03 -.04 .065 .06 .069 .338 .047|1.04 -.039 .067 .339 .049|1.04 -.041 .066 .34 .051|1.05 -.04 .067 .342 .051
box forearm* forearm* hull-lift |-.043 -.05 .264 .059 .022 .052|-.044 -.05 .264 .061 .026 .052|-.044 -.051 .265 .06 .033 .052|-.046 -.052 .265 .06 .036 .052
box hand* grasp* hull-deep |-.009 -.069 .09 .027 .015 .037|-.009 -.069 .091 .028 .016 .036|-.01 -.07 .093 .028 .02 .038|-.011 -.07 .092 .029 .021 .037
tube thigh* trouser* hull |.88 -.019 .106 .081 .114 .441 .074|.89 -.017 .11 .442 .075|.9 -.018 .109 .441 .077|.91 -.018 .109 .444 .078
tube shank-r leg-r hull-deep |.86 -.051 .075 .123 .076 .414 .047|.88 -.052 .074 .425 .046|.89 -.051 .076 .426 .047|.9 -.051 .075 .425 .049
box shank-l brace-boot hull-lift |-.052 -.086 .431 .069 .029 .072|-.052 -.085 .43 .07 .038 .072|-.054 -.086 .429 .069 .044 .073|-.054 -.086 .432 .07 .05 .073
floor foot-l shell-toe hull-deep |-.062 .062 -.073 -.014 .173 -.014 .205 .017 .141 .079 .021 .122 -.061 .093|-.062 .062 -.075 -.014 .177 -.014 .204 .018 .132 .081 .014 .124 -.064 .091|-.062 .062 -.074 -.014 .181 -.014 .205 .016 .126 .085 .011 .122 -.064 .088|-.063 .063 -.078 -.014 .195 -.014 .218 .018 .137 .084 .011 .122 -.063 .086
floor foot-r shoe-r hull |-.047 .047 -.064 0 .151 0 .174 .026 .1 .069 .01 .095 -.056 .078|-.047 .047 -.064 0 .153 0 .173 .028 .097 .071 .01 .097 -.059 .075|-.048 .048 -.065 0 .154 0 .174 .027 .097 .073 .004 .098 -.058 .075|-.049 .049 -.066 0 .207 0 .222 .021 .162 .064 .007 .1 -.061 .074
box toe-r toe-r hull-deep |-.005 0 .068 .049 .011 .046|-.006 0 .068 .048 .015 .046|-.006 0 .069 .047 .017 .046|-
top crutch-l rail-l hull |-.013 .013 -.015 -.011 .016 -.013 .857 .064 .869 .08 .837 .087 -.014 .018|-.015 .015 -.015 -.014 .02 -.014 .862 .065 .875 .081 .837 .092 -.015 .02|-.019 .019 -.014 -.017 .021 -.016 .863 .063 .876 .085 .833 .097 -.014 .022|-.022 .022 -.015 -.021 .026 -.021 .863 .058 .877 .087 .833 .102 -.015 .025
top crutch-r rail-r hull |-.013 .013 -.015 .011 .016 .013 .857 -.064 .869 -.08 .837 -.087 -.014 -.018|-.015 .015 -.015 .014 .02 .014 .862 -.065 .875 -.081 .837 -.092 -.015 -.02|-.019 .019 -.014 .017 .021 .016 .863 -.063 .876 -.085 .833 -.097 -.014 -.022|-.022 .022 -.015 .021 .026 .021 .863 -.058 .877 -.087 .833 -.102 -.015 -.025
box crutch* crossgrip* hull-deep |-.019 -.008 .054 .126 .011 .037|-.019 -.008 .055 .127 .012 .038|-.019 -.009 .057 .127 .016 .04|-.02 -.012 .06 .129 .019 .041
top crutch-l ferrule-l hull-deep |-.036 .036 .814 .05 .858 .036 .903 .057 .9 .09 .866 .111 .817 .096|-.036 .036 .811 .05 .857 .034 .903 .054 .898 .092 .86 .111 .815 .094|-.036 .036 .811 .044 .852 .032 .902 .05 .898 .091 .859 .113 .811 .092|-.038 .038 .806 .043 .851 .032 .902 .049 .897 .093 .855 .114 .805 .092
top crutch-r ferrule-r hull-deep |-.036 .036 .814 -.05 .858 -.036 .903 -.057 .9 -.09 .866 -.111 .817 -.096|-.036 .036 .811 -.05 .857 -.034 .903 -.054 .898 -.092 .86 -.111 .815 -.094|-.036 .036 .811 -.044 .852 -.032 .902 -.05 .898 -.091 .859 -.113 .811 -.092|-.038 .038 .806 -.043 .851 -.032 .902 -.049 .897 -.093 .855 -.114 .805 -.092
bar crutch* telescoping-lock* cyan |.413 .45 .021 .058|.404 .452 .027 .057|.386 .451 .032 .058|-
bar shank-l boot-splint hull |.132 .211 .094 .077|.122 .218 .093 .076|-|-
bar shank-l brace-trim magenta |.167 .188 .097 .079|-|-|-
bar forearm* support-cuff* hull-deep |.146 .193 .064 .061|.138 .202 .065 .062|-|-
""")
s.write(["A rehabilitation worker in a rigid walking boot grips a pair of articulated telescopic supports.","Eine Person mit starrer Gehorthese greift zwei gegliederte Teleskopstützen."],["The left boot has a square splint. Each crutch ends in a thick pressure foot.","Die linke Orthese hat eine kantige Schiene. Jede Stütze endet in einem dicken Druckfuß."],[["Boot splint, collars and ferrules have separate plates.","Schiene, Manschetten und Füße sind getrennte Platten.","Screws and textile grain.","Schrauben und Textilkörnung."],["The telescoping joints broaden into locks.","Teleskopgelenke werden zu breiten Verschlüssen.","Small brace trim.","Kleiner Schienenbesatz."],["One rail per crutch carries the grip and ferrule.","Ein Holm je Stütze trägt Griff und Fuß.","Sleeve cuffs.","Ärmelmanschetten."],["Two flared feet remain apart from the broad boot.","Zwei gespreizte Stützfüße bleiben vom breiten Stiefel getrennt.","Small locks.","Kleine Verschlüsse."]])
