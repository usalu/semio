"""🌿 Jointed miscanthus ribbons cascade under a small group of upright translucent plumes."""
from plant_studio import Plant
s=Plant("miscanthus-grass","miscanthus-culm","miscanthus-blade")
s.cut("""
turn root-plate cushion D@miscanthus-culm-mat |.96 .005 .36 .06 .44 .16 .28|.98 .005 .38 .08 .45 .17 .30|1 .005 .40 .10 .46 .18 .32|1 .005 .42 .12 .47 .20 .35
beam bl-l1a low-west O |0 .51 0 .06 .037 .031 .027|-.01 .52 0 .065 .042 .035 .031|-.02 .54 0 .07 .048 .040 .036|-.03 .56 0 .08 .055 .047 .042
beam bl-l1b west-tip V |-.03 .51 0 .32 .037 .012 .022|-.04 .51 0 .33 .042 .016 .026|-.05 .52 0 .34 .048 .020 .031|-.07 .52 0 .36 .055 .025 .037
beam bl-r1a low-east O |0 .51 0 -.06 .037 .031 .027|-.01 .52 0 -.065 .042 .035 .031|-.02 .54 0 -.07 .048 .040 .036|-.03 .56 0 -.08 .055 .047 .042
beam bl-r1b east-tip V |-.03 .51 0 -.32 .037 .012 .022|-.04 .51 0 -.33 .042 .016 .026|-.05 .52 0 -.34 .048 .020 .031|-.07 .52 0 -.36 .055 .025 .037
beam bl-l2a rear-stem V |0 .56 0 -.26 .041 .034 .026|-.01 .57 0 -.27 .046 .039 .030|-.02 .59 0 -.28 .052 .045 .035|-.04 .61 0 -.30 .06 .052 .041
beam bl-l2b rear-cascade O |-.02 .64 0 -.52 .046 .016 .025|-.03 .64 0 -.52 .051 .019 .029|-.04 .65 0 -.52 .057 .023 .034|-.06 .66 0 -.52 .064 .028 .040
beam bl-r2a near-stem V |0 .56 0 .26 .041 .034 .026|-.01 .57 0 .27 .046 .039 .030|-.02 .59 0 .28 .052 .045 .035|-.04 .61 0 .30 .06 .052 .041
beam bl-r2b near-cascade O |-.02 .64 0 .52 .046 .016 .025|-.03 .64 0 .52 .051 .019 .029|-.04 .65 0 .52 .057 .023 .034|-.06 .66 0 .52 .064 .028 .040
beam bl-l3a high-left O |0 .61 0 .30 .04 .033 .025|-.01 .62 0 .31 .045 .038 .029|-.02 .64 0 .32 .051 .044 .034|-
beam bl-l3b upper-leaf V |-.03 .74 0 .44 .043 .013 .023|-.04 .75 0 .44 .048 .017 .027|-.05 .76 0 .44 .054 .021 .032|-
beam bl-r3a high-right O |0 .61 0 -.30 .04 .033 .025|-.01 .62 0 -.31 .045 .038 .029|-.02 .64 0 -.32 .051 .044 .034|-
beam bl-r3b upper-return V |-.03 .74 0 -.44 .043 .013 .023|-.04 .75 0 -.44 .048 .017 .027|-.05 .76 0 -.44 .054 .021 .032|-
beam culm-1a outer-stem H |0 1.33 0 .18 .021 .015 .017|-.01 1.35 0 .19 .025 .018 .020|-.02 1.38 0 .20 .030 .022 .024|-.03 1.42 0 .22 .036 .027 .029
beam culm-2a high-stem H |0 1.38 0 -.38 .022 .016 .017|-.01 1.41 0 -.39 .026 .019 .020|-.02 1.44 0 -.40 .031 .023 .024|-.03 1.48 0 -.42 .037 .028 .029
beam culm-3a tall-return L |0 1.38 0 .41 .022 .016 .017|-.01 1.41 0 .42 .026 .019 .020|-.02 1.44 0 .43 .031 .023 .024|-
beam culm-4a outer-return L |0 1.33 0 -.18 .021 .015 .017|-.01 1.35 0 -.19 .025 .018 .020|-.02 1.38 0 -.20 .030 .022 .024|-.03 1.42 0 -.22 .036 .027 .029
turn plume-1 east-plume O@miscanthus-plume |.87 0 .019 .19 .084 .34 .016|.90 -.01 .023 .18 .090 .34 .020|.93 -.02 .028 .17 .097 .34 .025|.97 -.03 .034 .16 .105 .34 .031
turn plume-2 high-plume C@miscanthus-plume |.88 0 .02 .19 .086 .36 .015|.91 -.01 .024 .18 .092 .36 .019|.94 -.02 .029 .17 .099 .36 .024|.98 -.03 .035 .16 .108 .36 .030
turn plume-3 high-return O@miscanthus-plume |.86 0 .02 .18 .080 .35 .014|.89 -.01 .024 .17 .086 .35 .018|.93 -.02 .029 .16 .094 .35 .023|-
turn plume-4 west-plume V@miscanthus-plume |.87 0 .019 .18 .082 .34 .015|.90 -.01 .023 .17 .089 .34 .019|.93 -.02 .028 .16 .096 .34 .024|.97 -.03 .034 .15 .105 .34 .030
""")
s.finish(["Jointed miscanthus ribbons cascade under a small group of upright translucent plumes.","Gegliederte Chinaschilfbänder fallen unter einer kleinen Gruppe aufrechter durchscheinender Rispen ab.","Paired outer blades sweep close to the ground while the central plumes rise above them.","Gepaarte Außenblätter verlaufen bodennah, während die mittleren Rispen darüber aufragen."],[["Six leaf arcs and four flowering stems.","Sechs Blattbögen und vier Blütenhalme.","Fine plume hairs.","Feine Rispenhaare."],["Outer tips turn down beneath the plumes.","Außenspitzen biegen sich unter den Rispen herab.","Fine blade ribs.","Feine Blattrippen."],["Wider blades trace the jointed arcs.","Breitere Blätter zeichnen die gegliederten Bögen.","Fine surface lines.","Feine Oberflächenlinien."],["Four arcs frame three plume heads.","Vier Bögen rahmen drei Rispenköpfe.","Two high leaf arcs and one plume.","Zwei hohe Blattbögen und eine Rispe."]])
