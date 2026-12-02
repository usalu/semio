"""🧊 A tall illuminated headboard frames three independently hinged mattress sections."""
from plant_studio import Plant
s=Plant("single-bed","pine-timber","quilted-cover","🛋️furniture")
s.cut("""
crystal frame headboard H |0 .072 0 .95 -.505 .505 .029 .14|0 .078 0 .95 -.505 .505 .033 .16|0 .086 0 .95 -.505 .505 .037 .18|0 .097 0 .95 -.505 .505 .041 .21
crystal frame footboard L |2.05 2.12 0 .431 -.505 .505 .027 .14|2.043 2.12 0 .434 -.505 .505 .032 .16|2.035 2.12 0 .44 -.505 .505 .037 .18|2.023 2.12 0 .449 -.505 .505 .043 .21
sail frame side-rail-near D |-.492 -.456 .052 .147 2.07 .147 2.07 .316 .052 .316|-.495 -.452 .048 .142 2.074 .142 2.074 .319 .048 .319|-.498 -.448 .044 .136 2.078 .136 2.078 .323 .044 .323|-.501 -.441 .04 .125 2.082 .125 2.082 .330 .040 .330
sail frame side-rail-far D |0.456 0.492 .052 .147 2.07 .147 2.07 .316 .052 .316|0.452 0.495 .048 .142 2.074 .142 2.074 .319 .048 .319|0.448 0.498 .044 .136 2.078 .136 2.078 .323 .044 .323|0.441 0.501 .04 .125 2.082 .125 2.082 .330 .040 .330
crystal slat-head head-deck H@birch-slat |.097 .787 .22 .285 -.427 .427 .016 .14|.093 .79 .216 .286 -.43 .43 .020 .16|.087 .794 .21 .287 -.434 .434 .024 .18|.08 .80 .203 .289 -.440 .44 .03 .21
crystal slat-mid center-deck L@birch-slat |.777 1.383 .22 .285 -.44 .44 .016 .14|.773 1.387 .215 .286 -.442 .442 .019 .16|.768 1.392 .209 .287 -.445 .445 .024 .18|.76 1.40 .20 .289 -.449 .449 .030 .21
crystal slat-foot foot-deck H@birch-slat |1.377 2.055 .22 .285 -.44 .44 .016 .14|1.373 2.058 .215 .286 -.442 .442 .019 .16|1.368 2.061 .209 .287 -.445 .445 .024 .18|1.36 2.065 .20 .289 -.449 .449 .030 .21
crystal mat-head head-cushion O |.060 .78 .285 .485 -.448 .448 .049 .15|.06 .78 .282 .486 -.449 .449 .054 .17|.06 .78 .277 .487 -.45 .45 .06 .19|.06 .78 .27 .49 -.452 .452 .068 .22
crystal mat-mid middle-cushion V |.78 1.38 .285 .485 -.45 .45 .043 .15|.78 1.38 .282 .486 -.45 .45 .049 .17|.78 1.38 .277 .487 -.451 .451 .055 .19|.78 1.38 .270 .49 -.453 .453 .063 .22
crystal mat-foot foot-cushion O |1.38 2.06 .285 .485 -.45 .45 .047 .15|1.38 2.06 .282 .486 -.45 .45 .052 .17|1.38 2.06 .277 .487 -.451 .451 .059 .19|1.38 2.06 .270 .49 -.453 .453 .067 .22
crystal frame head-inlay C@steel-fitting |.064 .078 .717 .753 -.44 .44 .006 .12|.069 .085 .714 .758 -.445 .445 .008 .15|.078 .096 .709 .765 -.451 .451 .01 .17|.087 .108 .702 .775 -.46 .46 .013 .20
""")
s.finish(["A tall illuminated headboard frames three independently hinged mattress sections.","Ein hohes beleuchtetes Kopfteil fasst drei unabhängig gelenkige Matratzensegmente ein.","The long narrow sleeping surface clears the open floor between head and foot panels.","Die lange schmale Liegefläche überspannt den freien Boden zwischen Kopf- und Fußteil."],[["Three mattress pads and inset head light","Drei Polster und eingelassenes Kopflicht","Cover stitching","Bezugsnähte"],["Independent head and foot decks","Getrennte Kopf- und Fußroste","Slat fasteners","Lattenbeschläge"],["Raised mattress over side rails","Erhöhte Matratze über Seitenzargen","Quilt pattern","Steppmuster"],["Tall headboard and low foot panel","Hohes Kopfteil und niedriges Fußteil","Hardware edges","Beschlagkanten"]])
