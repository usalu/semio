"""🖋️ A broad wool layer with a tall folded fibre trace meets the brick wall at an adhesive joint."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['lime-plaster', 'solid-brick', 'mineral-render', 'mineral-wool', 'masonry-mortar', 'etics-anchor', 'etics-adhesive']
NOTES=text(*["A broad wool layer with a tall folded fibre trace meets the brick wall at an adhesive joint.","Ein breites Wollpaket mit gefalteter Faserlinie trifft an einer Klebefuge auf die Ziegelwand."])
DECISIONS=bilingual_decisions([["Bond headings, long insulation ties and folded fibre.","Kopfsteine, lange Dämmhalter und gefaltete Fasern."],["Broad wool field with alternating folds.","Breite Dämmfläche mit wechselnden Falten."],["Wide insulation remains distinct from brick.","Breite Dämmschicht hebt sich vom Ziegel ab."],["Balanced masonry and wool blocks.","Zwei annähernd gleich breite Ziegel- und Wollfelder."]],["A broad wool layer with a tall folded fibre trace meets the brick wall at an adhesive joint.","Ein breites Wollpaket mit gefalteter Faserlinie trifft an einer Klebefuge auf die Ziegelwand."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all inside-finish root W y/12 0 7.5,0,0,7.5,500 7.5,1000,0,7.5,500
all brick-core root L y/12 1 197.5,0,0,182.5,500 197.5,1000,0,182.5,500
all bonding-coat root D y/12 6 385,0,0,5,500 385,1000,0,5,500
all insulation root W y/12 3 540,0,0,150,500 540,1000,0,150,500
all outside-coat root L y/12 2 700,0,0,10,500 700,1000,0,10,500
50/100/200 mortar0 root W x/2 4 15,38,500,2,2 379,38,500,2,2
50/100 perpend0-172 root W y/2 4 172,38,500,2,2 172,112,500,2,2
50/100 perpend0-347 root W y/2 4 347,38,500,2,2 347,112,500,2,2
50/100 mortar1 root W x/2 4 15,114,500,2,2 379,114,500,2,2
50/100 perpend1-88 root W y/2 4 88,114,500,2,2 88,188,500,2,2
50/100 perpend1-265 root W y/2 4 265,114,500,2,2 265,188,500,2,2
50/100/200 mortar2 root W x/2 4 15,190,500,2,2 379,190,500,2,2
50/100 perpend2-172 root W y/2 4 172,190,500,2,2 172,264,500,2,2
50/100 perpend2-347 root W y/2 4 347,190,500,2,2 347,264,500,2,2
50/100 mortar3 root W x/2 4 15,266,500,2,2 379,266,500,2,2
50/100 perpend3-88 root W y/2 4 88,266,500,2,2 88,340,500,2,2
50/100 perpend3-265 root W y/2 4 265,266,500,2,2 265,340,500,2,2
50/100/200 mortar4 root W x/2 4 15,342,500,2,2 379,342,500,2,2
50/100 perpend4-172 root W y/2 4 172,342,500,2,2 172,416,500,2,2
50/100 perpend4-347 root W y/2 4 347,342,500,2,2 347,416,500,2,2
50/100 mortar5 root W x/2 4 15,418,500,2,2 379,418,500,2,2
50/100 perpend5-88 root W y/2 4 88,418,500,2,2 88,492,500,2,2
50/100 perpend5-265 root W y/2 4 265,418,500,2,2 265,492,500,2,2
50/100/200 mortar6 root W x/2 4 15,494,500,2,2 379,494,500,2,2
50/100 perpend6-172 root W y/2 4 172,494,500,2,2 172,568,500,2,2
50/100 perpend6-347 root W y/2 4 347,494,500,2,2 347,568,500,2,2
50/100 mortar7 root W x/2 4 15,570,500,2,2 379,570,500,2,2
50/100 perpend7-88 root W y/2 4 88,570,500,2,2 88,644,500,2,2
50/100 perpend7-265 root W y/2 4 265,570,500,2,2 265,644,500,2,2
50/100/200 mortar8 root W x/2 4 15,646,500,2,2 379,646,500,2,2
50/100 perpend8-172 root W y/2 4 172,646,500,2,2 172,720,500,2,2
50/100 perpend8-347 root W y/2 4 347,646,500,2,2 347,720,500,2,2
50/100 mortar9 root W x/2 4 15,722,500,2,2 379,722,500,2,2
50/100 perpend9-88 root W y/2 4 88,722,500,2,2 88,796,500,2,2
50/100 perpend9-265 root W y/2 4 265,722,500,2,2 265,796,500,2,2
50/100/200 mortar10 root W x/2 4 15,798,500,2,2 379,798,500,2,2
50/100 perpend10-172 root W y/2 4 172,798,500,2,2 172,872,500,2,2
50/100 perpend10-347 root W y/2 4 347,798,500,2,2 347,872,500,2,2
50/100 mortar11 root W x/2 4 15,874,500,2,2 379,874,500,2,2
50/100 perpend11-88 root W y/2 4 88,874,500,2,2 88,948,500,2,2
50/100 perpend11-265 root W y/2 4 265,874,500,2,2 265,948,500,2,2
50/100/200 mortar12 root W x/2 4 15,950,500,2,2 379,950,500,2,2
50/100 perpend12-172 root W y/2 4 172,950,500,2,2 172,998,500,2,2
50/100 perpend12-347 root W y/2 4 347,950,500,2,2 347,998,500,2,2
50/100/200 upfold0 root K x/2 3 402,11,500,2,2 669,76,500,2,2
50/100 downfold0 root K x/2 3 405,139,500,2,2 669,76,500,2,2
50/100/200 upfold1 root K x/2 3 402,149,500,2,2 669,214,500,2,2
50/100 downfold1 root K x/2 3 405,277,500,2,2 669,214,500,2,2
50/100/200 upfold2 root K x/2 3 402,287,500,2,2 669,352,500,2,2
50/100 downfold2 root K x/2 3 405,415,500,2,2 669,352,500,2,2
50/100/200 upfold3 root K x/2 3 402,425,500,2,2 669,490,500,2,2
50/100 downfold3 root K x/2 3 405,553,500,2,2 669,490,500,2,2
50/100/200 upfold4 root K x/2 3 402,563,500,2,2 669,628,500,2,2
50/100 downfold4 root K x/2 3 405,691,500,2,2 669,628,500,2,2
50/100/200 upfold5 root K x/2 3 402,701,500,2,2 669,766,500,2,2
50/100 downfold5 root K x/2 3 405,829,500,2,2 669,766,500,2,2
50/100/200 upfold6 root K x/2 3 402,839,500,2,2 669,904,500,2,2
50/100 downfold6 root K x/2 3 405,967,500,2,2 669,904,500,2,2
50 pin265 root D x/2 5 337,265,498,4,4 674,265,498,4,4
50 disc265 root D y/2 5 675,241,499,4,4 675,289,499,4,4
50 pin746 root D x/2 5 337,746,498,4,4 674,746,498,4,4
50 disc746 root D y/2 5 675,722,499,4,4 675,770,499,4,4
"""
def draw(a,s):
    plates(Kit("etics-brick-wall-30",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("etics-brick-wall-30",None,m),s,M,PLATES)
