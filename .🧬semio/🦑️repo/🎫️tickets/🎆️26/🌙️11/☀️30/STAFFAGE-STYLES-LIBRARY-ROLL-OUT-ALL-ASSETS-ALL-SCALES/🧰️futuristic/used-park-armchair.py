"""🪑 Two steel side frames support a raked sheet-metal back and a shallow seat."""
from plant_studio import Plant
s=Plant("used-park-armchair","painted-steel","perforated-sheet","🛋️furniture")
s.cut("""
sail leg-front forward-r H|-.305 -.253 .533 -.001 .582 -.001 .612 .529 .566 .548 .547 .411|-.302 -.253 .533 -.001 .582 -.001 .612 .533 .566 .548 .547 .411|-.302 -.253 .533 -.001 .582 -.001 .612 .538 .566 .548 .547 .411|-.302 -.253 .533 -.001 .582 -.001 .612 .545 .566 .548 .547 .411
sail leg-rear rear-r H|-.305 -.253 .019 -.001 .063 -.001 .072 .532 .025 .545 .018 .389|-.302 -.253 .019 -.001 .063 -.001 .072 .537 .025 .545 .018 .389|-.302 -.253 .019 -.001 .063 -.001 .072 .543 .025 .545 .018 .389|-.302 -.253 .019 -.001 .063 -.001 .072 .55 .025 .545 .018 .389
crystal armrest arm-r L|.045 .558 .54 .612 -.305 -.253 .021 .14|.045 .558 .536 .612 -.302 -.253 .025 .17|.045 .558 .53 .612 -.302 -.253 .032 .20|.045 .558 .52 .612 -.302 -.253 .041 .23
sail leg-front forward-l H|.253 .305 .533 -.001 .582 -.001 .612 .529 .566 .548 .547 .411|.253 .302 .533 -.001 .582 -.001 .612 .533 .566 .548 .547 .411|.253 .302 .533 -.001 .582 -.001 .612 .538 .566 .548 .547 .411|.253 .302 .533 -.001 .582 -.001 .612 .545 .566 .548 .547 .411
sail leg-rear rear-l H|.253 .305 .019 -.001 .063 -.001 .072 .532 .025 .545 .018 .389|.253 .302 .019 -.001 .063 -.001 .072 .537 .025 .545 .018 .389|.253 .302 .019 -.001 .063 -.001 .072 .543 .025 .545 .018 .389|.253 .302 .019 -.001 .063 -.001 .072 .55 .025 .545 .018 .389
crystal armrest arm-l L|.045 .558 .54 .612 .253 .305 .021 .14|.045 .558 .536 .612 .253 .302 .025 .17|.045 .558 .53 .612 .253 .302 .032 .20|.045 .558 .52 .612 .253 .302 .041 .23
crystal seat seat O|.058 .569 .332 .4 -.268 .269 .030 .14|.058 .569 .327 .4 -.268 .269 .036 .17|.058 .569 .320 .4 -.268 .269 .045 .20|.058 .569 .31 .4 -.268 .269 .057 .23
sail back back C|-.268 .269 .057 .34 .111 .358 .054 .80 -.006 .79 -.001 .727|-.269 .27 .057 .34 .111 .358 .054 .80 -.006 .79 -.001 .727|-.27 .271 .057 .34 .111 .358 .054 .802 -.006 .79 -.001 .727|-.272 .273 .057 .34 .111 .358 .054 .802 -.006 .79 -.001 .727
crystal leg-rear lower-spine D|.022 .067 .063 .101 -.28 .28 .012 .14|.022 .067 .058 .101 -.28 .28 .015 .17|.022 .067 .05 .101 -.28 .28 .018 .20|.022 .067 .039 .101 -.28 .28 .022 .23
crystal leg-front front-spine D|.544 .59 .068 .107 -.28 .28 .012 .14|.544 .59 .063 .107 -.28 .28 .015 .17|.544 .59 .055 .107 -.28 .28 .018 .20|.544 .59 .043 .107 -.28 .28 .022 .23
""")
s.finish(["Two steel side frames support a raked sheet-metal back and a shallow seat.","Zwei Stahlseitenrahmen tragen eine geneigte Blechlehne und eine flache Sitzschale.","Long low arms bridge the front and rear standards above a broad seat.","Lange niedrige Armlehnen verbinden die Vorder- und Hinterstützen über dem breiten Sitz."],[["Side bridges and raked sheet back","Seitenbügel und geneigte Blechlehne","Perforation dots","Lochpunkte"],["Open four-leg frame","Offenes Vierbeingestell","Sticker residue","Klebereste"],["Broad arms and illuminated back","Breite Armlehnen und helle Lehne","Rust marks","Rostflecken"],["Single seat framed by side bars","Einzelsitz zwischen Seitenbügeln","Welds","Schweißnähte"]])
