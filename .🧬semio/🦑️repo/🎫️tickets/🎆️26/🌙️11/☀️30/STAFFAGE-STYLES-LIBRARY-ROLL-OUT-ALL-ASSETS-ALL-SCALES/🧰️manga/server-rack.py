"""🖋️ An articulated mesh door frames six server sleds, storage and switch in a tall cabinet."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['rack-steel', 'mesh-steel', 'chassis', 'blank-steel', 'caster-rubber']
NOTES=text(*["An articulated mesh door frames six server sleds, storage and switch in a tall cabinet.","Eine angelenkte Gittertür rahmt sechs Server, Speicher und Switch im Hochschrank."])
DECISIONS=bilingual_decisions([["Perforated door, server handles and casters.","Lochtür, Servergriffe und Rollen."],["Equipment stripes behind the frame.","Gerätestreifen hinter dem Rahmen."],["Separate hinged doors and plinth.","Getrennte Flügeltüren und Sockel."],["Tall cabinet with a dark mesh front.","Hoher Schrank mit dunkler Gitterfront."]],["An articulated mesh door frames six server sleds, storage and switch in a tall cabinet.","Eine angelenkte Gittertür rahmt sechs Server, Speicher und Switch im Hochschrank."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all top frame W y/12 0 0,1948,0,300,500 0,2000,0,300,500
all plinth frame K y/12 0 0,69,0,300,500 0,106,0,300,500
all side14 frame W y/12 0 -286,105,-1.5,14,487.5 -286,1952,-1.5,14,487.5
all side586 frame W y/12 0 286,105,-1.5,14,487.5 286,1952,-1.5,14,487.5
all caster2-4 feet K x/2 4 -261,38,-401,38,38 -215,38,-401,38,38
all caster2-806 feet K x/2 4 -261,38,401,38,38 -215,38,401,38,38
all caster478-4 feet K x/2 4 215,38,-401,38,38 261,38,-401,38,38
all caster478-806 feet K x/2 4 215,38,401,38,38 261,38,401,38,38
all server0 equipment L y/12 2 0,213,-69.5,250,404.5 0,326,-69.5,250,404.5
50/100 handle0-3 equipment K y/12 2 -207,232,-478.5,9,3.5 -207,304,-478.5,9,3.5
50/100 handle0-417 equipment K y/12 2 207,232,-478.5,9,3.5 207,304,-478.5,9,3.5
all server1 equipment W y/12 2 0,401,-69.5,250,404.5 0,514,-69.5,250,404.5
50/100 handle1-3 equipment K y/12 2 -207,420,-478.5,9,3.5 -207,492,-478.5,9,3.5
50/100 handle1-417 equipment K y/12 2 207,420,-478.5,9,3.5 207,492,-478.5,9,3.5
all server2 equipment W y/12 2 0,589,-69.5,250,404.5 0,702,-69.5,250,404.5
50/100 handle2-3 equipment K y/12 2 -207,608,-478.5,9,3.5 -207,680,-478.5,9,3.5
50/100 handle2-417 equipment K y/12 2 207,608,-478.5,9,3.5 207,680,-478.5,9,3.5
all server3 equipment L y/12 2 0,777,-69.5,250,404.5 0,890,-69.5,250,404.5
50/100 handle3-3 equipment K y/12 2 -207,796,-478.5,9,3.5 -207,868,-478.5,9,3.5
50/100 handle3-417 equipment K y/12 2 207,796,-478.5,9,3.5 207,868,-478.5,9,3.5
all server4 equipment W y/12 2 0,965,-69.5,250,404.5 0,1078,-69.5,250,404.5
50/100 handle4-3 equipment K y/12 2 -207,984,-478.5,9,3.5 -207,1056,-478.5,9,3.5
50/100 handle4-417 equipment K y/12 2 207,984,-478.5,9,3.5 207,1056,-478.5,9,3.5
all server5 equipment W y/12 2 0,1153,-69.5,250,404.5 0,1266,-69.5,250,404.5
50/100 handle5-3 equipment K y/12 2 -207,1172,-478.5,9,3.5 -207,1244,-478.5,9,3.5
50/100 handle5-417 equipment K y/12 2 207,1172,-478.5,9,3.5 207,1244,-478.5,9,3.5
all server6 equipment L y/12 2 0,1341,-69.5,250,404.5 0,1454,-69.5,250,404.5
50/100 handle6-3 equipment K y/12 2 -207,1360,-478.5,9,3.5 -207,1432,-478.5,9,3.5
50/100 handle6-417 equipment K y/12 2 207,1360,-478.5,9,3.5 207,1432,-478.5,9,3.5
all server7 equipment W y/12 2 0,1529,-69.5,250,404.5 0,1642,-69.5,250,404.5
50/100 handle7-3 equipment K y/12 2 -207,1548,-478.5,9,3.5 -207,1620,-478.5,9,3.5
50/100 handle7-417 equipment K y/12 2 207,1548,-478.5,9,3.5 207,1620,-478.5,9,3.5
all front-post4 door-hinge K y/12 0 -266,100,-495.5,10,14.5 -266,1948,-495.5,10,14.5
all front-post536 door-hinge K y/12 0 266,100,-495.5,10,14.5 266,1948,-495.5,10,14.5
all front-mesh door-hinge L y/12 1 0,127,-501,254,3 0,1920,-501,254,3
all grip door-hinge K y/12 0 228,921,-509.5,12,5.5 228,1075,-509.5,12,5.5
all rear-door-a rear-door-a D y/12 1 -139,105,495,136,8 -139,1940,495,136,8
all rear-door-b rear-door-b D y/12 1 139,105,495,136,8 139,1940,495,136,8
all rail106 door-hinge K y/12 0 0,106,-495.5,270,14.5 0,131,-495.5,270,14.5
all rail1918 door-hinge K y/12 0 0,1918,-495.5,270,14.5 0,1943,-495.5,270,14.5
"""
def draw(a,s):
    plates(Kit("server-rack",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("server-rack",None,m),s,M,PLATES)
