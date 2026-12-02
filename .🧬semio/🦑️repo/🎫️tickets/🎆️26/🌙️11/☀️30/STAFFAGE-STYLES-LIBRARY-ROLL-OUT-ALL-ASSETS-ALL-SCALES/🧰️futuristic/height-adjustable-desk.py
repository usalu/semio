"""🧊 A lift desk carries a tilted display above a long top on two telescoping columns."""
from plant_studio import Plant
s=Plant("height-adjustable-desk","steel-desk","display-glass","🛋️furniture")
s.cut("""
crystal foot-left left-foot D |.209 .291 0 .047 -.35 .35 .012 .14|.207 .293 0 .050 -.35 .35 .015 .17|.203 .297 0 .056 -.35 .35 .018 .20|.197 .303 0 .065 -.35 .35 .022 .23
crystal foot-right right-foot D |1.309 1.391 0 .047 -.35 .35 .012 .14|1.307 1.393 0 .050 -.35 .35 .015 .17|1.303 1.397 0 .056 -.35 .35 .018 .20|1.297 1.403 0 .065 -.35 .35 .022 .23
crystal foot-left socket-left H |.213 .287 .032 .406 -.056 .056 .015 .15|.211 .289 .03 .409 -.059 .059 .018 .17|.207 .293 .027 .415 -.063 .063 .021 .20|.202 .298 .023 .422 -.069 .069 .026 .23
crystal foot-right socket-right H |1.313 1.387 .032 .406 -.056 .056 .015 .15|1.311 1.389 .03 .409 -.059 .059 .018 .17|1.307 1.393 .027 .415 -.063 .063 .021 .20|1.302 1.398 .023 .422 -.069 .069 .026 .23
turn stage-left inner-left O@steel-desk |1.35 0 .029 .437 .027|1.35 -.004 .031 .441 .029|1.34 -.009 .034 .446 .032|1.33 -.015 .038 .452 .036
turn stage-right inner-right O@steel-desk |1.35 0 .029 .437 .027|1.35 -.004 .031 .441 .029|1.34 -.009 .034 .446 .032|1.33 -.015 .038 .452 .036
turn column-left upper-left L |1.52 0 .034 .492 .039 .54 .046|1.50 -.004 .036 .495 .041 .542 .048|1.47 -.009 .039 .499 .044 .545 .051|1.44 -.016 .043 .504 .048 .550 .055
turn column-right upper-right L |1.52 0 .034 .492 .039 .54 .046|1.50 -.004 .036 .495 .041 .542 .048|1.47 -.009 .039 .499 .044 .545 .051|1.44 -.016 .043 .504 .048 .550 .055
crystal top worktop H@particleboard-laminate |0 1.6 .681 .711 -.4 .4 .012 .11|0 1.6 .677 .713 -.4 .4 .015 .14|0 1.6 .670 .717 -.4 .4 .02 .17|0 1.6 .660 .721 -.4 .4 .027 .20
crystal top rail D |.21 1.39 .60 .682 -.065 .065 .018 .15|.207 1.393 .596 .683 -.071 .071 .022 .17|.201 1.399 .59 .685 -.078 .078 .027 .19|.193 1.407 .581 .687 -.09 .09 .033 .22
crystal top stalk L |.572 .628 .702 1.028 .144 .19 .012 .14|.569 .631 .699 1.030 .141 .193 .015 .17|.563 .637 .695 1.033 .136 .198 .019 .20|.555 .645 .69 1.037 .13 .204 .023 .23
crystal screen-tilt surround D@equipment-housing |.293 .907 .812 1.18 .115 .176 .019 .14|.293 .907 .812 1.18 .112 .177 .023 .16|.293 .907 .812 1.18 .108 .178 .028 .19|.293 .907 .812 1.18 .102 .18 .034 .22
crystal screen-tilt monitor O |.309 .891 .828 1.164 .110 .121 .012 .13|.313 .887 .833 1.159 .105 .119 .015 .15|.319 .881 .839 1.153 .099 .116 .018 .18|.328 .872 .848 1.144 .091 .112 .022 .21
crystal top control-key M@equipment-housing |1.32 1.43 .654 .689 -.406 -.357 .009 .14|1.315 1.435 .65 .69 -.399 -.350 .011 .16|1.308 1.442 .644 .692 -.399 -.342 .015 .18|1.299 1.451 .635 .695 -.4 -.332 .019 .21
""")
s.finish(["A lift desk carries a tilted display above a long top on two telescoping columns.","Ein Hubtisch trägt einen neigbaren Bildschirm über einer langen Platte auf zwei Teleskopsäulen.","Two cross feet support a broad work surface and a monitor set left of center.","Zwei Querfüße tragen eine breite Arbeitsfläche und einen links der Mitte stehenden Bildschirm."],[["Separate lift stages and control key","Getrennte Hubstufen und Bedientaste","Cable sockets","Kabelbuchsen"],["Telescoping legs and beveled monitor","Teleskopbeine und gefaster Bildschirm","Key legends","Tastenbeschriftung"],["Bright monitor and two lift shafts","Heller Bildschirm und zwei Hubschäfte","Cable clips","Kabelklemmen"],["Tall display above broad desk","Hohe Anzeige über breitem Tisch","Small controls","Kleine Bedienelemente"]])
