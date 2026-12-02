"""🖋️ Three pivoting collection bins use different ink values under lifting lids beside a discarded glass bottle."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['concrete-weathered', 'steel-powder-coated', 'steel-rusted', 'hdpe-yellow-faded', 'hdpe-blue-faded', 'hdpe-grey-faded', 'hdpe-grey-new', 'glass-green']
NOTES=text(*["Three pivoting collection bins use different ink values under lifting lids beside a discarded glass bottle.","Drei schwenkbare Sammelbehälter tragen verschiedene Tonwerte unter Klappdeckeln neben einer Glasflasche."])
DECISIONS=bilingual_decisions([["Open bin interiors, tilt pins, scratches and a bottle neck.","Offene Behälter, Kippbolzen, Kratzer und Flaschenhals."],["Three tones, replacement lid and feet.","Drei Tonwerte, Ersatzdeckel und Füße."],["Three pivot bins with distinct lids.","Drei Kippeimer mit eigenen Deckeln."],["Separate bins, four posts and bottle.","Einzelne Eimer, vier Pfosten und Flasche."]],["Three pivoting collection bins use different ink values under lifting lids beside a discarded glass bottle.","Drei schwenkbare Sammelbehälter tragen verschiedene Tonwerte unter Klappdeckeln neben einer Glasflasche."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all pad pad W y/12 0 0,0,0,280,850 0,80,0,280,850
all r-post post-r K y/12 1 0,80,-726,27,27 0,1100,-726,27,27
50/100 r-foot post-r L y/12 2 0,82,-726,44,42 0,141,-726,44,42
all cr-post post-cr K y/12 1 0,80,-242,27,27 0,1100,-242,27,27
50/100 cr-foot post-cr L y/12 2 0,82,-242,44,42 0,141,-242,44,42
all cl-post post-cl K y/12 1 0,80,242,27,27 0,1100,242,27,27
50/100 cl-foot post-cl L y/12 2 0,82,242,44,42 0,141,242,44,42
all l-post post-l K y/12 1 0,80,726,27,27 0,1100,726,27,27
50/100 l-foot post-l L y/12 2 0,82,726,44,42 0,141,726,44,42
all baser bin-r L y/12 5 -4,255,-484,140,154 -4,269,-484,140,154
all wallr-1 bin-r L y/8 5 -138,264,-484,7,154 -177,764,-484,7,182 -186,962,-484,8,198
all sider-1 bin-r L y/8 5 0,264,-634,141,7 0,764,-663,182,7 0,962,-677,193,7
all wallr1 bin-r L y/8 5 138,264,-484,7,154 177,764,-484,7,182 186,962,-484,8,198
all sider1 bin-r L y/8 5 0,264,-334,141,7 0,764,-305,182,7 0,962,-291,193,7
all lidr lid-r W y/8 6 0,958,-484,207,207 0,975,-484,207,207 -16,995,-484,170,182
50/100/200 gripr lid-r K y/12 5 145.5,988,-484,14.5,53 145.5,1003,-484,14.5,53
50/100 pinr bin-r K z/2 1 0,880,-715,11,11 0,880,-253,11,11
all basec bin-c D y/12 4 -4,255,0,140,154 -4,269,0,140,154
all wallc-1 bin-c D y/8 4 -138,264,0,7,154 -177,764,0,7,182 -186,962,0,8,198
all sidec-1 bin-c D y/8 4 0,264,-150,141,7 0,764,-179,182,7 0,962,-193,193,7
all wallc1 bin-c D y/8 4 138,264,0,7,154 177,764,0,7,182 186,962,0,8,198
all sidec1 bin-c D y/8 4 0,264,150,141,7 0,764,179,182,7 0,962,193,193,7
all lidc lid-c L y/8 4 0,958,0,207,207 0,975,0,207,207 -16,995,0,170,182
50/100/200 gripc lid-c K y/12 4 145.5,988,0,14.5,53 145.5,1003,0,14.5,53
50/100 pinc bin-c K z/2 1 0,880,-231,11,11 0,880,231,11,11
all basel bin-l W y/12 3 -4,255,484,140,154 -4,269,484,140,154
all walll-1 bin-l W y/8 3 -138,264,484,7,154 -177,764,484,7,182 -186,962,484,8,198
all sidel-1 bin-l W y/8 3 0,264,334,141,7 0,764,305,182,7 0,962,291,193,7
all walll1 bin-l W y/8 3 138,264,484,7,154 177,764,484,7,182 186,962,484,8,198
all sidel1 bin-l W y/8 3 0,264,634,141,7 0,764,663,182,7 0,962,677,193,7
all lidl lid-l L y/8 3 0,958,484,207,207 0,975,484,207,207 -16,995,484,170,182
50/100/200 gripl lid-l K y/12 3 145.5,988,484,14.5,53 145.5,1003,484,14.5,53
50/100 pinl bin-l K z/2 1 0,880,253,11,11 0,880,715,11,11
all bottle bottle L y/2 7 50,80,800,33,33 50,101,800,37,37 50,254,800,37,37 51,277,800,27,27 51,296,800,12,12 51,361,800,12,12
50 tag0 bin-c K y/2 4 170,622,-80,3,3 184,675,-44,3,3
50 tag1 bin-c K y/2 4 170,639,-49,3,3 184,690,-13,3,3
50 tag2 bin-c K y/2 4 170,656,-18,3,3 184,705,18,3,3
"""
def draw(a,s):
    plates(Kit("used-recycling-bin-cluster",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-recycling-bin-cluster",None,m),s,M,PLATES)
