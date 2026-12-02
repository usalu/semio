"""🌿 A squat hawthorn throws two hooked thorn shields around a broad, low canopy."""
from plant_studio import Plant
s=Plant("hawthorn","hawthorn-bark","hawthorn-leaf-shade")
s.cut("""
turn root-plate gnarled-foot D |.93 0 .32 .18 .27 .40 .17|.95 0 .34 .20 .29 .43 .18|.97 0 .37 .24 .31 .46 .20|1 0 .40 .29 .33 .51 .23
turn trunk stock H |1 -.04 .17 .98 .13|1 -.06 .19 1.01 .15|1 -.09 .21 1.05 .17|1 -.12 .24 1.11 .20
beam limb-1 right-tine H |0 3.08 0 .79 .14 .056 .082|-.03 3.13 0 .82 .16 .065 .094|-.06 3.2 0 .86 .18 .078 .108|-.11 3.28 0 .91 .21 .092 .125
beam limb-4 left-tine L |0 3.14 0 -.28 .15 .056 .08|-.03 3.19 0 -.31 .17 .068 .096|-.07 3.25 0 -.35 .19 .08 .11|-.12 3.33 0 -.40 .22 .095 .13
beam limb-5 rear-tine H |0 1.84 0 -2.35 .13 .05 .078|-.03 1.89 0 -2.38 .15 .063 .09|-.07 1.95 0 -2.42 .17 .075 .104|-.12 2.03 0 -2.48 .20 .09 .121
beam limb-7 high-tine H |0 3.54 0 1.04 .14 .05 .081|-.03 3.61 0 1.08 .16 .062 .094|-.07 3.68 0 1.12 .18 .075 .11|-.12 3.78 0 1.18 .21 .091 .13
sail fol-1 right-thorn O |-.78 1.89 1.02 2.04 2.43 1.17 3.20 2.78 2.83 3.05 3.15 4.45 2.34 4.87 1.39 3.95|-.82 1.94 .96 1.99 2.44 1.13 3.20 2.78 2.82 3.05 3.15 4.49 2.34 4.92 1.33 3.98|-.88 2.02 .88 1.93 2.46 1.08 3.20 2.78 2.81 3.04 3.16 4.55 2.34 4.98 1.25 4.03|-.96 2.12 .78 1.86 2.48 1.01 3.20 2.79 2.8 3.03 3.16 4.62 2.34 5.06 1.16 4.09
sail fol-4 left-thorn V |-2.43 .78 -3.20 2.74 -2.32 1.17 -1.01 2.08 -1.36 4.01 -2.33 4.87 -3.13 4.42 -2.82 3.05|-2.48 .82 -3.20 2.74 -2.33 1.13 -.95 2.03 -1.30 4.05 -2.33 4.92 -3.14 4.47 -2.81 3.05|-2.54 .88 -3.20 2.74 -2.35 1.08 -.87 1.97 -1.22 4.10 -2.33 4.98 -3.14 4.53 -2.80 3.04|-2.63 .96 -3.20 2.75 -2.37 1.01 -.77 1.90 -1.13 4.17 -2.33 5.06 -3.15 4.60 -2.79 3.03
crystal fol-2 front-shield O |-.78 2.46 1.17 4.87 1.0 3.0 .71 .18|-.83 2.52 1.12 4.92 .94 3 .79 .21|-.9 2.60 1.06 4.99 .86 3.01 .87 .23|-1 2.70 .98 5.08 .75 3.01 .97 .25
crystal fol-5 back-shield V |-2.46 .78 1.17 4.87 -3 -1.0 .69 .18|-2.52 .84 1.12 4.92 -3 -.94 .77 .21|-2.60 .92 1.06 4.99 -3.01 -.86 .85 .23|-2.70 1.03 .98 5.08 -3.01 -.75 .96 .25
crystal fol-3 front-left O |-3.0 -.18 1.28 4.75 .23 2.88 .76 .17|-3.03 -.12 1.22 4.81 .18 2.93 .84 .20|-3.07 -.05 1.15 4.90 .12 2.99 .92 .23|-
crystal fol-7 crown O |-2.53 2.53 4.35 6.00 -2.38 2.38 .61 .17|-2.59 2.59 4.29 6.00 -2.44 2.44 .68 .19|-2.66 2.66 4.21 6.00 -2.52 2.52 .75 .22|-2.77 2.77 4.10 6.00 -2.63 2.63 .84 .25
sail limb-4 lit-spur C |-.11 -.04 -.80 1.90 -1.19 2.87 -1.07 2.04 -.88 1.78|-.13 -.03 -.77 1.87 -1.21 2.91 -1.06 2.01 -.86 1.74|-.15 -.02 -.73 1.83 -1.24 2.96 -1.05 1.97 -.83 1.69|-
""")
s.finish(["A squat hawthorn throws two hooked thorn shields around a broad, low canopy.","Ein gedrungener Weißdorn trägt zwei hakenförmige Dornschilde um eine breite niedrige Krone.","A short crooked trunk holds four tines below a flattened crown cap.","Ein kurzer krummer Stamm trägt vier Zinken unter einer abgeflachten Kronenkappe."],[["Separate glass thorn hooks and a bright short spur.","Getrennte gläserne Dornhaken und heller Kurztrieb.","Individual haws.","Einzelfrüchte."],["The hooks flank a stepped central cap.","Die Haken flankieren eine gestufte Mittelkappe.","Tiny twigs.","Feine Zweige."],["Four tines remain below the broad shields.","Vier Zinken bleiben unter den breiten Schilden.","Bark fissures.","Borkenrisse."],["Two hooked faces flank the foreground and rear shields.","Zwei Hakenflächen flankieren Vorder- und Rückschild.","Front-left panel and fine spur.","Linke Vorderplatte und Kurztrieb."]])
