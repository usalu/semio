"""🪑 A bright arched bubbler feeds a shallow steel basin on a flared fountain pedestal."""
from plant_studio import Plant
s=Plant("drinking-fountain","cast-iron","stainless-basin","🪑️objects")
s.cut("""
turn pedestal base H|1 0 .188 .028 .20 .091 .137|1 0 .190 .033 .20 .099 .141|1 0 .193 .04 .20 .109 .146|1 0 .197 .05 .20 .124 .154
turn pedestal shaft L|1 .072 .136 .15 .097 .712 .091 .809 .151|1 .068 .140 .15 .101 .706 .095 .809 .155|1 .061 .145 .15 .107 .697 .102 .809 .16|1 .051 .153 .15 .115 .683 .112 .809 .168
turn basin rim O|1 0 .127 .046 .184 .083 .2 .109 .186|1 0 .131 .049 .187 .085 .2 .109 .185|1 0 .137 .054 .19 .088 .2 .109 .183|1 0 .145 .061 .194 .091 .2 .109 .181
turn basin well V@stainless-basin|1 .107 .149 .110 .16|1 .105 .147 .110 .159|1 .101 .144 .110 .156|1 .096 .139 .110 .151
sail bubbler nozzle C@chrome-brass|-.017 .017 -.117 .804 -.079 .804 -.079 .938 -.041 .967 .005 .955 .009 .976 -.040 1.000 -.099 .971 -.117 .943|-.019 .019 -.117 .804 -.079 .804 -.079 .938 -.041 .967 .005 .955 .009 .976 -.040 1.000 -.099 .971 -.117 .943|-.022 .022 -.117 .804 -.079 .804 -.079 .938 -.041 .967 .005 .955 .009 .976 -.040 .999 -.099 .971 -.117 .943|-.026 .026 -.117 .804 -.079 .804 -.079 .938 -.041 .967 .005 .955 .009 .976 -.040 .996 -.099 .971 -.117 .943
turn button pushbutton M@chrome-brass|1 -.004 .018 .023 .018|1 -.004 .020 .024 .020|1 -.004 .023 .026 .023|1 -.004 .027 .030 .027
sail jet stream C@water|-.006 .006 -.007 .953 .004 .956 .033 .929 .054 .868 .054 .795 .044 .795 .042 .86 .023 .921|-.007 .007 -.007 .953 .004 .956 .033 .929 .054 .868 .054 .795 .044 .795 .042 .86 .023 .921|-.009 .009 -.007 .953 .004 .956 .033 .929 .054 .868 .054 .795 .044 .795 .042 .86 .023 .921|-.012 .012 -.007 .953 .004 .956 .033 .929 .054 .868 .054 .795 .044 .795 .042 .86 .023 .921
""")
s.finish(["A bright arched bubbler feeds a shallow steel basin on a flared fountain pedestal.","Ein heller Bogenwasserspender speist ein flaches Stahlbecken auf einem ausgestellten Sockel.","The basin widens above a narrow shaft with a side pushbutton.","Das Becken verbreitert sich über einer schlanken Säule mit seitlichem Druckknopf."],[["Separate bubbler and water stream","Getrennter Spender und Wasserstrahl","Drain holes","Abflusslöcher"],["Flared base and shallow bowl","Ausgestellter Fuß und flache Schale","Casting marks","Gussmarken"],["Bright spout over wide rim","Heller Auslauf über breitem Rand","Basin finish","Beckenoberfläche"],["Slim column, bowl and nozzle","Schlanke Säule, Schale und Düse","Small fittings","Kleine Beschläge"]])
