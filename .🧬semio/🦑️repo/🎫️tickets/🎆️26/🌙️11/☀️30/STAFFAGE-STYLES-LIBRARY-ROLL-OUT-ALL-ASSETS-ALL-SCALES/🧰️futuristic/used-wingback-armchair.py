"""🪑 A high wing chair and matching footstool share a single moving blanket."""
from plant_studio import Plant
s=Plant("used-wingback-armchair","velour-cotton","velour-faded","🛋️furniture")
s.cut("""
crystal blanket blanket V@moving-blanket|-.05 1.45 0 .012 -.50 .50 .015 .13|-.05 1.45 0 .016 -.50 .50 .019 .16|-.05 1.45 0 .021 -.50 .50 .025 .19|-.05 1.45 0 .027 -.50 .50 .032 .23
crystal frame frame D|.07 .85 .162 .31 -.39 .39 .048 .14|.07 .85 .162 .314 -.39 .39 .057 .17|.07 .85 .162 .321 -.39 .39 .069 .20|.07 .85 .162 .332 -.39 .39 .083 .23
crystal frame arm-r H|.13 .85 .309 .637 -0.39 -0.27 .039 .14|.13 .85 .303 .637 -0.39 -0.27 .047 .17|.13 .85 .295 .637 -0.39 -0.27 .057 .20|.13 .85 .281 .637 -0.39 -0.27 .069 .23
sail back wing-r O@velour-faded|-0.39 -0.27 .045 .62 .235 .696 .382 .894 .32 .997 .117 1.066 .065 .958|-0.39 -0.27 .045 .62 .235 .696 .382 .894 .32 .997 .117 1.069 .065 .958|-0.39 -0.27 .045 .62 .235 .696 .382 .894 .32 .997 .117 1.073 .065 .958|-0.39 -0.27 .045 .62 .235 .696 .382 .894 .32 .997 .117 1.079 .065 .958
crystal leg-front front-leg-r H@beech-stained|.717 .763 .012 .167 -.353 -.307 .01 .14|.717 .763 .012 .167 -.353 -.307 .013 .17|.717 .763 .012 .167 -.353 -.307 .016 .20|.717 .763 .012 .167 -.353 -.307 .02 .23
crystal leg-rear rear-leg-r H@beech-stained|.065 .129 .01 .167 -.353 -.307 .012 .14|.065 .129 .01 .167 -.353 -.307 .015 .17|.065 .129 .01 .167 -.353 -.307 .018 .20|.065 .129 .01 .167 -.353 -.307 .022 .23
crystal frame arm-l H|.13 .85 .309 .637 0.27 0.39 .039 .14|.13 .85 .303 .637 0.27 0.39 .047 .17|.13 .85 .295 .637 0.27 0.39 .057 .20|.13 .85 .281 .637 0.27 0.39 .069 .23
sail back wing-l O@velour-faded|0.27 0.39 .045 .62 .235 .696 .382 .894 .32 .997 .117 1.066 .065 .958|0.27 0.39 .045 .62 .235 .696 .382 .894 .32 .997 .117 1.069 .065 .958|0.27 0.39 .045 .62 .235 .696 .382 .894 .32 .997 .117 1.073 .065 .958|0.27 0.39 .045 .62 .235 .696 .382 .894 .32 .997 .117 1.079 .065 .958
crystal leg-front front-leg-l H@beech-stained|.717 .763 .012 .167 .307 .353 .01 .14|.717 .763 .012 .167 .307 .353 .013 .17|.717 .763 .012 .167 .307 .353 .016 .20|.717 .763 .012 .167 .307 .353 .02 .23
crystal leg-rear rear-leg-l H@beech-stained|.065 .129 .01 .167 .307 .353 .012 .14|.065 .129 .01 .167 .307 .353 .015 .17|.065 .129 .01 .167 .307 .353 .018 .20|.065 .129 .01 .167 .307 .353 .022 .23
sail back back-core H|-.312 .312 .069 .162 .218 .177 .193 .731 .147 1.066 .102 1.112 .025 1.10 .005 1.031 .053 .684|-.315 .315 .069 .162 .218 .177 .193 .731 .147 1.066 .102 1.112 .025 1.10 .005 1.031 .053 .684|-.32 .32 .069 .162 .218 .177 .193 .731 .147 1.066 .102 1.112 .025 1.10 .005 1.031 .053 .684|-.327 .327 .069 .162 .218 .177 .193 .731 .147 1.066 .102 1.112 .025 1.10 .005 1.031 .053 .684
crystal seat seat L|.22 .812 .307 .455 -.265 .265 .042 .14|.22 .812 .303 .455 -.265 .265 .049 .17|.22 .812 .297 .455 -.265 .265 .06 .20|.22 .812 .287 .455 -.265 .265 .072 .23
crystal stool stool-pad C|.90 1.30 .296 .410 -.25 .25 .041 .14|.90 1.30 .29 .410 -.25 .25 .048 .17|.90 1.30 .281 .410 -.25 .25 .057 .20|.90 1.30 .268 .410 -.25 .25 .068 .23
crystal stool stool-legs-a H@beech-stained|.925 .966 .012 .311 -.22 .22 .012 .14|.925 .971 .012 .311 -.22 .22 .016 .17|.925 .977 .012 .311 -.22 .22 .020 .20|.925 .985 .012 .311 -.22 .22 .025 .23
crystal stool stool-legs-b H@beech-stained|1.234 1.275 .012 .311 -.22 .22 .012 .14|1.229 1.275 .012 .311 -.22 .22 .016 .17|1.223 1.275 .012 .311 -.22 .22 .020 .20|1.215 1.275 .012 .311 -.22 .22 .025 .23
""")
s.finish(["A high wing chair and matching footstool share a single moving blanket.","Ein hoher Ohrensessel und sein Fußhocker stehen auf einer gemeinsamen Umzugsdecke.","Two projecting wings wrap the back while the low stool stands in front.","Zwei vorstehende Ohren fassen die Rückenlehne ein, der niedrige Hocker steht davor."],[["Separate wings and footstool","Getrennte Ohren und Fußhocker","Brass tacks","Messingnägel"],["Wide arms over short legs","Breite Armlehnen über kurzen Beinen","Velour pile","Veloursflor"],["High central back and wings","Hoher Mittelrücken und Ohren","Upholstery seams","Polsternähte"],["Tall chair beside low stool","Hoher Sessel neben niedrigem Hocker","Glide caps","Gleiterkappen"]])
