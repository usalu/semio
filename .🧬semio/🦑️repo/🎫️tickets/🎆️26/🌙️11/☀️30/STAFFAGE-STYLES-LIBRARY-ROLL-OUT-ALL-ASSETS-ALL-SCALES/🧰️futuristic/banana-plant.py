"""🌿 A sheath-built banana stem carries broad, jointed holographic paddles and a bright central cigar leaf."""
from plant_studio import Plant
s=Plant("banana-plant","banana-pseudostem","banana-leaf")
s.cut("""
turn root-plate basal-socket D |1 -.015 .23 .07 .29 .22 .16|1 -.016 .24 .08 .29 .23 .17|1 -.017 .25 .09 .30 .24 .18|1 -.018 .26 .10 .30 .25 .19
turn pstem-1 layered-stem H |.96 -.03 .13 .21 .14 1.59 .105|.97 -.03 .132 .25 .142 1.60 .108|.98 -.03 .134 .29 .144 1.60 .112|.99 -.03 .136 .34 .146 1.61 .116
turn pstem-2 stem-neck H |.96 -.03 .099 1.34 .073|.97 -.03 .102 1.35 .076|.98 -.03 .105 1.35 .079|.99 -.03 .108 1.36 .083
turn crown cigar C |.78 -.02 .068 .45 .079 1.22 .046 1.45 .009|.80 -.02 .070 .51 .080 1.25 .043 1.45 .011|.82 -.02 .072 .59 .082 1.45 .014|.85 -.03 .075 .68 .085 1.46 .018
turn sk1-stem sucker-east D |.91 -.02 .073 .17 .077 1.40 .041|.92 -.02 .075 .20 .079 1.40 .043|.93 -.03 .077 .24 .081 1.40 .046|.94 -.03 .080 .28 .084 1.41 .049
turn sk2-stem sucker-west H |.93 -.02 .048 .11 .052 .70 .026|.94 -.02 .050 .14 .054 .70 .028|.95 -.03 .052 .17 .056 .70 .031|.96 -.03 .055 .20 .059 .71 .034
blade lf-r1a low-petiole H |0 .045 .78 .264 1.01 .238 .042|0 .050 .75 .269 1.01 .243 .045|0 .057 .71 .276 1.02 .249 .050|0 .064 .67 .283 1.03 .255 .055
blade lf-r1b low-paddle O |-.02 .235 .31 .285 1.44 .011 .039|-.02 .241 .35 .287 1.44 .014 .043|-.025 .247 .39 .290 1.45 .017 .048|-.03 .253 .44 .294 1.46 .022 .053
blade lf-r2a west-petiole D |0 .047 .74 .268 1.01 .234 .044|0 .051 .71 .271 1.01 .24 .047|0 .058 .67 .277 1.02 .246 .052|0 .065 .63 .284 1.03 .253 .057
blade lf-r2b west-paddle V |-.02 .231 .29 .284 1.44 .012 .038|-.02 .237 .33 .287 1.44 .015 .042|-.025 .243 .38 .291 1.45 .018 .047|-.03 .250 .43 .296 1.46 .023 .052
blade lf-l1a near-petiole H |0 .044 .72 .264 1.00 .232 .040|0 .050 .68 .268 1.01 .238 .044|0 .056 .64 .274 1.02 .244 .049|0 .063 .60 .281 1.03 .251 .054
blade lf-l1b near-paddle O |-.02 .230 .28 .280 1.44 .011 .037|-.02 .236 .32 .284 1.44 .014 .041|-.025 .242 .37 .288 1.45 .018 .046|-.03 .248 .42 .292 1.46 .023 .051
blade lf-r3a high-petiole H |0 .043 .71 .271 1.00 .239 .039|0 .049 .67 .274 1.01 .245 .043|0 .056 .63 .279 1.02 .251 .048|0 .063 .59 .285 1.03 .257 .053
blade lf-r3b high-paddle O |-.02 .237 .30 .282 1.39 .012 .038|-.02 .243 .34 .286 1.39 .015 .042|-.025 .249 .38 .29 1.40 .019 .047|-.03 .255 .43 .295 1.41 .024 .052
blade lf-l2a folded-petiole D |0 .041 .70 .269 1.00 .236 .038|0 .047 .66 .273 1.01 .242 .042|0 .054 .62 .278 1.02 .248 .047|0 .061 .58 .284 1.03 .254 .052
blade lf-l2b folded-paddle V |-.02 .234 .28 .282 1.39 .011 .037|-.02 .240 .32 .286 1.39 .014 .041|-.025 .246 .36 .290 1.40 .018 .046|-.03 .252 .41 .295 1.41 .023 .051
blade lf-r4a upper-petiole H |0 .043 .69 .269 1.00 .235 .037|0 .049 .65 .273 1.01 .241 .041|0 .056 .61 .278 1.02 .247 .046|0 .063 .57 .284 1.03 .253 .051
blade lf-r4b upper-paddle O |-.02 .233 .26 .282 1.39 .011 .036|-.02 .239 .30 .286 1.39 .014 .040|-.025 .245 .35 .290 1.40 .018 .045|-.03 .251 .40 .295 1.41 .023 .050
blade lf-l3a rising-petiole V |0 .039 .65 .267 .95 .232 .035|0 .045 .61 .271 .96 .238 .039|0 .052 .57 .276 .97 .244 .044|0 .059 .53 .282 .98 .250 .049
blade lf-l3b rising-paddle O |-.02 .230 .24 .280 1.29 .010 .035|-.02 .236 .28 .284 1.29 .013 .039|-.025 .242 .33 .289 1.30 .017 .044|-.03 .248 .38 .294 1.31 .022 .049
blade lf-l4a rear-petiole H |0 .038 .62 .267 .95 .230 .034|0 .044 .59 .271 .96 .236 .038|0 .051 .55 .276 .97 .242 .043|-
blade lf-l4b rear-paddle V |-.02 .228 .23 .280 1.29 .010 .034|-.02 .234 .27 .284 1.29 .013 .038|-.025 .240 .32 .289 1.30 .017 .043|-
blade lf-r5a new-petiole H |0 .032 .60 .228 .90 .196 .031|0 .038 .56 .232 .91 .202 .035|0 .044 .52 .236 .92 .208 .039|0 .051 .48 .241 .93 .215 .044
blade lf-r5b new-paddle O |-.02 .194 .24 .232 1.09 .009 .030|-.02 .200 .28 .236 1.10 .012 .034|-.02 .206 .32 .240 1.10 .016 .038|-.03 .212 .36 .245 1.11 .020 .043
blade sa-r1a sucker-frond H |0 .024 .29 .102 .42 .084 .025|0 .028 .27 .104 .43 .087 .028|0 .033 .25 .108 .44 .091 .032|0 .038 .23 .112 .45 .095 .036
blade sa-r1b sucker-leaf O |-.01 .080 .13 .107 .61 .008 .023|-.012 .083 .15 .110 .62 .010 .026|-.014 .087 .17 .113 .63 .012 .030|-.016 .091 .19 .117 .64 .015 .034
blade sb-l1a offshoot H |0 .019 .19 .065 .28 .053 .018|0 .022 .17 .067 .29 .055 .021|0 .026 .15 .070 .30 .058 .024|0 .030 .13 .073 .31 .061 .027
blade sb-l1b offshoot-tip V |-.01 .050 .09 .068 .39 .005 .016|-.012 .053 .11 .070 .40 .007 .019|-.014 .056 .13 .073 .41 .009 .022|-.016 .059 .15 .076 .42 .011 .025
blade dl-l1a dry-petiole D |0 .026 .31 .087 .55 .074 .026|0 .030 .28 .091 .56 .078 .029|-|-
blade dl-l1b dry-blade M |-.02 .072 .18 .098 .74 .008 .019|-.02 .076 .21 .101 .75 .010 .022|-|-
""")
s.finish(["A sheath-built banana stem carries broad, jointed holographic paddles and a bright central cigar leaf.","Ein aus Scheiden gegliederter Bananenstamm trägt breite holografische Blattpaddel und ein helles gerolltes Mittelblatt.","The spreading outer leaves bend at the middle and two small shoots flank the stem.","Die ausladenden Außenblätter knicken in der Mitte, zwei kleine Schösslinge flankieren den Stamm."],[["Separate dead blade and unfolding crown leaf.","Getrenntes Trockenblatt und sich entfaltendes Kronenblatt.","Fine leaf tears.","Feine Blattrisse."],["The paired leaf plates articulate at the midrib.","Die Blattplatten knicken an der Mittelrippe.","Sheath stitching.","Scheidennähte."],["Broad paddles retain the crown spread.","Breite Paddel erhalten die Kronenbreite.","Dead lower blade.","Unteres Trockenblatt."],["The upright cigar stands above two basal shoots.","Das aufrechte Rollblatt steht über zwei Basisschösslingen.","Small rear crown leaf.","Kleines hinteres Kronenblatt."]])
