"""🧊 Canister vacuum with an articulated trailing hose"""
from plant_studio import Plant
s=Plant("vacuum-cleaner","abs-red","abs-grey","🔌️appliances")
s.cut("""
crystal body canister H|-.256 .262 .035 .282 -.128 .127 .037 .23|-.26 .262 .035 .282 -.128 .127 .043 .23|-.248 .262 .035 .282 -.128 .127 .05 .23|-.25 .262 .035 .25 -.128 .127 .057 .23
crystal body intake O|.221 .261 .091 .157 -.057 .057 .014 .17|.221 .261 .091 .157 -.057 .057 .014 .17|.221 .261 .091 .157 -.057 .057 .014 .17|.221 .261 .091 .157 -.057 .057 .014 .17
rim wheel wheel D@rubber-wheel|-.15 .15 .06 .023 12|-.15 .15 .06 .021 12|-.15 .15 .06 .019 8|-.15 .15 .06 .017 8
crystal caster caster D|.155 .205 0 .05 -.024 .024 .011 .19|.155 .205 0 .05 -.024 .024 .011 .19|.155 .205 0 .05 -.024 .024 .011 .19|.155 .205 0 .05 -.024 .024 .011 .19
turn hose-1 seg-a D@hose-pvc|1 -.017 .018 .181 .018|1 -.017 .018 .181 .018|1 -.017 .018 .181 .018|1 -.017 .018 .181 .018
turn hose-2 seg-b H@hose-pvc|1 -.012 .018 .163 .018|1 -.012 .018 .163 .018|1 -.012 .018 .163 .018|1 -.012 .018 .163 .018
turn hose-3 seg-c D@hose-pvc|1 -.012 .018 .163 .018|1 -.012 .018 .163 .018|1 -.012 .018 .163 .018|1 -.012 .018 .163 .018
turn hose-4 seg-d H@hose-pvc|1 -.012 .018 .163 .018|1 -.012 .018 .163 .018|1 -.012 .018 .163 .018|1 -.012 .018 .163 .018
turn hose-5 seg-e D@hose-pvc|1 -.012 .018 .163 .018|1 -.012 .018 .163 .018|1 -.012 .018 .163 .018|1 -.012 .018 .163 .018
turn hose-6 seg-f H@hose-pvc|1 -.012 .018 .163 .018|1 -.012 .018 .163 .018|1 -.012 .018 .163 .018|1 -.012 .018 .163 .018
turn hose-7 seg-g D@hose-pvc|1 -.012 .018 .163 .018|1 -.012 .018 .163 .018|1 -.012 .018 .163 .018|1 -.012 .018 .163 .018
turn hose-8 seg-h H@hose-pvc|1 -.012 .018 .163 .018|1 -.012 .018 .163 .018|1 -.012 .018 .163 .018|1 -.012 .018 .163 .018
turn hose-9 seg-i D@hose-pvc|1 -.012 .018 .163 .018|1 -.012 .018 .163 .018|1 -.012 .018 .163 .018|1 -.012 .018 .163 .018
turn hose-10 seg-j H@hose-pvc|1 -.012 .018 .166 .018|1 -.012 .018 .166 .018|1 -.012 .018 .166 .018|1 -.012 .018 .166 .018
crystal grip handle L|1.748 1.976 .102 .148 -.022 .022 .008 .17|1.748 1.976 .102 .148 -.022 .022 .008 .17|1.748 1.976 .102 .148 -.022 .022 .008 .17|1.748 1.976 .102 .148 -.022 .022 .008 .17
crystal wand pipe L@tube-steel|1.95 2.812 .106 .145 -.02 .02 .012 .2|1.95 2.812 .106 .145 -.02 .02 .012 .2|1.95 2.812 .106 .145 -.02 .02 .012 .2|1.95 2.812 .106 .145 -.02 .02 .012 .2
crystal nozzle brush D|2.773 2.856 .078 .145 -.142 .143 .016 .2|2.773 2.856 .078 .145 -.142 .143 .019 .2|2.773 2.856 .078 .145 -.142 .143 .023 .2|2.773 2.856 .078 .145 -.142 .143 .027 .2
""")
s.finish(["Canister vacuum with an articulated trailing hose","Bodenstaubsauger mit gegliedertem Schlauch","Low wheeled shell leads to a narrow tube and broad brush","Niedriges Rollgehäuse führt über schmales Rohr zur breiten Bürste"],[["Ten live hose links","Zehn bewegliche Schlauchglieder","Hose ribbing","Schlauchrippen"],["Separate wand and brush","Getrenntes Rohr und Saugfuß","Wheel studs","Radbolzen"],["Broader brush corners","Breitere Bürstenecken","Nozzle marks","Düsenmarken"],["Lower canister profile","Niedrigere Gehäusekontur","Handle seams","Griffnähte"]])
