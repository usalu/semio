"""🖋️ Lime plaster and mineral render dress the two faces of a full solid-brick section."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['lime-plaster', 'solid-brick', 'mineral-render', 'masonry-mortar']
NOTES=text(*["Lime plaster and mineral render dress the two faces of a full solid-brick section.","Kalkinnenputz und mineralischer Außenputz fassen den massiven Ziegelquerschnitt."])
DECISIONS=bilingual_decisions([["Header and stretcher joints with two plaster skins.","Kopf- und Läuferfugen zwischen zwei Putzlagen."],["Bond courses alternate in section.","Wechselnder Verband im Schnitt."],["Grouped courses and slim render bands.","Gruppierte Lagen und schmale Putzstreifen."],["A solid masonry core between thin skins.","Massiver Mauerkern zwischen dünnen Schalen."]],["Lime plaster and mineral render dress the two faces of a full solid-brick section.","Kalkinnenputz und mineralischer Außenputz fassen den massiven Ziegelquerschnitt."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all plaster root W y/12 0 7.5,0,0,7.5,500 7.5,1000,0,7.5,500
all outside root L y/12 2 390,0,0,10,500 390,1000,0,10,500
all core root W y/12 1 197.5,0,0,182.5,500 197.5,1000,0,182.5,500
50/100/200 bed0 root K y/12 3 197.5,28,499.5,181.5,0.5 197.5,31,499.5,181.5,0.5
50/100 perpend0-178 root K y/12 3 179.5,31,499.5,1.5,0.5 179.5,110,499.5,1.5,0.5
50/100 perpend0-353 root K y/12 3 354.5,31,499.5,1.5,0.5 354.5,110,499.5,1.5,0.5
50/100 bed1 root K y/12 3 197.5,111,499.5,181.5,0.5 197.5,114,499.5,181.5,0.5
50/100 perpend1-86 root K y/12 3 87.5,114,499.5,1.5,0.5 87.5,193,499.5,1.5,0.5
50/100 perpend1-269 root K y/12 3 270.5,114,499.5,1.5,0.5 270.5,193,499.5,1.5,0.5
50/100 bed2 root K y/12 3 197.5,194,499.5,181.5,0.5 197.5,197,499.5,181.5,0.5
50/100 perpend2-178 root K y/12 3 179.5,197,499.5,1.5,0.5 179.5,276,499.5,1.5,0.5
50/100 perpend2-353 root K y/12 3 354.5,197,499.5,1.5,0.5 354.5,276,499.5,1.5,0.5
50/100/200 bed3 root K y/12 3 197.5,277,499.5,181.5,0.5 197.5,280,499.5,181.5,0.5
50/100 perpend3-86 root K y/12 3 87.5,280,499.5,1.5,0.5 87.5,359,499.5,1.5,0.5
50/100 perpend3-269 root K y/12 3 270.5,280,499.5,1.5,0.5 270.5,359,499.5,1.5,0.5
50/100 bed4 root K y/12 3 197.5,360,499.5,181.5,0.5 197.5,363,499.5,181.5,0.5
50/100 perpend4-178 root K y/12 3 179.5,363,499.5,1.5,0.5 179.5,442,499.5,1.5,0.5
50/100 perpend4-353 root K y/12 3 354.5,363,499.5,1.5,0.5 354.5,442,499.5,1.5,0.5
50/100 bed5 root K y/12 3 197.5,443,499.5,181.5,0.5 197.5,446,499.5,181.5,0.5
50/100 perpend5-86 root K y/12 3 87.5,446,499.5,1.5,0.5 87.5,525,499.5,1.5,0.5
50/100 perpend5-269 root K y/12 3 270.5,446,499.5,1.5,0.5 270.5,525,499.5,1.5,0.5
50/100/200 bed6 root K y/12 3 197.5,526,499.5,181.5,0.5 197.5,529,499.5,181.5,0.5
50/100 perpend6-178 root K y/12 3 179.5,529,499.5,1.5,0.5 179.5,608,499.5,1.5,0.5
50/100 perpend6-353 root K y/12 3 354.5,529,499.5,1.5,0.5 354.5,608,499.5,1.5,0.5
50/100 bed7 root K y/12 3 197.5,609,499.5,181.5,0.5 197.5,612,499.5,181.5,0.5
50/100 perpend7-86 root K y/12 3 87.5,612,499.5,1.5,0.5 87.5,691,499.5,1.5,0.5
50/100 perpend7-269 root K y/12 3 270.5,612,499.5,1.5,0.5 270.5,691,499.5,1.5,0.5
50/100 bed8 root K y/12 3 197.5,692,499.5,181.5,0.5 197.5,695,499.5,181.5,0.5
50/100 perpend8-178 root K y/12 3 179.5,695,499.5,1.5,0.5 179.5,774,499.5,1.5,0.5
50/100 perpend8-353 root K y/12 3 354.5,695,499.5,1.5,0.5 354.5,774,499.5,1.5,0.5
50/100/200 bed9 root K y/12 3 197.5,775,499.5,181.5,0.5 197.5,778,499.5,181.5,0.5
50/100 perpend9-86 root K y/12 3 87.5,778,499.5,1.5,0.5 87.5,857,499.5,1.5,0.5
50/100 perpend9-269 root K y/12 3 270.5,778,499.5,1.5,0.5 270.5,857,499.5,1.5,0.5
50/100 bed10 root K y/12 3 197.5,858,499.5,181.5,0.5 197.5,861,499.5,181.5,0.5
50/100 perpend10-178 root K y/12 3 179.5,861,499.5,1.5,0.5 179.5,940,499.5,1.5,0.5
50/100 perpend10-353 root K y/12 3 354.5,861,499.5,1.5,0.5 354.5,940,499.5,1.5,0.5
50/100 bed11 root K y/12 3 197.5,941,499.5,181.5,0.5 197.5,944,499.5,181.5,0.5
50/100 perpend11-86 root K y/12 3 87.5,944,499.5,1.5,0.5 87.5,999,499.5,1.5,0.5
50/100 perpend11-269 root K y/12 3 270.5,944,499.5,1.5,0.5 270.5,999,499.5,1.5,0.5
50 pit48 root L x/2 1 48,176,501,2,2 71,181,501,2,2
50 pit192 root L x/2 1 192,591,501,2,2 215,596,501,2,2
50 pit309 root L x/2 1 309,857,501,2,2 332,862,501,2,2
"""
def draw(a,s):
    plates(Kit("solid-brick-wall-1960",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("solid-brick-wall-1960",None,m),s,M,PLATES)
