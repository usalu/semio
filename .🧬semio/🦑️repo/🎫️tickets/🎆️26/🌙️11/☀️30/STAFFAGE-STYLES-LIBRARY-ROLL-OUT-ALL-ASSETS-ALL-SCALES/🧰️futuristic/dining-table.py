"""🧊 Two sliding dining leaves meet above paired leaning legs and a concealed extension."""
from plant_studio import Plant
s=Plant("dining-table","oak-timber","steel-slides","🛋️furniture")
s.cut("""
crystal top-left port-leaf H |0 .8 .716 .75 -.45 .45 .012 .11|0 .8 .712 .75 -.45 .45 .014 .13|0 .8 .705 .75 -.45 .45 .017 .16|0 .8 .695 .75 -.45 .45 .021 .19
crystal top-right starboard-leaf L |.8 1.6 .716 .75 -.45 .45 .012 .11|.8 1.6 .712 .75 -.45 .45 .014 .13|.8 1.6 .705 .75 -.45 .45 .017 .16|.8 1.6 .695 .75 -.45 .45 .021 .19
crystal leaf extension O@oak-timber |.5 1.10 .677 .715 -.448 .448 .013 .13|.50 1.10 .671 .714 -.449 .449 .017 .15|.50 1.10 .664 .713 -.45 .45 .02 .18|.50 1.10 .655 .711 -.45 .45 .024 .22
sail top-left left-leg-near H |-.393 -.345 .088 0 .151 0 .265 .725 .164 .725|-.398 -.340 .084 0 .155 0 .274 .721 .160 .721|-.403 -.332 .077 0 .161 0 .283 .718 .153 .718|-.409 -.320 .070 0 .17 0 .295 .715 .145 .715
sail top-left left-leg-far H |0.345 0.393 .088 0 .151 0 .265 .725 .164 .725|0.34 0.398 .084 0 .155 0 .274 .721 .160 .721|0.332 0.403 .077 0 .161 0 .283 .718 .153 .718|0.32 0.409 .070 0 .17 0 .295 .715 .145 .715
sail top-right right-leg-near H |-.393 -.345 1.449 0 1.512 0 1.436 .725 1.335 .725|-.398 -.34 1.445 0 1.516 0 1.440 .721 1.326 .721|-.403 -.332 1.439 0 1.523 0 1.447 .718 1.317 .718|-.409 -.32 1.43 0 1.530 0 1.455 .715 1.305 .715
sail top-right right-leg-far H |0.345 0.393 1.449 0 1.512 0 1.436 .725 1.335 .725|0.34 0.398 1.445 0 1.516 0 1.440 .721 1.326 .721|0.332 0.403 1.439 0 1.523 0 1.447 .718 1.317 .718|0.32 0.409 1.43 0 1.530 0 1.455 .715 1.305 .715
sail frame slide-near C |-.361 -.331 .30 .63 1.30 .63 1.30 .673 .3 .673|-.365 -.327 .30 .626 1.30 .626 1.30 .676 .30 .676|-.369 -.321 .30 .62 1.30 .62 1.30 .68 .30 .68|-.375 -.314 .30 .611 1.30 .611 1.30 .685 .30 .685
sail frame slide-far C |0.331 0.361 .30 .63 1.30 .63 1.30 .673 .3 .673|0.327 0.365 .30 .626 1.30 .626 1.30 .676 .30 .676|0.321 0.369 .30 .62 1.30 .62 1.30 .68 .30 .68|0.314 0.375 .30 .611 1.30 .611 1.30 .685 .30 .685
crystal leaf latch M |.72 .88 .602 .669 -.059 .059 .016 .18|.713 .887 .599 .672 -.065 .065 .020 .19|.703 .897 .595 .675 -.074 .074 .025 .21|.69 .91 .589 .68 -.085 .085 .029 .24
""")
s.finish(["Two sliding dining leaves meet above paired leaning legs and a concealed extension.","Zwei verschiebbare Tischhälften treffen über geneigten Beinpaaren und einer versenkten Einlage aufeinander.","The wide rectangular top sits just above two bright parallel slides.","Die breite rechteckige Platte liegt knapp über zwei hellen parallelen Auszügen."],[["Chamfered leaves and twin slide rails","Gefaste Platten und zwei Auszugsschienen","Wood grain","Maserung"],["Tapered supports and central latch","Verjüngte Stützen und mittlerer Riegel","Slide bearings","Schienenlager"],["Two leaves and four inclined legs","Zwei Platten und vier geneigte Beine","Joint seams","Fugen"],["Wide top on separated supports","Breite Platte auf getrennten Stützen","Latch markings","Riegelzeichnung"]])
