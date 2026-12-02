"""🖋️ A deep sawn hall girder rests on three bearers with a retained steel shoe and a pair of roundslings."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['glulam-weathered', 'glulam-sawn', 'steel-primed', 'softwood-bearer', 'polyester-sling']
NOTES=text(*["A deep sawn hall girder rests on three bearers with a retained steel shoe and a pair of roundslings.","Ein tiefer Hallenbinder ruht auf drei Hölzern mit verbliebenem Stahlschuh und zwei Rundschlingen."])
DECISIONS=bilingual_decisions([["Lamination lines, former hanger scars and bolt holes.","Lamellen, Spuren alter Verbinder und Bolzenlöcher."],["Steel shoe contrasts with sawn end.","Stahlschuh und frischer Sägeschnitt setzen sich ab."],["Slings remain bound separately.","Die beiden Schlingen bleiben separat angelenkt."],["Deep girder crosses three narrow bearers.","Hoher Binder quert drei schmale Lagerhölzer."]],["A deep sawn hall girder rests on three bearers with a retained steel shoe and a pair of roundslings.","Ein tiefer Hallenbinder ruht auf drei Hölzern mit verbliebenem Stahlschuh und zwei Rundschlingen."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all timber girder W y/12 0 6000,120,0,6000,80 6000,1120,0,6000,80
all sawn-face girder L y/12 1 11996.5,120,0,3.5,80 11996.5,1120,0,3.5,80
50/100 lamella1 girder L x/2 0 4,160,80,2,2 11997,160,80,2,2
50/100 lamella2 girder L x/2 0 4,200,80,2,2 11997,200,80,2,2
50/100 lamella3 girder L x/2 0 4,240,80,2,2 11997,240,80,2,2
50/100/200 lamella4 girder L x/2 0 4,280,80,2,2 11997,280,80,2,2
50/100 lamella5 girder L x/2 0 4,320,80,2,2 11997,320,80,2,2
50/100 lamella6 girder L x/2 0 4,360,80,2,2 11997,360,80,2,2
50/100 lamella7 girder L x/2 0 4,400,80,2,2 11997,400,80,2,2
50/100/200 lamella8 girder L x/2 0 4,440,80,2,2 11997,440,80,2,2
50/100 lamella9 girder L x/2 0 4,480,80,2,2 11997,480,80,2,2
50/100 lamella10 girder L x/2 0 4,520,80,2,2 11997,520,80,2,2
50/100 lamella11 girder L x/2 0 4,560,80,2,2 11997,560,80,2,2
50/100/200 lamella12 girder L x/2 0 4,600,80,2,2 11997,600,80,2,2
50/100 lamella13 girder L x/2 0 4,640,80,2,2 11997,640,80,2,2
50/100 lamella14 girder L x/2 0 4,680,80,2,2 11997,680,80,2,2
50/100 lamella15 girder L x/2 0 4,720,80,2,2 11997,720,80,2,2
50/100/200 lamella16 girder L x/2 0 4,760,80,2,2 11997,760,80,2,2
50/100 lamella17 girder L x/2 0 4,800,80,2,2 11997,800,80,2,2
50/100 lamella18 girder L x/2 0 4,840,80,2,2 11997,840,80,2,2
50/100 lamella19 girder L x/2 0 4,880,80,2,2 11997,880,80,2,2
50/100/200 lamella20 girder L x/2 0 4,920,80,2,2 11997,920,80,2,2
50/100 lamella21 girder L x/2 0 4,960,80,2,2 11997,960,80,2,2
50/100 lamella22 girder L x/2 0 4,1000,80,2,2 11997,1000,80,2,2
50/100 lamella23 girder L x/2 0 4,1040,80,2,2 11997,1040,80,2,2
50/100/200 lamella24 girder L x/2 0 4,1080,80,2,2 11997,1080,80,2,2
all bearer1 bearer-1 L y/12 3 940,0,0,64,500 940,120,0,64,500
all chock1-3 bearer-1 W y/8 3 940,120,-147,65,57 940,205,-108.78,65,18
all chock1-297 bearer-1 W y/8 3 940,120,147,65,57 940,205,108.78,65,18
all bearer2 bearer-2 L y/12 3 5940,0,0,64,500 5940,120,0,64,500
all chock2-3 bearer-2 W y/8 3 5940,120,-147,65,57 5940,205,-108.78,65,18
all chock2-297 bearer-2 W y/8 3 5940,120,147,65,57 5940,205,108.78,65,18
all bearer3 bearer-3 L y/12 3 10940,0,0,64,500 10940,120,0,64,500
all chock3-3 bearer-3 W y/8 3 10940,120,-147,65,57 10940,205,-108.78,65,18
all chock3-297 bearer-3 W y/8 3 10940,120,147,65,57 10940,205,108.78,65,18
all sole shoe D y/12 2 216,117,0,216,103 216,138,0,216,103
all cheek5 shoe L y/12 2 195.5,125,-90,195.5,9 195.5,861,-90,195.5,9
all cheek185 shoe L y/12 2 195.5,125,90,195.5,9 195.5,861,90,195.5,9
all bolt376 shoe K z/5 2 188,376,-104,17,17 188,376,104,17,17
all bolt672 shoe K z/5 2 188,672,-104,17,17 188,672,104,17,17
all web-choker-a6 choker-a K y/12 4 2770,119,-84,33,4 2770,1131,-84,33,4
all web-choker-a174 choker-a K y/12 4 2770,119,84,33,4 2770,1131,84,33,4
all loop-choker-a choker-a K y/12 4 2770,1120,0,33,89 2770,1133,0,33,89
all web-choker-b6 choker-b K y/12 4 8770,119,-84,33,4 8770,1131,-84,33,4
all web-choker-b174 choker-b K y/12 4 8770,119,84,33,4 8770,1131,84,33,4
all loop-choker-b choker-b K y/12 4 8770,1120,0,33,89 8770,1133,0,33,89
all sling-leg-a sling-leg-a D x/2 4 2770,1138,40,14,13 6770,1138,40,14,13
all sling-leg-b sling-leg-b D x/2 4 4770,1138,-40,14,13 8770,1138,-40,14,13
50 scar2140 girder K x/2 0 2140,1044,80,4,4 2265,1064,80,4,4
50 scar4170 girder K x/2 0 4170,1044,80,4,4 4295,1064,80,4,4
50 scar6340 girder K x/2 0 6340,1044,80,4,4 6465,1064,80,4,4
50 scar8120 girder K x/2 0 8120,1044,80,4,4 8245,1064,80,4,4
50 scar10045 girder K x/2 0 10045,1044,80,4,4 10170,1064,80,4,4
"""
def draw(a,s):
    plates(Kit("reclaimed-glulam-girder",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("reclaimed-glulam-girder",None,m),s,M,PLATES)
