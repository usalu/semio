"""🧊 Tower server with a broad removable side"""
from plant_studio import Plant
s=Plant("tower-server","chassis-steel","bezel-abs","🔌️appliances")
s.cut("""
crystal case tower H|-.225 .225 .009 .45 -.099 .1 .018 .17|-.225 .225 .009 .45 -.099 .1 .025 .17|-.225 .225 .009 .45 -.099 .1 .032 .17|-.225 .225 .009 .45 -.099 .1 .039 .17
crystal case foot D|-.205 .196 0 .019 -.09 .09 .007 .18|-.205 .196 0 .019 -.09 .09 .007 .18|-.205 .196 0 .019 -.09 .09 .007 .18|-.205 .196 0 .019 -.09 .09 .007 .18
crystal cover access L|-.210 .2 .012 .435 -.1 -.07 .019 .2|-.210 .2 .012 .435 -.1 -.07 .024 .2|-.210 .2 .012 .435 -.1 -.07 .028 .2|-.210 .2 .012 .435 -.1 -.07 .035 .2
crystal case bezel D|.202 .225 .035 .427 -.084 .084 .009 .17|.202 .225 .035 .427 -.084 .084 .009 .17|.202 .225 .035 .427 -.084 .084 .009 .17|.202 .225 .035 .427 -.084 .084 .009 .17
crystal case status C|.216 .225 .281 .372 .031 .05 .003 .16|.216 .225 .281 .372 .031 .05 .003 .16|.216 .225 .281 .372 .031 .05 .003 .16|.216 .225 .281 .372 .031 .05 .003 .16
crystal case bay V|.211 .225 .147 .225 -.075 .072 .004 .18|.211 .225 .147 .225 -.075 .072 .004 .18|.211 .225 .147 .225 -.075 .072 .004 .18|.211 .225 .147 .225 -.075 .072 .004 .18
""")
s.finish(["Tower server with a broad removable side","Tower-Server mit breiter abnehmbarer Seite","Narrow drive bezel at the front of a deep enclosure","Schmale Laufwerksblende an tiefem Gehäuse"],[["Inset drive and status faces","Eingesetzte Laufwerks- und Statusfelder","Port labels","Portbeschriftungen"],["Separate side access cover","Separate Zugangsseite","Mesh holes","Gitterlöcher"],["Widened side chamfer","Breitere Seitenfase","Rail seams","Schienenfugen"],["Heavy corner facets","Kräftige Eckfacetten","Detail seams","Detailfugen"]])
