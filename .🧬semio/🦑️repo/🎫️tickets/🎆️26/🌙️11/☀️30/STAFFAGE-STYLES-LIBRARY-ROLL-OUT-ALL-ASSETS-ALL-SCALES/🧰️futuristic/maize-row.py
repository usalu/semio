"""🌿 A row of maize sends angular leaf banners out from tasselled canes."""
from plant_studio import Plant
s=Plant("maize-row","maize-stalk","maize-leaf")
s.cut("""
cross ridge furrow D@ridge-soil |-.20 .20 0 -.70 .08 -.61 .10 .60 0 .70|-.205 .205 0 -.70 .09 -.60 .11 .58 0 .70|-.21 .21 0 -.70 .10 -.58 .12 .56 0 .70|-.22 .22 0 -.70 .12 -.54 .14 .52 0 .70
turn stalk-1-lo west-cane H |1 0 .024 2.16 .015|1 0 .028 2.17 .018|1 0 .033 2.18 .021|1 0 .040 2.20 .026
turn stalk-2-lo rear-cane L |1 0 .022 2.15 .015|1 0 .026 2.16 .018|1 0 .031 2.18 .021|1 0 .038 2.20 .026
turn stalk-3-lo third-cane H |1 0 .023 2.15 .014|1 0 .027 2.16 .017|1 0 .032 2.18 .020|-
turn stalk-4-lo fourth-cane L |1 0 .022 2.15 .014|1 0 .026 2.16 .017|1 0 .031 2.18 .020|-
turn stalk-5-lo east-cane H |1 0 .024 2.16 .015|1 0 .028 2.17 .018|1 0 .033 2.18 .021|1 0 .040 2.20 .026
turn stalk-6-lo front-cane L |1 0 .023 2.16 .015|1 0 .027 2.17 .018|1 0 .032 2.18 .021|1 0 .039 2.20 .026
blade leaf-1-4 west-banner O |-.01 .022 .34 .068 .85 .012 .022|-.02 .026 .33 .075 .85 .017 .025|-.03 .031 .31 .083 .85 .022 .029|-.04 .038 .29 .095 .85 .029 .034
blade leaf-1-7 west-return V |-.01 .018 .22 .056 .55 .010 .019|-.02 .022 .21 .063 .56 .015 .023|-.03 .027 .20 .071 .57 .020 .027|-.04 .034 .18 .081 .58 .026 .033
blade leaf-2-4 rear-banner V |-.01 .021 .35 .067 .85 .012 .022|-.02 .025 .33 .073 .85 .017 .025|-.03 .030 .31 .082 .85 .022 .029|-.04 .037 .29 .093 .85 .029 .034
blade leaf-2-5 rear-return O |-.01 .021 .32 .064 .80 .011 .021|-.02 .025 .31 .071 .80 .016 .024|-.03 .030 .30 .079 .81 .021 .028|-.04 .037 .28 .090 .82 .028 .033
blade leaf-3-2 middle-west V |-.01 .019 .29 .058 .70 .011 .019|-.02 .023 .28 .066 .71 .016 .022|-.03 .028 .27 .074 .72 .021 .026|-
blade leaf-3-7 middle-tip O |-.01 .017 .22 .052 .55 .010 .018|-.02 .021 .21 .059 .56 .014 .021|-|-
blade leaf-4-3 middle-forward O |-.01 .020 .32 .062 .80 .012 .020|-.02 .024 .31 .069 .80 .017 .024|-.03 .029 .30 .077 .81 .022 .028|-
blade leaf-4-8 high-return V |-.01 .017 .18 .047 .38 .010 .017|-.02 .021 .17 .054 .39 .014 .020|-|-
blade leaf-5-3 east-banner O |-.01 .020 .32 .065 .80 .012 .021|-.02 .024 .31 .072 .80 .017 .025|-.03 .029 .30 .080 .80 .022 .029|-.04 .036 .28 .092 .80 .029 .034
blade leaf-5-6 east-return V |-.01 .019 .28 .059 .70 .011 .019|-.02 .023 .27 .066 .71 .016 .022|-.03 .028 .26 .074 .72 .021 .026|-.04 .035 .24 .085 .73 .028 .031
blade leaf-6-4 forward-banner V |-.01 .021 .34 .067 .85 .012 .022|-.02 .025 .33 .074 .85 .017 .025|-.03 .030 .31 .082 .85 .022 .029|-.04 .037 .29 .094 .85 .029 .034
blade leaf-6-7 forward-return O |-.01 .017 .22 .054 .55 .011 .019|-.02 .021 .21 .061 .56 .015 .022|-.03 .026 .20 .069 .57 .020 .026|-.04 .033 .18 .080 .58 .027 .031
turn ear-1 west-ear O@maize-husk |.8 0 .017 .10 .044 .19 .042 .27 .012|.84 0 .021 .10 .05 .19 .047 .28 .016|.88 -.01 .026 .10 .057 .20 .053 .29 .021|.94 -.02 .032 .09 .065 .21 .061 .30 .027
turn ear-5 east-ear O@maize-husk |.82 0 .016 .10 .043 .19 .041 .27 .011|.86 0 .02 .10 .049 .19 .046 .28 .015|.90 -.01 .025 .10 .056 .20 .052 .29 .020|.96 -.02 .032 .09 .065 .21 .060 .30 .026
turn tassel-1 tassel-one M@maize-tassel |1 0 .022 .15 .082 .35 .009|1 0 .026 .15 .088 .35 .013|1 -.01 .032 .14 .095 .35 .018|1 -.02 .04 .13 .10 .35 .023
turn tassel-2 tassel-two V@maize-tassel |1 0 .021 .16 .078 .35 .008|1 0 .025 .15 .085 .35 .012|1 -.01 .030 .14 .092 .35 .016|1 -.02 .038 .13 .10 .35 .022
turn tassel-3 tassel-three O@maize-tassel |1 0 .021 .15 .08 .35 .009|1 0 .025 .15 .087 .35 .013|1 -.01 .031 .14 .094 .35 .017|-
turn tassel-4 tassel-four M@maize-tassel |1 0 .021 .16 .079 .35 .008|1 0 .025 .15 .086 .35 .012|1 -.01 .031 .14 .093 .35 .017|-
turn tassel-5 tassel-five V@maize-tassel |1 0 .022 .15 .081 .35 .009|1 0 .026 .15 .088 .35 .013|1 -.01 .032 .14 .095 .35 .018|1 -.02 .040 .13 .10 .35 .023
turn tassel-6 tassel-six M@maize-tassel |1 0 .021 .16 .078 .35 .008|1 0 .025 .15 .085 .35 .012|1 -.01 .030 .14 .093 .35 .017|1 -.02 .038 .13 .10 .35 .022
""")
s.finish(["A row of maize sends angular leaf banners out from tasselled canes.","Eine Maisreihe trägt eckige Blattfahnen an Stängeln mit endständigen Rispen.","The short soil ridge lies beneath tall straight stalks with projecting ears.","Der kurze Erdwall liegt unter hohen geraden Stängeln mit auskragenden Kolben."],[["Six tassels, two ears and alternating leaf blades.","Sechs Rispen, zwei Kolben und wechselnde Blattspreiten.","Individual kernels.","Einzelne Körner."],["The jointed leaves alternate along each stalk.","Gegliederte Blätter wechseln an jedem Stängel.","Tassel hairs.","Rispenhaare."],["Outer leaves spread beyond the ridge.","Äußere Blätter ragen über den Erdwall.","Two small inner leaves.","Zwei kleine Innenblätter."],["Four canes carry opposing leaves and four tassels.","Vier Stängel tragen gegenständige Blätter und vier Rispen.","Two interior canes.","Zwei innere Stängel."]])
