"""🧊 Bundled reclaimed rafters with a loose outer member"""
from plant_studio import Plant
s=Plant("reclaimed-rafter-bundle","reclaimed-softwood","polyester-sling","🧱️components")
s.cut("""
crystal bundle lower H|0 4.5 .07 .264 -.40 .4 .021 .15|0 4.5 .07 .264 -.40 .4 .028 .15|0 4.5 .07 .264 -.40 .4 .036 .15|0 4.5 .07 .264 -.40 .4 .045 .15
crystal bundle upper-front L|0 4.5 .26 .48 -.4 .031 .021 .17|0 4.5 .26 .48 -.4 .031 .027 .17|0 4.5 .26 .48 -.4 .031 .034 .17|0 4.5 .26 .48 -.4 .031 .042 .17
crystal bundle upper-middle H|.019 4.48 .264 .453 .025 .215 .018 .16|.019 4.48 .264 .453 .025 .215 .018 .16|.019 4.48 .264 .453 .025 .215 .018 .16|.019 4.48 .264 .453 .025 .215 .018 .16
crystal rafter loose-rafter L|0 4.5 .29 .45 .223 .303 .017 .18|0 4.5 .29 .45 .223 .303 .017 .18|0 4.5 .29 .45 .223 .303 .017 .18|0 4.5 .29 .45 .223 .303 .017 .18
crystal bundle upper-edge D|.025 4.478 .265 .472 .314 .395 .018 .17|.025 4.478 .265 .472 .314 .395 .018 .17|.025 4.478 .265 .472 .314 .395 .018 .17|.025 4.478 .265 .472 .314 .395 .018 .17
crystal bearer-a batten-a D@yard-softwood|.9 1 0 .10 -.5 .5 .014 .15|.9 1 0 .10 -.5 .5 .014 .15|.9 1 0 .10 -.5 .5 .014 .15|.9 1 0 .10 -.5 .5 .014 .15
crystal bearer-b batten-b D@yard-softwood|3.5 3.6 0 .10 -.5 .5 .014 .15|3.5 3.6 0 .10 -.5 .5 .014 .15|3.5 3.6 0 .10 -.5 .5 .014 .15|3.5 3.6 0 .10 -.5 .5 .014 .15
crystal sling-a sling-a C|1.15 3.25 .443 .473 -.015 .015 .006 .15|1.15 3.25 .443 .473 -.015 .015 .006 .15|1.15 3.25 .443 .473 -.015 .015 .006 .15|1.15 3.25 .443 .473 -.015 .015 .006 .15
crystal sling-b sling-b O|1.275 3.35 .473 .503 -.015 .015 .006 .15|1.275 3.35 .473 .503 -.015 .015 .006 .15|1.275 3.35 .473 .503 -.015 .015 .006 .15|1.275 3.35 .473 .503 -.015 .015 .006 .15
""")
s.finish(["Bundled reclaimed rafters with a loose outer member","Geborgene Sparren mit losem Außenholz","Two layered rows between crosswise bearers and lifting slings","Zwei Stapellagen zwischen Querauflagern und Hebeschlingen"],[["Separate loose rafter","Separater loser Sparren","Split fibres","Gespaltene Fasern"],["Twin sling strips","Zwei Gurtschlingen","Strap stitching","Gurtnähte"],["Wider upper timbers","Breitere obere Hölzer","Nail rust","Nagelrost"],["Heavy lower bundle facets","Kräftige untere Stapelfasen","Sawn end marks","Sägespuren"]])
