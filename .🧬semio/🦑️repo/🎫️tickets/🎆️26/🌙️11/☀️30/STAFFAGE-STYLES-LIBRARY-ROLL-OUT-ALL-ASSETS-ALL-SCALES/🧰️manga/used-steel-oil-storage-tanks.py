"""🖋️ Three rounded steel jackets lie side by side, still linked across their ends."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['steel-jacket', 'pe-hd', 'interstitial-air', 'galvanised-steel', 'copper-oxidised', 'pe-cap', 'spruce-weathered']
NOTES=text(*["Three rounded steel jackets lie side by side, still linked across their ends.","Drei runde Stahlmäntel liegen nebeneinander und sind stirnseitig verbunden."])
DECISIONS=bilingual_decisions([["Folded jacket ribs and pipe caps","Mantelsicken und Rohrkappen"],["Three vessels and manifold lines","Drei Tanks und Sammelrohre"],["Rounded tank shoulders on bearers","Gerundete Tankschultern auf Hölzern"],["Three joined tank bodies","Drei verbundene Tankkörper"]],["Three rounded steel jackets lie side by side, still linked across their ends.","Drei runde Stahlmäntel liegen nebeneinander und sind stirnseitig verbunden."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all beam-a bearer-a L y/12 6 325,0,0,55,1250 325,100,0,55,1250
all beam-b bearer-b L y/12 6 1325,0,0,55,1250 1325,100,0,55,1250
all jacket-0 tank-1 W x/5 0 0,650,810,475,326 90,650,810,550,380 1530,650,810,550,380 1640,650,810,475,327
100 fold-00 tank-1 L x/5 0 215,650,810,554,383 228,650,810,554,383
100 fold-01 tank-1 L x/5 0 575,650,810,554,383 588,650,810,554,383
100 fold-02 tank-1 L x/5 0 935,650,810,554,383 948,650,810,554,383
100 fold-03 tank-1 L x/5 0 1295,650,810,554,383 1308,650,810,554,383
all neck-0 lines D x/2 3 1630,779,810,22,22 1715,779,810,22,22
all jacket-1 tank-2 W x/5 0 0,650,0,475,326 90,650,0,550,380 1530,650,0,550,380 1640,650,0,475,327
100 fold-10 tank-2 L x/5 0 215,650,0,554,383 228,650,0,554,383
100 fold-11 tank-2 L x/5 0 575,650,0,554,383 588,650,0,554,383
100 fold-12 tank-2 L x/5 0 935,650,0,554,383 948,650,0,554,383
100 fold-13 tank-2 L x/5 0 1295,650,0,554,383 1308,650,0,554,383
all neck-1 lines D x/2 3 1630,779,0,22,22 1715,779,0,22,22
all jacket-2 tank-3 W x/5 0 0,650,-810,475,326 90,650,-810,550,380 1530,650,-810,550,380 1640,650,-810,475,327
100 fold-20 tank-3 L x/5 0 215,650,-810,554,383 228,650,-810,554,383
100 fold-21 tank-3 L x/5 0 575,650,-810,554,383 588,650,-810,554,383
100 fold-22 tank-3 L x/5 0 935,650,-810,554,383 948,650,-810,554,383
100 fold-23 tank-3 L x/5 0 1295,650,-810,554,383 1308,650,-810,554,383
all neck-2 lines D x/2 3 1630,779,-810,22,22 1715,779,-810,22,22
all header-0 lines L z/2 3 1715,779,-880,21,21 1715,779,880,21,21
all header-1 lines D z/2 4 1745,859,-880,10,10 1745,859,880,10,10
"""
def draw(a,s):
    plates(Kit("used-steel-oil-storage-tanks",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-steel-oil-storage-tanks",None,m),s,M,PLATES)
