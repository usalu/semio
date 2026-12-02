"""🧊 Glazed curtain-wall bay and opaque spandrel"""
from plant_studio import Plant
s=Plant("curtain-wall-bay","aluminium","glass","🧱️components")
s.cut("""
crystal frame left-mullion H|0 .061 0 3.30 -.1 .1 .014 .19|0 .061 0 3.30 -.1 .1 .018 .19|0 .061 0 3.30 -.1 .1 .021 .19|0 .061 0 3.30 -.1 .1 .025 .19
crystal frame right-mullion H|1.339 1.4 0 3.30 -.1 .1 .014 .19|1.339 1.4 0 3.30 -.1 .1 .018 .19|1.339 1.4 0 3.30 -.1 .1 .021 .19|1.339 1.4 0 3.30 -.1 .1 .025 .19
crystal frame head L|.028 1.377 3.239 3.30 -.094 .095 .014 .17|.028 1.377 3.239 3.30 -.094 .095 .014 .17|.028 1.377 3.239 3.30 -.094 .095 .014 .17|.028 1.377 3.239 3.30 -.094 .095 .014 .17
crystal frame sill D|.029 1.37 0 .059 -.096 .092 .013 .17|.029 1.37 0 .059 -.096 .092 .013 .17|.029 1.37 0 .059 -.096 .092 .013 .17|.029 1.37 0 .059 -.096 .092 .013 .17
crystal frame transom C|.026 1.374 .84 .899 -.097 .094 .014 .18|.026 1.374 .84 .899 -.097 .094 .014 .18|.026 1.374 .84 .899 -.097 .094 .014 .18|.026 1.374 .84 .899 -.097 .094 .014 .18
crystal igu vision V|.041 1.361 .886 3.254 -.084 -.056 .011 .17|.041 1.361 .886 3.254 -.084 -.056 .016 .17|.041 1.361 .886 3.254 -.084 -.056 .022 .17|.041 1.361 .886 3.254 -.084 -.056 .03 .17
crystal spandrel spandrel D@spandrel-glass|.051 1.349 .051 .843 -.083 .044 .021 .18|.051 1.349 .051 .843 -.083 .044 .021 .18|.051 1.349 .051 .843 -.083 .044 .021 .18|.051 1.349 .051 .843 -.083 .044 .021 .18
""")
s.finish(["Glazed curtain-wall bay and opaque spandrel","Verglastes Fassadenfeld mit opaker Brüstung","Slender mullions frame a large vision panel above a low spandrel","Schlanke Pfosten rahmen Sichtglas über niedriger Brüstung"],[["Separate mullions and transom","Getrennte Pfosten und Riegel","Gasket lips","Dichtungslippen"],["Inset vision glass","Eingesetztes Sichtglas","Cap screws","Deckschrauben"],["Wider glass bevel","Breitere Glasfase","Spacer seams","Abstandhalterfugen"],["Thick mullion facets","Kräftige Pfostenfacetten","Rubber seals","Gummidichtungen"]])
