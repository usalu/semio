"""🖋️ Three mesh cassettes line a stainless canopy below a telescoping chimney."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['stainless-steel', 'filter-mesh', 'lamp-diffuser', 'galvanised-steel', 'switch-plastic']
NOTES=text(*["Three mesh cassettes line a stainless canopy below a telescoping chimney.","Drei Filterkassetten liegen unter der Edelstahlhaube mit Teleskopkamin."])
DECISIONS=bilingual_decisions([["Three filter catches and twin lamps.","Drei Filterverschlüsse und zwei Lampen."],["Separate mesh cassettes.","Getrennte Filterkassetten."],["Telescoping chimney joint.","Teleskopstoß am Kamin."],["Chimney above a broad collecting hood.","Kamin über breiter Auffanghaube."]],["Three mesh cassettes line a stainless canopy below a telescoping chimney.","Drei Filterkassetten liegen unter der Edelstahlhaube mit Teleskopkamin."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all canopy canopy W y/13 0 250,5,0,250,450 250,42,0,250,450 114,246,0,113,160
all lower-chimney chimney W y/12 0 111.5,245,0,111.5,157 111.5,649,0,111.5,157
all upper-chimney chimney-top L y/12 0 110.5,645,0,105.5,149 110.5,915,0,105.5,149
all filter28 canopy D y/12 1 229.5,0,-272,195.5,127 229.5,7,-272,195.5,127
50/100 catch28 canopy W y/12 0 396,0.1,-272,11,21 396,3,-272,11,21
all filter300 canopy D y/12 1 229.5,0,0,195.5,127 229.5,7,0,195.5,127
50/100 catch300 canopy W y/12 0 396,0.1,0,11,21 396,3,0,11,21
all filter572 canopy D y/12 1 229.5,0,272,195.5,127 229.5,7,272,195.5,127
50/100 catch572 canopy W y/12 0 396,0.1,272,11,21 396,3,272,11,21
all light3 canopy W y/2 2 466,0,-337,18,26 466,9,-337,18,26
all light677 canopy W y/2 2 466,0,337,18,26 466,9,337,18,26
all switch canopy K y/12 4 499,15,164,4,34 499,34,164,4,34
all impeller blower-wheel D z/2 3 105,135,49,65,65 105,135,112,65,65
"""
def draw(a,s):
    plates(Kit("kitchen-extractor-hood",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("kitchen-extractor-hood",None,m),s,M,PLATES)
