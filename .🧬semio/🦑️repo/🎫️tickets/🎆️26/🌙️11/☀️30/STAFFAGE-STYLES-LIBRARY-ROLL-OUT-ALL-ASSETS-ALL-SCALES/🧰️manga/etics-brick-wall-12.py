"""🖋️ A thin mineral-wool strip follows the much deeper solid-brick course behind a rendered edge."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['lime-plaster', 'solid-brick', 'mineral-render', 'mineral-wool', 'masonry-mortar', 'etics-anchor', 'etics-adhesive']
NOTES=text(*["A thin mineral-wool strip follows the much deeper solid-brick course behind a rendered edge.","Ein schmaler Mineralwollstreifen folgt dem tiefen Vollziegelverband hinter einer Putzkante."])
DECISIONS=bilingual_decisions([["Bond joints, diagonal fibre and anchor head.","Verbandsfugen, Faserstrich und Dübelkopf."],["Staggered brick courses read against insulation.","Versetzte Ziegellagen heben sich von der Dämmung ab."],["Separate masonry and wool stripes.","Getrennte Ziegel- und Dämmstreifen."],["Thin insulation outside thick masonry.","Schmale Dämmung vor kräftigem Mauerwerk."]],["A thin mineral-wool strip follows the much deeper solid-brick course behind a rendered edge.","Ein schmaler Mineralwollstreifen folgt dem tiefen Vollziegelverband hinter einer Putzkante."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all plaster root W y/12 0 7.5,0,0,7.5,500 7.5,1000,0,7.5,500
all masonry root W y/12 1 197.5,0,0,182.5,500 197.5,1000,0,182.5,500
all adhesive root K y/12 6 385,0,0,5,499 385,1000,0,5,499
all wool root L y/12 3 450,0,0,60,500 450,1000,0,60,500
all render root W y/12 2 520,0,0,10,500 520,1000,0,10,500
50/100/200 bed0 root K x/2 4 16,21,500,2,2 380,21,500,2,2
50/100 joint0-206 root K y/2 4 206,24,500,2,2 206,101,500,2,2
50/100 bed1 root K x/2 4 16,104,500,2,2 380,104,500,2,2
50/100 joint1-114 root K y/2 4 114,107,500,2,2 114,184,500,2,2
50/100 joint1-298 root K y/2 4 298,107,500,2,2 298,184,500,2,2
50/100/200 bed2 root K x/2 4 16,187,500,2,2 380,187,500,2,2
50/100 joint2-206 root K y/2 4 206,190,500,2,2 206,267,500,2,2
50/100 bed3 root K x/2 4 16,270,500,2,2 380,270,500,2,2
50/100 joint3-114 root K y/2 4 114,273,500,2,2 114,350,500,2,2
50/100 joint3-298 root K y/2 4 298,273,500,2,2 298,350,500,2,2
50/100/200 bed4 root K x/2 4 16,353,500,2,2 380,353,500,2,2
50/100 joint4-206 root K y/2 4 206,356,500,2,2 206,433,500,2,2
50/100 bed5 root K x/2 4 16,436,500,2,2 380,436,500,2,2
50/100 joint5-114 root K y/2 4 114,439,500,2,2 114,516,500,2,2
50/100 joint5-298 root K y/2 4 298,439,500,2,2 298,516,500,2,2
50/100/200 bed6 root K x/2 4 16,519,500,2,2 380,519,500,2,2
50/100 joint6-206 root K y/2 4 206,522,500,2,2 206,599,500,2,2
50/100 bed7 root K x/2 4 16,602,500,2,2 380,602,500,2,2
50/100 joint7-114 root K y/2 4 114,605,500,2,2 114,682,500,2,2
50/100 joint7-298 root K y/2 4 298,605,500,2,2 298,682,500,2,2
50/100/200 bed8 root K x/2 4 16,685,500,2,2 380,685,500,2,2
50/100 joint8-206 root K y/2 4 206,688,500,2,2 206,765,500,2,2
50/100 bed9 root K x/2 4 16,768,500,2,2 380,768,500,2,2
50/100 joint9-114 root K y/2 4 114,771,500,2,2 114,848,500,2,2
50/100 joint9-298 root K y/2 4 298,771,500,2,2 298,848,500,2,2
50/100/200 bed10 root K x/2 4 16,851,500,2,2 380,851,500,2,2
50/100 joint10-206 root K y/2 4 206,854,500,2,2 206,931,500,2,2
50/100 bed11 root K x/2 4 16,934,500,2,2 380,934,500,2,2
50/100 joint11-114 root K y/2 4 114,937,500,2,2 114,998,500,2,2
50/100 joint11-298 root K y/2 4 298,937,500,2,2 298,998,500,2,2
50/100 fibre0 root W x/2 3 395,23,500,2.5,2.5 504,79,500,2.5,2.5
50/100 fibre1 root W x/2 3 395,108,500,2.5,2.5 504,164,500,2.5,2.5
50/100 fibre2 root W x/2 3 395,193,500,2.5,2.5 504,249,500,2.5,2.5
50/100 fibre3 root W x/2 3 395,278,500,2.5,2.5 504,334,500,2.5,2.5
50/100 fibre4 root W x/2 3 395,363,500,2.5,2.5 504,419,500,2.5,2.5
50/100 fibre5 root W x/2 3 395,448,500,2.5,2.5 504,504,500,2.5,2.5
50/100 fibre6 root W x/2 3 395,533,500,2.5,2.5 504,589,500,2.5,2.5
50/100 fibre7 root W x/2 3 395,618,500,2.5,2.5 504,674,500,2.5,2.5
50/100 fibre8 root W x/2 3 395,703,500,2.5,2.5 504,759,500,2.5,2.5
50/100 fibre9 root W x/2 3 395,788,500,2.5,2.5 504,844,500,2.5,2.5
50/100 fibre10 root W x/2 3 395,873,500,2.5,2.5 504,929,500,2.5,2.5
50 anchor root K x/2 5 338,505,500,3,3 501,505,500,3,3
50 cap root K y/2 5 502,483,500,3,3 502,527,500,3,3
"""
def draw(a,s):
    plates(Kit("etics-brick-wall-12",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("etics-brick-wall-12",None,m),s,M,PLATES)
