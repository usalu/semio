"""🖋️ Eight paired circuits remain in their open wall cabinet on its back."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['cabinet-steel', 'stainless-steel', 'brass-nickel', 'copper-oxidised', 'pex-white', 'psu-clear', 'pa-white', 'lever-red', 'lever-blue', 'galvanised-steel', 'spruce-crate']
NOTES=text(*["Eight paired circuits remain in their open wall cabinet on its back.","Acht Doppelkreise liegen im offenen Wandschrank auf dem Rücken."])
DECISIONS=bilingual_decisions([["Flow-meter caps and cut PE stubs","Durchflussmesser und PE-Stutzen"],["Eight circuit stations and brackets","Acht Kreise und Konsolen"],["Open tray and twin bars","Offene Wanne und Doppelbalken"],["Manifold cabinet in its crate","Verteilerschrank in der Kiste"]],["Eight paired circuits remain in their open wall cabinet on its back.","Acht Doppelkreise liegen im offenen Wandschrank auf dem Rücken."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all bottom-0 crate L y/12 10 427.5,0,-390,427.5,75 427.5,40,-390,427.5,75
all bottom-1 crate L y/12 10 427.5,0,-200,427.5,75 427.5,40,-200,427.5,75
all bottom-2 crate L y/12 10 427.5,0,-10,427.5,75 427.5,40,-10,427.5,75
all bottom-3 crate L y/12 10 427.5,0,180,427.5,75 427.5,40,180,427.5,75
all bottom-4 crate L y/12 10 427.5,0,370,427.5,75 427.5,40,370,427.5,75
all side-0 crate W y/12 10 427.5,40,-450,427.5,15 427.5,262,-450,427.5,15
all side-900 crate W y/12 10 427.5,40,450,427.5,15 427.5,262,450,427.5,15
all end-15 crate W y/12 10 15,40,0,15,435 15,222,0,15,435
all end-840 crate W y/12 10 840,40,0,15,435 840,222,0,15,435
all back cabinet L y/12 0 427.5,88,0,352.5,390 427.5,102,0,352.5,390
all return-0 cabinet W y/12 0 427.5,102,-385,352.5,5 427.5,218,-385,352.5,5
all return-770 cabinet W y/12 0 427.5,102,385,352.5,5 427.5,218,385,352.5,5
all rim-78 cabinet W y/12 0 78,102,0,3,383 78,218,0,3,383
all rim-777 cabinet W y/12 0 777,102,0,3,383 777,218,0,3,383
all header-0 manifold W z/2 1 363,155,-322,19,19 363,155,323,19,19
all lever-0 manifold D x/5 7 363,174,-307,8,8 417,177,-319,8,8
all cut-00 manifold W x/2 4 275,152,-240,7,7 342,152,-240,7,7
all head-00 manifold D x/2 5 380,153,-240,7,7 411,153,-240,7,7
50 float-0 manifold K x/2 2 390,157,-240,7,7 392,157,-240,7,7
all cut-01 manifold W x/2 4 275,152,-174,7,7 342,152,-174,7,7
all head-01 manifold D x/2 5 380,153,-174,7,7 411,153,-174,7,7
50 float-1 manifold K x/2 2 390,157,-174,7,7 392,157,-174,7,7
all cut-02 manifold W x/2 4 275,152,-108,7,7 342,152,-108,7,7
all head-02 manifold D x/2 5 380,153,-108,7,7 411,153,-108,7,7
50 float-2 manifold K x/2 2 390,157,-108,7,7 392,157,-108,7,7
all cut-03 manifold W x/2 4 275,152,-42,7,7 342,152,-42,7,7
all head-03 manifold D x/2 5 380,153,-42,7,7 411,153,-42,7,7
50 float-3 manifold K x/2 2 390,157,-42,7,7 392,157,-42,7,7
all cut-04 manifold W x/2 4 275,152,24,7,7 342,152,24,7,7
all head-04 manifold D x/2 5 380,153,24,7,7 411,153,24,7,7
50 float-4 manifold K x/2 2 390,157,24,7,7 392,157,24,7,7
all cut-05 manifold W x/2 4 275,152,90,7,7 342,152,90,7,7
all head-05 manifold D x/2 5 380,153,90,7,7 411,153,90,7,7
50 float-5 manifold K x/2 2 390,157,90,7,7 392,157,90,7,7
all cut-06 manifold W x/2 4 275,152,156,7,7 342,152,156,7,7
all head-06 manifold D x/2 5 380,153,156,7,7 411,153,156,7,7
50 float-6 manifold K x/2 2 390,157,156,7,7 392,157,156,7,7
all cut-07 manifold W x/2 4 275,152,222,7,7 342,152,222,7,7
all head-07 manifold D x/2 5 380,153,222,7,7 411,153,222,7,7
50 float-7 manifold K x/2 2 390,157,222,7,7 392,157,222,7,7
all header-1 manifold W z/2 1 546,155,-322,19,19 546,155,323,19,19
all lever-1 manifold D x/5 8 546,174,-307,8,8 600,177,-319,8,8
all cut-10 manifold W x/2 4 458,152,-240,7,7 525,152,-240,7,7
all head-10 manifold L x/2 6 563,153,-240,12,12 594,153,-240,12,12
all cut-11 manifold W x/2 4 458,152,-174,7,7 525,152,-174,7,7
all head-11 manifold L x/2 6 563,153,-174,12,12 594,153,-174,12,12
all cut-12 manifold W x/2 4 458,152,-108,7,7 525,152,-108,7,7
all head-12 manifold L x/2 6 563,153,-108,12,12 594,153,-108,12,12
all cut-13 manifold W x/2 4 458,152,-42,7,7 525,152,-42,7,7
all head-13 manifold L x/2 6 563,153,-42,12,12 594,153,-42,12,12
all cut-14 manifold W x/2 4 458,152,24,7,7 525,152,24,7,7
all head-14 manifold L x/2 6 563,153,24,12,12 594,153,24,12,12
all cut-15 manifold W x/2 4 458,152,90,7,7 525,152,90,7,7
all head-15 manifold L x/2 6 563,153,90,12,12 594,153,90,12,12
all cut-16 manifold W x/2 4 458,152,156,7,7 525,152,156,7,7
all head-16 manifold L x/2 6 563,153,156,12,12 594,153,156,12,12
all cut-17 manifold W x/2 4 458,152,222,7,7 525,152,222,7,7
all head-17 manifold L x/2 6 563,153,222,12,12 594,153,222,12,12
"""
def draw(a,s):
    plates(Kit("used-underfloor-heating-manifold",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-underfloor-heating-manifold",None,m),s,M,PLATES)
