"""🖋️ Three dished diaphragm vessels stand in an open galvanized transport cage."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['powder-red', 'galvanised-weathered', 'mesh-wire', 'pe-cap', 'pa-cap', 'galvanised-strap']
NOTES=text(*["Three dished diaphragm vessels stand in an open galvanized transport cage.","Drei gewölbte Membrangefäße stehen im offenen Transportgitter."])
DECISIONS=bilingual_decisions([["Gas caps, equator seams and mesh","Gasventile, Mittelnähte und Drahtnetz"],["Gas caps and mesh panels","Gaskappen und Gitterfelder"],["Three vessels inside a framed cage","Drei Gefäße im Gitterrahmen"],["Stepped vessel sizes inside the pallet","Gestaffelte Behälter in der Palette"]],["Three dished diaphragm vessels stand in an open galvanized transport cage.","Drei gewölbte Membrangefäße stehen im offenen Transportgitter."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all deck cage L y/12 1 620,82,0,620,417 620,170,0,620,417
all corner-00 cage W y/12 1 15,0,-400,14,14 15,970,-400,14,14
all corner-01 cage W y/12 1 15,0,400,14,14 15,970,400,14,14
all corner-10 cage W y/12 1 1225,0,-400,14,14 1225,970,-400,14,14
all corner-11 cage W y/12 1 1225,0,400,14,14 1225,970,400,14,14
all top-0 cage D x/8 1 15,948,-400,15,15 1225,948,-400,15,15
50 wire-01 cage D y/2 2 173,170,-400,3,3 173,944,-400,3,3
50 wire-02 cage D y/2 2 346,170,-400,3,3 346,944,-400,3,3
50 wire-03 cage D y/2 2 519,170,-400,3,3 519,944,-400,3,3
50 wire-04 cage D y/2 2 692,170,-400,3,3 692,944,-400,3,3
50 wire-05 cage D y/2 2 865,170,-400,3,3 865,944,-400,3,3
50 wire-06 cage D y/2 2 1038,170,-400,3,3 1038,944,-400,3,3
100 middle-0 cage D x/2 2 15,536,-400,6,6 1225,536,-400,6,6
all top-1 cage D x/8 1 15,948,400,15,15 1225,948,400,15,15
50 wire-11 cage D y/2 2 173,170,400,3,3 173,944,400,3,3
50 wire-12 cage D y/2 2 346,170,400,3,3 346,944,400,3,3
50 wire-13 cage D y/2 2 519,170,400,3,3 519,944,400,3,3
50 wire-14 cage D y/2 2 692,170,400,3,3 692,944,400,3,3
50 wire-15 cage D y/2 2 865,170,400,3,3 865,944,400,3,3
50 wire-16 cage D y/2 2 1038,170,400,3,3 1038,944,400,3,3
100 middle-1 cage D x/2 2 15,536,400,6,6 1225,536,400,6,6
all shell-80 vessel-80 L y/2 0 280,240,-130,78.75,78.75 280,294,-130,182.25,182.25 280,348,-130,225,225 280,649,-130,225,225 280,697,-130,173.25,173.25 280,722,-130,49.5,49.5
all valve-80 vessel-80 K y/3 4 280,722,-130,10,10 280,746,-130,10,10
all foot-800 vessel-80 D y/6 0 280,170,43.25,14,14 280,273,25.25,14,14
all foot-801 vessel-80 D y/6 0 430.073,170,-216.566,14,14 414.481,273,-207.572,14,14
all foot-802 vessel-80 D y/6 0 130.03,170,-216.744,14,14 145.611,273,-207.731,14,14
all shell-50 vessel-50 L y/2 0 679,240,165,66.5,66.5 679,294,165,153.9,153.9 679,348,165,190,190 679,548,165,190,190 679,596,165,146.3,146.3 679,621,165,41.8,41.8
all valve-50 vessel-50 K y/3 4 679,621,165,10,10 679,645,165,10,10
all foot-500 vessel-50 D y/6 0 679,170,311.3,14,14 679,273,296.1,14,14
all foot-501 vessel-50 D y/6 0 805.728,170,91.9,14,14 792.562,273,99.495,14,14
all foot-502 vessel-50 D y/6 0 552.358,170,91.75,14,14 565.516,273,99.36,14,14
all shell-35 vessel-35 L y/2 0 970,240,-185,56.35,56.35 970,294,-185,130.41,130.41 970,348,-185,161,161 970,471,-185,161,161 970,519,-185,123.97,123.97 970,544,-185,35.42,35.42
all valve-35 vessel-35 K y/3 4 970,544,-185,10,10 970,568,-185,10,10
all foot-350 vessel-35 D y/6 0 970,170,-61.03,14,14 970,273,-73.91,14,14
all foot-351 vessel-35 D y/6 0 1077.386,170,-246.943,14,14 1066.229,273,-240.507,14,14
all foot-352 vessel-35 D y/6 0 862.688,170,-247.07,14,14 873.837,273,-240.621,14,14
"""
def draw(a,s):
    plates(Kit("used-expansion-vessels",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-expansion-vessels",None,m),s,M,PLATES)
