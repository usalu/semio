"""🧊 A swivel stool places a floating cushion and short lumbar pad above a faceted pedestal."""
from plant_studio import Plant
s=Plant("bar-stool","chrome-steel","pu-leatherette","🛋️furniture")
s.cut("""
turn frame saucer H |1 0 .241 .012 .249 .030 .223 .042 .081|1 0 .24 .014 .247 .033 .219 .047 .083|1 0 .239 .017 .248 .038 .212 .054 .086|1 0 .237 .021 .250 .044 .202 .063 .09
turn frame pedestal L |1 .029 .072 .085 .048 .606 .031 .682 .053|1 .033 .077 .092 .051 .601 .035 .684 .056|1 .038 .082 .103 .055 .594 .039 .687 .059|1 .044 .089 .119 .061 .583 .046 .692 .064
turn frame foot-disc O@chrome-steel |1 .222 .052 .23 .154 .24 .156 .247 .051|1 .218 .055 .229 .158 .243 .159 .253 .054|1 .214 .06 .227 .162 .247 .163 .258 .059|1 .207 .065 .222 .167 .253 .168 .266 .063
turn seat pan D |1 -.016 .114 -.008 .17 .024 .181 .035 .159|1 -.019 .118 -.009 .173 .025 .182 .036 .161|1 -.023 .123 -.011 .176 .027 .184 .039 .163|1 -.029 .13 -.015 .18 .03 .186 .043 .166
crystal pad cushion O |-.174 .177 .722 .752 -.178 .178 .032 .17|-.176 .178 .720 .754 -.179 .179 .035 .18|-.178 .18 .716 .757 -.181 .181 .040 .20|-.18 .183 .710 .760 -.184 .184 .049 .23
sail backrest heel H |-.031 .031 -.157 .686 -.133 .689 -.151 .831 -.182 .838|-.034 .034 -.160 .683 -.130 .687 -.149 .834 -.185 .841|-.040 .040 -.165 .679 -.126 .684 -.146 .837 -.19 .846|-.049 .049 -.172 .674 -.12 .68 -.14 .842 -.196 .852
crystal backrest lumbar-pad V |-.211 -.143 .807 .870 -.145 .145 .021 .17|-.212 -.14 .805 .87 -.147 .147 .023 .19|-.214 -.136 .800 .87 -.150 .150 .027 .21|-.218 -.132 .793 .87 -.154 .154 .032 .24
""")
s.finish(["A swivel stool places a floating cushion and short lumbar pad above a faceted pedestal.","Ein Drehhocker trägt ein schwebendes Kissen und eine kurze Rückenstütze über einem facettierten Sockel.","The low saucer widens below a narrow shaft and circular footrest.","Die flache Bodenplatte verbreitert sich unter einer schmalen Säule und runden Fußstütze."],[["Segmented pedestal and lumbar bridge","Gegliederter Sockel und Rückenbügel","Seams","Nähte"],["Faceted support and foot disc","Facettierte Stütze und Fußscheibe","Stitching","Steppnähte"],["Cushion above a single shaft","Kissen über einer einzelnen Säule","Fasteners","Beschläge"],["Wide base and visible back lip","Breiter Fuß und sichtbare Rückenlippe","Upholstery texture","Polstertextur"]])
