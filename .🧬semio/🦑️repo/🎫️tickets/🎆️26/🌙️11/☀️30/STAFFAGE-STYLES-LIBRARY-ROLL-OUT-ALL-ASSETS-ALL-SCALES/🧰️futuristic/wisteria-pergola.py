"""🌿 Violet racemes hang from a luminous vine canopy across a four-post pergola."""
from plant_studio import Plant
s=Plant("wisteria-pergola","timber-c24","wisteria-leaf")
s.cut("""
turn post-fl near-east L |1 0 .091 2.58 .079|1 0 .100 2.61 .087|1 0 .112 2.65 .098|1 0 .128 2.71 .112
turn post-fr far-east H |1 0 .090 2.58 .078|1 0 .099 2.61 .086|1 0 .111 2.65 .097|1 0 .127 2.71 .111
turn post-bl near-west L |1 0 .092 2.58 .080|1 0 .101 2.61 .088|1 0 .113 2.65 .099|1 0 .129 2.71 .113
turn post-br far-west H |1 0 .089 2.58 .077|1 0 .098 2.61 .085|1 0 .110 2.65 .096|1 0 .126 2.71 .110
sail beam-l near-rail L |.94 1.06 -1.80 2.56 1.80 2.56 1.76 2.76 -1.76 2.76|.93 1.07 -1.80 2.54 1.80 2.54 1.75 2.77 -1.75 2.77|.91 1.09 -1.80 2.51 1.80 2.51 1.73 2.79 -1.73 2.79|.88 1.12 -1.80 2.47 1.80 2.47 1.70 2.82 -1.70 2.82
sail beam-r far-rail H |-1.06 -.94 -1.8 2.56 1.8 2.56 1.76 2.76 -1.76 2.76|-1.07 -.93 -1.8 2.54 1.8 2.54 1.75 2.77 -1.75 2.77|-1.09 -.91 -1.8 2.51 1.8 2.51 1.73 2.79 -1.73 2.79|-1.12 -.88 -1.8 2.47 1.8 2.47 1.70 2.82 -1.70 2.82
sail rafters west-crossbar H |-1.40 1.40 -1.56 2.74 -1.44 2.74 -1.44 2.91 -1.56 2.91|-1.40 1.40 -1.57 2.73 -1.43 2.73 -1.43 2.92 -1.57 2.92|-1.40 1.40 -1.59 2.71 -1.41 2.71 -1.41 2.94 -1.59 2.94|-1.40 1.40 -1.62 2.68 -1.38 2.68 -1.38 2.97 -1.62 2.97
sail rafters east-crossbar L |-1.40 1.40 1.44 2.74 1.56 2.74 1.56 2.91 1.44 2.91|-1.40 1.40 1.43 2.73 1.57 2.73 1.57 2.92 1.43 2.92|-1.40 1.40 1.41 2.71 1.59 2.71 1.59 2.94 1.41 2.94|-1.40 1.40 1.38 2.68 1.62 2.68 1.62 2.97 1.38 2.97
turn trunk climbing-vine H@wisteria-wood |.87 0 .065 1.06 .055 2.91 .043|.9 0 .074 1.13 .063 2.93 .050|.94 0 .086 1.23 .074 2.95 .059|1 0 .102 1.37 .089 2.98 .072
crystal canopy-1 western-leaves V |-1.76 -.47 2.78 3.10 -1.34 1.32 .11 .16|-1.77 -.42 2.75 3.10 -1.35 1.33 .12 .18|-1.78 -.35 2.71 3.10 -1.36 1.34 .14 .21|-1.79 -.26 2.66 3.10 -1.38 1.36 .16 .24
crystal canopy-3 central-leaves O |-.65 .68 2.76 3.07 -1.29 1.34 .10 .16|-.70 .73 2.73 3.08 -1.31 1.35 .12 .18|-.77 .80 2.69 3.09 -1.34 1.36 .14 .21|-.86 .89 2.64 3.10 -1.37 1.38 .16 .24
crystal canopy-4 eastern-leaves V |.48 1.76 2.78 3.10 -1.34 1.33 .11 .16|.43 1.77 2.75 3.10 -1.35 1.34 .12 .18|.36 1.78 2.71 3.10 -1.36 1.35 .14 .21|.27 1.79 2.66 3.10 -1.38 1.37 .16 .24
sail raceme-1 west-pendant M@wisteria-flower |-1.31 -1.10 -1.36 2.91 -1.04 2.91 -1.09 2.75 -1.21 2.52 -1.32 2.74|-1.32 -1.09 -1.38 2.92 -1.02 2.92 -1.08 2.74 -1.21 2.50 -1.33 2.73|-1.34 -1.07 -1.40 2.93 -1 2.93 -1.06 2.72 -1.21 2.47 -1.35 2.71|-1.37 -1.04 -1.43 2.95 -.97 2.95 -1.03 2.69 -1.21 2.43 -1.38 2.68
sail raceme-6 forward-pendant M@wisteria-flower |1.06 1.34 -.76 2.91 -.44 2.91 -.48 2.74 -.59 2.50 -.72 2.74|1.05 1.35 -.78 2.92 -.42 2.92 -.47 2.73 -.59 2.48 -.73 2.73|1.03 1.36 -.80 2.93 -.40 2.93 -.45 2.71 -.59 2.45 -.75 2.71|1 1.38 -.83 2.95 -.37 2.95 -.42 2.68 -.59 2.41 -.78 2.68
sail raceme-9 middle-pendant M@wisteria-flower |-.44 -.15 .43 2.91 .75 2.91 .72 2.77 .60 2.53 .48 2.72|-.45 -.14 .41 2.92 .77 2.92 .73 2.76 .60 2.51 .47 2.71|-.47 -.12 .39 2.93 .79 2.93 .75 2.74 .60 2.48 .45 2.69|-
sail raceme-13 outer-pendant M@wisteria-flower |1.07 1.34 1.04 2.91 1.36 2.91 1.31 2.73 1.18 2.50 1.08 2.75|1.06 1.35 1.02 2.92 1.38 2.92 1.32 2.72 1.18 2.48 1.07 2.74|1.04 1.36 1 2.93 1.40 2.93 1.34 2.70 1.18 2.45 1.05 2.72|1.01 1.38 .97 2.95 1.43 2.95 1.37 2.67 1.18 2.41 1.02 2.69
""")
s.finish(["Violet racemes hang from a luminous vine canopy across a four-post pergola.","Violette Trauben hängen von einem leuchtenden Rankendach über einer vierstützigen Pergola.","The three-metre-high frame is wider than it is deep, with a clear passage below.","Das drei Meter hohe Gerüst ist breiter als tief und lässt darunter freien Durchgang."],[["Four posts, two rails, crossbars and flower pendants.","Vier Pfosten, zwei Träger, Querlatten und Blütentrauben.","Individual florets.","Einzelne Blüten."],["Three canopy plates interlock over the frame.","Drei Laubplatten greifen über dem Gerüst ineinander.","Wood grain.","Holzmaserung."],["The climbing trunk rises inside the far post.","Der rankende Stamm steigt am hinteren Pfosten auf.","Fine vine tendrils.","Feine Ranken."],["A four-post frame carries three pendant accents.","Ein vierstütziges Gerüst trägt drei hängende Akzente.","Middle flower pendant.","Mittlere Blütentraube."]])
