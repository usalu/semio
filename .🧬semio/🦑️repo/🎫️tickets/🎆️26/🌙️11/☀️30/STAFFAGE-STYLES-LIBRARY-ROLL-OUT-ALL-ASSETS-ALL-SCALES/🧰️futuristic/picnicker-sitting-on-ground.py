"""🔷 A cross-legged picnicker eats a faceted apple on a chamfered thermal mat."""
from measured_plates import Model
s=Model("picnicker-sitting-on-ground","flannel")
s.draw("""
box torso insulated-shirt H |-66 -124 472 118 68 193|-67 -124 471 118 74 194|-68 -123 470 119 83 194|-68 -123 470 119 92 195
box pelvis hips D |-85 -96 115 131 43 171|-85 -96 114 130 49 172|-85 -96 114 131 54 173|-85 -96 114 131 59 174
bar neck collar D |-56 86 60 60|-57 87 61 61|-58 87 62 61|-
side head faceplate L |-85 85 -124 -51 -60 -117 82 -124 168 -61 171 43 103 85 -55 87 -124 38|-86 86 -125 -49 -55 -118 87 -124 169 -57 172 49 98 86 -51 87 -125 40|-87 87 -126 -46 -50 -119 92 -124 170 -53 172 52 95 86 -48 87 -126 42|-87 87 -126 -43 -45 -120 97 -124 171 -49 172 55 91 87 -45 87 -126 44
side head sunvisor C |-87 87 7 -122 84 -125 105 -103 53 -81 1 -93|-88 88 0 -122 88 -125 113 -100 51 -76 -4 -89|-89 89 -7 -123 92 -125 119 -96 48 -71 -9 -86|-
tube upper-arm* overshirt* H |.93 -55 56 74 60 362 42|.94 -56 57 362 43|.94 -57 58 362 44|.95 -58 58 362 45
box forearm* undersleeve* L |-46 -42 241 43 30 42|-47 -43 240 43 33 43|-48 -43 240 43 36 43|-48 -43 240 43 39 43
box hand* palm* D |-4 -20 143 49 19 39|-4 -20 144 49 23 40|-4 -19 145 50 26 40|-4 -18 145 50 28 41
tube thigh* denim* H |.93 -75 85 48 90 473 57|.94 -76 86 473 58|.95 -77 88 473 59|.95 -77 89 473 60
box shank* jeans* D |-58 -68 411 65 43 56|-59 -68 410 66 48 56|-60 -68 410 66 52 57|-60 -68 410 66 57 57
floor foot* boot* H |-49 49 -73 -237 130 -237 145 -213 87 -156 -5 -120 -61 -148|-50 50 -74 -237 131 -237 144 -211 82 -155 -8 -119 -62 -149|-50 50 -74 -237 194 -237 205 -211 116 -156 -9 -117 -63 -149|-50 50 -74 -237 193 -237 205 -210 111 -154 -11 -115 -63 -149
box toe* toe* L |-6 0 79 60 11 50|-6 0 80 61 15 51|-|-
top blanket mat D |0 5 -500 -561 -463 -600 860 -600 900 -558 900 559 859 600 -465 600 -500 561|0 6 -500 -553 -451 -600 849 -600 900 -548 900 548 847 600 -452 600 -500 552|0 6 -500 -542 -439 -600 839 -600 900 -539 900 537 837 600 -441 600 -500 543|0 6 -500 -528 -426 -600 825 -600 900 -527 900 526 825 600 -427 600 -500 529
top blanket induction-edge C |5 8 -463 -582 848 -582 872 -559 -444 -559|6 10 -449 -581 840 -581 865 -552 -429 -552|6 11 -438 -579 825 -579 857 -544 -412 -544|6 11 -425 -576 810 -576 853 -524 -391 -524
top blanket charge-port M |5 9 -404 501 -310 501 -296 515 -307 536 -405 536|-|-|-
box apple fruit L |-37 -38 38 37 15 36|-37 -38 38 37 18 37|-37 -38 38 37 21 37|-37 -38 38 37 24 37
bar apple stem D |29 45 4 4|31 43 5 5|-|-
bar forearm* cinch* D |158 194 46 43|155 198 47 44|-|-
""",{"blanket":"wool-blanket","apple":"apple","thigh":"denim","shank":"denim","foot":"leather","toe":"leather"})
s.write(["A cross-legged picnicker eats a faceted apple on a chamfered thermal mat.","Eine im Schneidersitz sitzende Person isst einen facettierten Apfel auf einer abgeschrägten Wärmematte."],["One hand lifts the fruit while the glowing mat extends beyond both knees.","Eine Hand hebt den Apfel, die leuchtende Matte ragt über beide Knie hinaus."],[["The mat has a separate charging port and the fruit has a short stem.","Die Matte besitzt einen Ladeanschluss und der Apfel einen kurzen Stiel.","Fabric fibres.","Textilfasern."],["A single induction stripe traces the mat and the apple keeps its stem.","Ein Induktionsstreifen zeichnet die Matte nach, der Apfel behält seinen Stiel.","Charging port.","Ladeanschluss."],["The knees and boots remain articulated above the broad mat.","Knie und Stiefel bleiben über der breiten Matte beweglich.","Apple stalk.","Apfelstiel."],["The broad mat and bright edge frame the seated pose.","Breite Matte und Leuchtkante rahmen die Sitzhaltung.","Independent toe caps and visor.","Separate Schuhkappen und Visier."]])
