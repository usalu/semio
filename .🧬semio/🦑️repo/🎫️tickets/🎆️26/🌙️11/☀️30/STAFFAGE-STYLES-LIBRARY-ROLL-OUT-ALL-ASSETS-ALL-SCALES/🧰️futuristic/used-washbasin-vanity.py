"""🧊 A washbasin cabinet and a separate standing mirror share a timber pallet."""
from plant_studio import Plant
s=Plant("used-washbasin-vanity","vitreous-china","opal-acrylic","🪑️objects")
s.cut("""
crystal vanity cabinet H@melamine-chipboard|-.160 .28 .144 .644 -.29 .29 .020 .17|-.160 .28 .144 .644 -.29 .29 .026 .17|-.160 .28 .144 .644 -.29 .29 .032 .17|-.160 .28 .144 .644 -.29 .29 .039 .17
crystal drawer drawer L@mdf-gloss|.264 .317 .147 .641 -.284 .284 .014 .17|.264 .317 .147 .641 -.284 .284 .019 .17|.264 .317 .147 .641 -.284 .284 .025 .17|.264 .317 .147 .641 -.284 .284 .032 .17
crystal drawer pull C@aluminium-anodised|.307 .329 .551 .577 -.164 .164 .006 .17|.307 .329 .551 .577 -.164 .164 .008 .17|.307 .329 .551 .577 -.164 .164 .01 .17|.307 .329 .551 .577 -.164 .164 .013 .17
crystal mirror mirror O@mirror-glass|-.400 -.230 .144 .904 -.30 .30 .026 .18|-.400 -.230 .144 .904 -.30 .30 .033 .18|-.400 -.230 .144 .904 -.30 .30 .04 .18|-.400 -.230 .144 .904 -.30 .30 .048 .18
crystal basin counter H|-.16 .32 .614 .669 -.30 .30 .016 .17|-.16 .32 .614 .669 -.30 .30 .021 .17|-.16 .32 .614 .669 -.30 .30 .027 .17|-.16 .32 .614 .669 -.30 .30 .032 .17
crystal basin sink O@water|-.06 .25 .652 .677 -.204 .204 .043 .23|-.06 .25 .652 .677 -.204 .204 .051 .23|-.06 .25 .652 .677 -.204 .204 .058 .23|-.06 .25 .652 .677 -.204 .204 .066 .23
sail basin tap L@chrome-brass|-.022 .022 -.12 .662 -.084 .662 -.084 .766 -.017 .771 -.017 .795 -.054 .804 -.12 .79|-.022 .022 -.12 .662 -.084 .662 -.084 .766 -.017 .771 -.017 .795 -.054 .804 -.12 .79|-.022 .022 -.12 .662 -.084 .662 -.084 .766 -.017 .771 -.017 .795 -.054 .804 -.12 .79|-.022 .022 -.12 .662 -.084 .662 -.084 .766 -.017 .771 -.017 .795 -.054 .804 -.12 .79
crystal lever lever C@chrome-brass|-.105 0 .803 .819 -.012 .012 .004 .16|-.105 0 .803 .819 -.012 .012 .005 .16|-.105 0 .803 .819 -.012 .012 .006 .16|-.105 0 .803 .819 -.012 .012 .007 .16
crystal pallet runner-right D@pallet-spruce|-.60 .60 0 .117 -0.4 -0.28 .012 .18|-.60 .60 0 .117 -0.4 -0.28 .016 .18|-.60 .60 0 .117 -0.4 -0.28 .019 .18|-.60 .60 0 .117 -0.4 -0.28 .023 .18
crystal pallet runner-0 D@pallet-spruce|-.60 .60 0 .117 -0.06 0.06 .012 .18|-.60 .60 0 .117 -0.06 0.06 .016 .18|-.60 .60 0 .117 -0.06 0.06 .019 .18|-.60 .60 0 .117 -0.06 0.06 .023 .18
crystal pallet runner-left D@pallet-spruce|-.60 .60 0 .117 0.28 0.4 .012 .18|-.60 .60 0 .117 0.28 0.4 .016 .18|-.60 .60 0 .117 0.28 0.4 .019 .18|-.60 .60 0 .117 0.28 0.4 .023 .18
crystal pallet board-first L@pallet-spruce|-0.6 -0.44 .115 .144 -.4 .4 .008 .18|-0.6 -0.44 .115 .144 -.4 .4 .010 .18|-0.6 -0.44 .115 .144 -.4 .4 .013 .18|-0.6 -0.44 .115 .144 -.4 .4 .016 .18
crystal pallet board-second L@pallet-spruce|-0.34 -0.18 .115 .144 -.4 .4 .008 .18|-0.34 -0.18 .115 .144 -.4 .4 .010 .18|-0.34 -0.18 .115 .144 -.4 .4 .013 .18|-0.34 -0.18 .115 .144 -.4 .4 .016 .18
crystal pallet board-0 L@pallet-spruce|-0.08 0.08 .115 .144 -.4 .4 .008 .18|-0.08 0.08 .115 .144 -.4 .4 .010 .18|-0.08 0.08 .115 .144 -.4 .4 .013 .18|-0.08 0.08 .115 .144 -.4 .4 .016 .18
crystal pallet board-fourth L@pallet-spruce|0.18 0.34 .115 .144 -.4 .4 .008 .18|0.18 0.34 .115 .144 -.4 .4 .010 .18|0.18 0.34 .115 .144 -.4 .4 .013 .18|0.18 0.34 .115 .144 -.4 .4 .016 .18
crystal pallet board-fifth L@pallet-spruce|0.44 0.6 .115 .144 -.4 .4 .008 .18|0.44 0.6 .115 .144 -.4 .4 .010 .18|0.44 0.6 .115 .144 -.4 .4 .013 .18|0.44 0.6 .115 .144 -.4 .4 .016 .18
""")
s.finish(["A washbasin cabinet and a separate standing mirror share a timber pallet.","Ein Waschtischunterschrank und ein separat stehender Spiegel teilen eine Holzpalette.","A bright tap rises over the basin while the mirror stands behind the drawer.","Eine helle Armatur ragt über das Becken, der Spiegel steht hinter der Schublade."],[["Drawer pull and faucet lever","Schubladengriff und Armaturenhebel","Drain grille","Ablaufgitter"],["Mirror and inset basin","Spiegel und eingelassenes Becken","Fasteners","Schrauben"],["Pallet runners and cabinet","Palettenkufen und Schrank","Shelf clips","Bodenträger"],["Palletised washstand","Waschtisch auf Palette","Surface scuffs","Scheuerstellen"]])
