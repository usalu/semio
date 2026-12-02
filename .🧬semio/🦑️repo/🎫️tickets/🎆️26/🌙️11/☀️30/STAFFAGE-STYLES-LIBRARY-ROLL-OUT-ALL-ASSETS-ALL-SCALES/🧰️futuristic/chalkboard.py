"""🪑 A sliding chalkboard leaf runs beneath a luminous rail over a full-width tray."""
from plant_studio import Plant
s=Plant("chalkboard","enamel-board","aluminium-frame","🪑️objects")
s.cut("""
crystal frame screen H|-2 2 .062 1.26 .006 .040 .014 .13|-2 2 .06 1.26 .004 .040 .018 .16|-2 2 .058 1.26 .002 .040 .024 .19|-2 2 .055 1.26 0 .040 .031 .23
crystal leaf leaf V@enamel-board|-2 0 .06 1.223 -.015 .005 .008 .13|-2 0 .06 1.223 -.017 .005 .010 .16|-2 0 .06 1.223 -.019 .005 .014 .19|-2 0 .06 1.223 -.022 .005 .018 .23
crystal frame runner C|-2 2 1.216 1.26 -.016 .04 .012 .14|-2 2 1.211 1.26 -.016 .04 .015 .17|-2 2 1.203 1.26 -.016 .04 .019 .20|-2 2 1.191 1.26 -.016 .04 .024 .23
crystal tray tray L|-2 2 0 .06 -.04 .032 .014 .14|-2 2 0 .06 -.04 .032 .017 .17|-2 2 0 .06 -.04 .032 .021 .20|-2 2 0 .06 -.04 .032 .025 .23
crystal tray chalk C@chalk|-.86 -.67 .059 .075 -.033 -.012 .005 .14|-.86 -.67 .059 .075 -.033 -.012 .007 .17|-|-
crystal tray eraser O@sponge|.56 .73 .06 .104 -.035 -.004 .008 .14|.56 .73 .06 .104 -.035 -.004 .01 .17|-|-
""")
s.finish(["A sliding chalkboard leaf runs beneath a luminous rail over a full-width tray.","Ein verschiebbarer Tafelflügel läuft unter einer leuchtenden Schiene über einer durchgehenden Ablage.","The writing surface is wide and shallow with the moving half in front.","Die Schreibfläche ist breit und flach, die bewegliche Hälfte liegt davor."],[["Sliding leaf, chalk and eraser","Schiebeflügel, Kreide und Schwamm","Chalk dust","Kreidestaub"],["Full-width tray and rail","Durchgehende Ablage und Schiene","Frame screws","Rahmenschrauben"],["Overlapping writing fields","Überlagerte Schreibflächen","Loose accessories","Lose Zubehörteile"],["Wide panel and bright header","Breite Tafel und heller Oberholm","Writing traces","Schriftspuren"]])
