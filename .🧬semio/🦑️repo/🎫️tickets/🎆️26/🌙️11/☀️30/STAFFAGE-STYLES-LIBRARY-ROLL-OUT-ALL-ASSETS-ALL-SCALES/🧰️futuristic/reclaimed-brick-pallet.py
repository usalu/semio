"""🧊 Banded pallet of recovered brick"""
from plant_studio import Plant
s=Plant("reclaimed-brick-pallet","clay-brick-reclaimed","pet-strap","🧱️components")
s.cut("""
crystal pallet skid D@pallet-softwood|0 1.2 0 .144 -.4 .4 .022 .16|0 1.2 0 .144 -.4 .4 .028 .16|0 1.2 0 .144 -.4 .4 .034 .16|0 1.2 0 .144 -.4 .4 .042 .16
crystal stack bottom-set H|.08 1.12 .144 .404 -.39 .39 .018 .16|.08 1.12 .144 .404 -.39 .39 .018 .16|.08 1.12 .144 .404 -.39 .39 .018 .16|.08 1.12 .144 .404 -.39 .39 .018 .16
crystal stack middle-set L|.092 1.103 .404 .664 -.391 .388 .023 .16|.092 1.103 .404 .664 -.391 .388 .023 .16|.092 1.103 .404 .664 -.391 .388 .023 .16|.092 1.103 .404 .664 -.391 .388 .023 .16
crystal stack upper-set H|.081 1.12 .664 .924 -.388 .39 .019 .16|.081 1.12 .664 .924 -.388 .39 .019 .16|.081 1.12 .664 .924 -.388 .39 .019 .16|.081 1.12 .664 .924 -.388 .39 .019 .16
crystal course-03 upper-row L|.081 1.11 .924 .989 -.36 .36 .01 .17|.081 1.11 .924 .989 -.36 .36 .01 .17|.081 1.11 .924 .989 -.36 .36 .01 .17|.081 1.11 .924 .989 -.36 .36 .01 .17
crystal layer-14 cross-row D|.12 1.08 .989 1.054 -.39 .39 .011 .17|.12 1.08 .989 1.054 -.39 .39 .011 .17|.12 1.08 .989 1.054 -.39 .39 .011 .17|.12 1.08 .989 1.054 -.39 .39 .011 .17
crystal course-10 top-course H|.092 1.117 1.054 1.119 -.36 .36 .01 .15|.092 1.117 1.054 1.119 -.36 .36 .01 .15|.092 1.117 1.054 1.119 -.36 .36 .01 .15|.092 1.117 1.054 1.119 -.36 .36 .01 .15
crystal layer-16 top L|.12 1.08 1.119 1.187 -.39 .39 .011 .17|.12 1.08 1.119 1.187 -.39 .39 .011 .17|.12 1.08 1.119 1.184 -.39 .39 .011 .17|.12 1.08 1.119 1.184 -.39 .39 .011 .17
crystal straps binding C|.076 1.124 .411 .434 -.394 .394 .005 .17|.076 1.124 .411 .434 -.394 .394 .005 .17|.076 1.124 .411 .434 -.394 .394 .005 .17|.076 1.124 .411 .434 -.394 .394 .005 .17
crystal straps upper-binding C|.076 1.124 .911 .941 -.394 .394 .007 .17|.076 1.124 .911 .941 -.394 .394 .007 .17|.076 1.124 .911 .941 -.394 .394 .007 .17|.076 1.124 .911 .941 -.394 .394 .007 .17
""")
s.finish(["Banded pallet of recovered brick","Gebänderter Stapel wiedergewonnener Ziegel","Staggered top courses rest on a broad timber skid","Versetzte obere Lagen auf breitem Holzschlitten"],[["Distinct upper courses","Getrennte obere Lagen","Surface chips","Oberflächenabplatzungen"],["Two retaining straps","Zwei Haltebänder","Mortar residue","Mörtelreste"],["Lower top course","Niedrigere oberste Lage","Strap buckles","Bandverschlüsse"],["Wide skid corners","Breite Kufenecken","Nail heads","Nagelköpfe"]])
