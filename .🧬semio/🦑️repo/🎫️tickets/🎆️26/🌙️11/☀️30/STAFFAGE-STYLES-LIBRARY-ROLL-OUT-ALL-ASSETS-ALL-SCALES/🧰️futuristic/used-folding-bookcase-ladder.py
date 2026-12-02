"""🪑 Five tapering shelves span a folding bookcase shaped like a leaning ladder."""
from plant_studio import Plant
s=Plant("used-folding-bookcase-ladder","pine-aged","pine-board","🛋️furniture")
s.cut("""
crystal rear rear-l H|0 .035 0 1.8 0.266 0.3 .01 .13|0 .04 0 1.8 0.266 0.3 .013 .16|0 .047 0 1.8 0.266 0.3 .018 .19|0 .057 0 1.8 0.266 0.3 .022 .23
sail ladder front-l H|0.266 0.3 .303 0 .352 0 .077 1.782 .035 1.778 .035 1.732|0.266 0.3 .303 0 .352 0 .077 1.782 .035 1.778 .03 1.732|0.266 0.3 .303 0 .352 0 .077 1.782 .035 1.778 .025 1.732|0.266 0.3 .303 0 .352 0 .077 1.782 .035 1.778 .019 1.732
crystal rear rear-r H|0 .035 0 1.8 -0.3 -0.266 .01 .13|0 .04 0 1.8 -0.3 -0.266 .013 .16|0 .047 0 1.8 -0.3 -0.266 .018 .19|0 .057 0 1.8 -0.3 -0.266 .022 .23
sail ladder front-r H|-0.3 -0.266 .303 0 .352 0 .077 1.782 .035 1.778 .035 1.732|-0.3 -0.266 .303 0 .352 0 .077 1.782 .035 1.778 .03 1.732|-0.3 -0.266 .303 0 .352 0 .077 1.782 .035 1.778 .025 1.732|-0.3 -0.266 .303 0 .352 0 .077 1.782 .035 1.778 .019 1.732
crystal shelf-1 ledge-1 L|.005 0.303 0.242 0.26 -.272 .272 .007 .13|.005 0.303 0.242 0.26 -.272 .272 .009 .16|.005 0.303 0.242 0.26 -.272 .272 .014 .19|.005 0.303 0.242 0.26 -.272 .272 .020 .23
crystal shelf-2 ledge-2 L|.005 0.247 0.602 0.62 -.272 .272 .007 .13|.005 0.247 0.602 0.62 -.272 .272 .009 .16|.005 0.247 0.602 0.62 -.272 .272 .014 .19|.005 0.247 0.602 0.62 -.272 .272 .020 .23
crystal shelf-3 ledge-3 C|.005 0.2 0.902 0.92 -.272 .272 .007 .13|.005 0.2 0.902 0.92 -.272 .272 .009 .16|.005 0.2 0.902 0.92 -.272 .272 .014 .19|.005 0.2 0.902 0.92 -.272 .272 .020 .23
crystal shelf-4 ledge-4 L|.005 0.154 1.202 1.22 -.272 .272 .007 .13|.005 0.154 1.202 1.22 -.272 .272 .009 .16|.005 0.154 1.202 1.22 -.272 .272 .014 .19|.005 0.154 1.202 1.22 -.272 .272 .020 .23
crystal shelf-5 ledge-5 L|.005 0.107 1.502 1.52 -.272 .272 .007 .13|.005 0.107 1.502 1.52 -.272 .272 .009 .16|.005 0.107 1.502 1.52 -.272 .272 .014 .19|.005 0.107 1.502 1.52 -.272 .272 .020 .23
crystal rear apex H|.001 .037 1.749 1.8 -.30 .30 .011 .14|.001 .042 1.741 1.8 -.30 .30 .014 .17|.001 .05 1.729 1.8 -.30 .30 .018 .20|.001 .06 1.71 1.8 -.30 .30 .023 .23
crystal blanket mat V@felt-blanket|.55 1.05 0 .02 -.45 .45 .016 .14|.55 1.05 0 .023 -.45 .45 .021 .17|.55 1.05 0 .028 -.45 .45 .027 .20|.55 1.05 0 .035 -.45 .45 .035 .23
crystal wall-anchor anchor M@steel-zinc|0 .024 1.7 1.76 .244 .272 .006 .14|0 .024 1.7 1.76 .244 .272 .008 .17|-|-
""")
s.finish(["Five tapering shelves span a folding bookcase shaped like a leaning ladder.","Fünf kürzer werdende Böden überspannen ein Klappregal in Leiterform.","The feet spread at floor level while the upper ends meet behind the narrowest shelf.","Am Boden stehen die Füße auseinander, oben treffen sie hinter dem schmalsten Boden zusammen."],[["Five ledges and an anchor","Fünf Böden und Wandanker","Hinge screws","Scharnierschrauben"],["Open side rails and felt","Offene Wangen und Filz","Grain","Maserung"],["Narrowing shelves and tall stiles","Verjüngte Böden und hohe Holme","Anchor","Wandanker"],["A-frame and stepped ledges","A-Gestell und abgestufte Böden","Joinery","Verbindungen"]])
