"""🖋️ Eighteen chrome towel rails rise in three groups on a leaning handling rack."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['chrome-steel', 'chrome-brass', 'copper', 'abs-plastic', 'painted-steel', 'epdm', 'softwood']
NOTES=text(*["Eighteen chrome towel rails rise in three groups on a leaning handling rack.","Achtzehn Chromrohre stehen in drei Gruppen auf einem schrägen Transportgestell."])
DECISIONS=bilingual_decisions([["Chrome brackets and capped valve","Chromkonsolen und Ventilkappe"],["Three groups of six rails","Drei Gruppen zu sechs Rohren"],["Rail groups and angled rack","Rohrgruppen und Schrägstütze"],["Ladder body and rack feet","Leiterkörper und Gestellfüße"]],["Eighteen chrome towel rails rise in three groups on a leaning handling rack.","Achtzehn Chromrohre stehen in drei Gruppen auf einem schrägen Transportgestell."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all timber-0 rack L y/12 6 0,0,-370,450,50 0,73,-370,450,50
all strut-0 rack D y/6 4 -340,72,-370,22,22 -128,1110,-370,22,22
all crossfoot-0 rack W y/6 4 305,72,-370,18,18 -128,1110,-370,18,18
all header-0 radiator W y/5 0 237,206,-234,16,16 -154,1328,-234,16,16
all timber-2 rack L y/12 6 0,0,370,450,50 0,73,370,450,50
all strut-2 rack D y/6 4 -340,72,370,22,22 -128,1110,370,22,22
all crossfoot-2 rack W y/6 4 305,72,370,18,18 -128,1110,370,18,18
all header-2 radiator W y/5 0 237,206,234,16,16 -154,1328,234,16,16
all rail-0 rails W z/2 0 226.908,235,-234,11,11 226.908,235,234,11,11
all rail-1 rails W z/2 0 208.464,288,-234,11,11 208.464,288,234,11,11
all rail-2 rails W z/2 0 190.02,341,-234,11,11 190.02,341,234,11,11
all rail-3 rails W z/2 0 171.576,394,-234,11,11 171.576,394,234,11,11
all rail-4 rails W z/2 0 153.132,447,-234,11,11 153.132,447,234,11,11
all rail-5 rails W z/2 0 134.688,500,-234,11,11 134.688,500,234,11,11
all rail-6 rails W z/2 0 91.188,625,-234,11,11 91.188,625,234,11,11
all rail-7 rails W z/2 0 72.744,678,-234,11,11 72.744,678,234,11,11
all rail-8 rails W z/2 0 54.3,731,-234,11,11 54.3,731,234,11,11
all rail-9 rails W z/2 0 35.856,784,-234,11,11 35.856,784,234,11,11
all rail-10 rails W z/2 0 17.412,837,-234,11,11 17.412,837,234,11,11
all rail-11 rails W z/2 0 -1.032,890,-234,11,11 -1.032,890,234,11,11
all rail-12 rails W z/2 0 -44.532,1015,-234,11,11 -44.532,1015,234,11,11
all rail-13 rails W z/2 0 -62.976,1068,-234,11,11 -62.976,1068,234,11,11
all rail-14 rails W z/2 0 -81.42,1121,-234,11,11 -81.42,1121,234,11,11
all rail-15 rails W z/2 0 -99.864,1174,-234,11,11 -99.864,1174,234,11,11
all rail-16 rails W z/2 0 -118.308,1227,-234,11,11 -118.308,1227,234,11,11
all rail-17 rails W z/2 0 -136.752,1280,-234,11,11 -136.752,1280,234,11,11
100 bracket-00 radiator D x/2 1 97.528,420,-230,12,12 162.528,420,-230,12,12
100 bracket-01 radiator D x/2 1 -166.952,1180,-230,12,12 -101.952,1180,-230,12,12
100 bracket-20 radiator D x/2 1 97.528,420,230,12,12 162.528,420,230,12,12
100 bracket-21 radiator D x/2 1 -166.952,1180,230,12,12 -101.952,1180,230,12,12
all valve radiator D y/2 1 259,165,234,18,18 240,216,234,18,18
50 stub radiator L x/2 2 259,165,234,8,8 299,161,234,8,8
"""
def draw(a,s):
    plates(Kit("used-towel-radiator",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-towel-radiator",None,m),s,M,PLATES)
