"""🖋️ Six open tunnels run through a sawn precast plank with four swivelling lifting bails."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['concrete', 'sawn-concrete', 'soffit-paint', 'grout', 'strand', 'softwood', 'lifting-steel']
NOTES=text(*["Six open tunnels run through a sawn precast plank with four swivelling lifting bails.","Sechs Hohlkanäle durchziehen eine gesägte Fertigteilplatte mit vier schwenkbaren Hebebügeln."])
DECISIONS=bilingual_decisions([["Six cores, five strands and four bails.","Sechs Hohlkanäle, fünf Litzen und vier Bügel."],["Core webs stay open at both ends.","Kanalstege bleiben an beiden Enden offen."],["Sawn section and timber bearers.","Gesägter Querschnitt und Kanthölzer."],["Low hollow plank with four lifting loops.","Flache Hohlplatte mit vier Bügeln."]],["Six open tunnels run through a sawn precast plank with four swivelling lifting bails.","Sechs Hohlkanäle durchziehen eine gesägte Fertigteilplatte mit vier schwenkbaren Hebebügeln."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all flange-top slab W y/12 0 3000,260,0,3000,600 3000,300,0,3000,600
all soffit slab L y/12 2 3000,100,0,3000,600 3000,141,0,3000,600
all web0 slab W y/10 0 3000,139,-588,3000,25 3000,161,-588,3000,12 3000,240,-588,3000,12 3000,261,-588,3000,25
all web1 slab W y/10 0 3000,139,-400,3000,37 3000,161,-400,3000,24 3000,240,-400,3000,24 3000,261,-400,3000,37
all web2 slab W y/10 0 3000,139,-200,3000,37 3000,161,-200,3000,24 3000,240,-200,3000,24 3000,261,-200,3000,37
all web3 slab W y/10 0 3000,139,0,3000,37 3000,161,0,3000,24 3000,240,0,3000,24 3000,261,0,3000,37
all web4 slab W y/10 0 3000,139,200,3000,37 3000,161,200,3000,24 3000,240,200,3000,24 3000,261,200,3000,37
all web5 slab W y/10 0 3000,139,400,3000,37 3000,161,400,3000,24 3000,240,400,3000,24 3000,261,400,3000,37
all web6 slab W y/10 0 3000,139,588,3000,25 3000,161,588,3000,12 3000,240,588,3000,12 3000,261,588,3000,25
50/100 strand0 slab K x/2 4 -1.5,125,-403,4,4 6001.5,125,-403,4,4
50/100 strand1 slab K x/2 4 -1.5,125,-204,4,4 6001.5,125,-204,4,4
50/100 strand2 slab K x/2 4 -1.5,125,-5,4,4 6001.5,125,-5,4,4
50/100 strand3 slab K x/2 4 -1.5,125,194,4,4 6001.5,125,194,4,4
50/100 strand4 slab K x/2 4 -1.5,125,393,4,4 6001.5,125,393,4,4
all bearer-a bearer-a L y/12 5 450,0,0,68,700 450,100,0,68,700
all bearer-b bearer-b L y/12 5 5550,0,0,68,700 5550,100,0,68,700
all upal bail-a-l K y/2 6 566,297,475,8,8 576,358,475,8,8
all topal bail-a-l K x/2 6 576,358,475,8,8 623,362,475,8,8
all downal bail-a-l K y/2 6 633,297,475,8,8 623,362,475,8,8
all upar bail-a-r K y/2 6 566,297,-475,8,8 576,358,-475,8,8
all topar bail-a-r K x/2 6 576,358,-475,8,8 623,362,-475,8,8
all downar bail-a-r K y/2 6 633,297,-475,8,8 623,362,-475,8,8
all upbl bail-b-l K y/2 6 5366,297,475,8,8 5376,358,475,8,8
all topbl bail-b-l K x/2 6 5376,358,475,8,8 5423,362,475,8,8
all downbl bail-b-l K y/2 6 5433,297,475,8,8 5423,362,475,8,8
all upbr bail-b-r K y/2 6 5366,297,-475,8,8 5376,358,-475,8,8
all topbr bail-b-r K x/2 6 5376,358,-475,8,8 5423,362,-475,8,8
all downbr bail-b-r K y/2 6 5433,297,-475,8,8 5423,362,-475,8,8
50/100 grout slab D x/2 3 1133,191,601,6,6 2063,202,601,6,6
"""
def draw(a,s):
    plates(Kit("reclaimed-hollow-core-slab",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("reclaimed-hollow-core-slab",None,m),s,M,PLATES)
