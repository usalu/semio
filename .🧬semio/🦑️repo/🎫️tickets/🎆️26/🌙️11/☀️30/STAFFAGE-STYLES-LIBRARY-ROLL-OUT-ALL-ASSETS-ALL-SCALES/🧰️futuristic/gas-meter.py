"""🧊 Double-neck diaphragm gas meter"""
from plant_studio import Plant
s=Plant("gas-meter","sheet-steel","abs-plastic","🔌️appliances")
s.cut("""
crystal body diaphragm H|-.096 .097 -.1 .081 -.066 .067 .024 .22|-.096 .097 -.1 .081 -.066 .067 .027 .22|-.096 .097 -.1 .081 -.066 .067 .03 .22|-.096 .097 -.1 .081 -.066 .067 .033 .22
crystal body gauge V|-.067 .067 -.002 .062 -.091 -.061 .01 .16|-.067 .067 -.002 .062 -.091 -.061 .012 .16|-.067 .067 -.002 .062 -.091 -.061 .014 .16|-.067 .067 -.002 .062 -.091 -.061 .017 .16
crystal pointer needle C|-.027 .024 .022 .031 -.091 -.085 .002 .17|-.027 .024 .022 .031 -.091 -.085 .002 .17|-.027 .024 .022 .031 -.091 -.085 .002 .17|-.027 .024 .022 .031 -.091 -.085 .002 .17
crystal body port-a L@steel-pipe|-.071 -.042 .068 .145 -.023 .013 .009 .19|-.071 -.042 .068 .145 -.023 .013 .009 .19|-.071 -.042 .068 .145 -.023 .013 .009 .19|-.071 -.042 .068 .145 -.023 .013 .009 .19
crystal body port-b L@steel-pipe|.041 .072 .068 .145 -.023 .013 .009 .19|.041 .072 .068 .145 -.023 .013 .009 .19|.041 .072 .068 .145 -.023 .013 .009 .19|.041 .072 .068 .145 -.023 .013 .009 .19
""")
s.finish(["Double-neck diaphragm gas meter","Zweistutziger Balgengaszähler","Two upright ports above a forward register","Zwei senkrechte Stutzen über vorstehendem Zählwerk"],[["Offset indicating needle","Versetzter Zeiger","Register numbers","Zählernummern"],["Faceted steel case","Facettiertes Stahlgehäuse","Pipe threads","Rohrgewinde"],["Wide face chamfers","Breite Frontfasen","Window markings","Fenstermarken"],["Heavy register face","Kräftige Zählwerksfront","Seal wire","Plombendraht"]])
