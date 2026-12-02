"""🖋️ Two steel A-frames carry a rubber seat on two freely swinging chains."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['steel-galvanised', 'rubber', 'aluminium']
NOTES=text(*["Two steel A-frames carry a rubber seat on two freely swinging chains.","Zwei Stahlböcke tragen einen Gummisitz an zwei frei pendelnden Ketten."])
DECISIONS=bilingual_decisions([["Hanger pivots, chain links and base bolts.","Lagerzapfen, Kettenglieder und Fußschrauben."],["Paired chains and small hanger blocks.","Zwei Ketten und kleine Lagerböcke."],["Open steel frame and swinging seat.","Offenes Stahlgestell und pendelnder Sitz."],["Two bold lines carry the suspended seat.","Zwei kräftige Linien tragen den Hängesitz."]],["Two steel A-frames carry a rubber seat on two freely swinging chains.","Zwei Stahlböcke tragen einen Gummisitz an zwei frei pendelnden Ketten."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all plate-00 leg-left K y/12 0 0,0,-875,90,75 0,16,-875,90,75
all tube-00 leg-left W y/2 0 0,15,-875,39,39 1000,2446,-875,39,39
all brace-0 brace W x/2 0 245,600,-875,21,21 1755,600,-875,21,21
50 stud-00 leg-left W y/12 0 64.5,16,-823.5,4.5,4.5 64.5,24,-823.5,4.5,4.5
all plate-01 leg-right K y/12 0 2000,0,-875,90,75 2000,16,-875,90,75
all tube-01 leg-right W y/2 0 2000,15,-875,39,39 1000,2446,-875,39,39
50 stud-01 leg-right W y/12 0 2064.5,16,-823.5,4.5,4.5 2064.5,24,-823.5,4.5,4.5
all plate-10 leg-left K y/12 0 0,0,875,90,75 0,16,875,90,75
all tube-10 leg-left W y/2 0 0,15,875,39,39 1000,2446,875,39,39
all brace-1 brace W x/2 0 245,600,875,21,21 1755,600,875,21,21
50 stud-10 leg-left W y/12 0 64.5,16,926.5,4.5,4.5 64.5,24,926.5,4.5,4.5
all plate-11 leg-right K y/12 0 2000,0,875,90,75 2000,16,875,90,75
all tube-11 leg-right W y/2 0 2000,15,875,39,39 1000,2446,875,39,39
50 stud-11 leg-right W y/12 0 2064.5,16,926.5,4.5,4.5 2064.5,24,926.5,4.5,4.5
all beam beam W z/2 0 1000,2450,-950,57,57 1000,2450,950,57,57
all hanger-left beam K y/12 2 1000,2356,-224,23,20 1000,2422,-224,23,20
all chain-left chain-left K y/2 0 1000,467,-224,5,5 1000,2365,-224,5,5
50 link-left0 chain-left W y/2 0 1000,488,-224,6,6 1000,499,-224,8,7 1000,511,-224,6,6
50 link-left1 chain-left W y/2 0 1000,579.65,-224,6,6 1000,590.65,-224,8,7 1000,602.65,-224,6,6
50 link-left2 chain-left W y/2 0 1000,671.3,-224,6,6 1000,682.3,-224,8,7 1000,694.3,-224,6,6
50 link-left3 chain-left W y/2 0 1000,762.95,-224,6,6 1000,773.95,-224,8,7 1000,785.95,-224,6,6
50 link-left4 chain-left W y/2 0 1000,854.6,-224,6,6 1000,865.6,-224,8,7 1000,877.6,-224,6,6
50 link-left5 chain-left W y/2 0 1000,946.25,-224,6,6 1000,957.25,-224,8,7 1000,969.25,-224,6,6
50 link-left6 chain-left W y/2 0 1000,1037.9,-224,6,6 1000,1048.9,-224,8,7 1000,1060.9,-224,6,6
50 link-left7 chain-left W y/2 0 1000,1129.55,-224,6,6 1000,1140.55,-224,8,7 1000,1152.55,-224,6,6
50 link-left8 chain-left W y/2 0 1000,1221.2,-224,6,6 1000,1232.2,-224,8,7 1000,1244.2,-224,6,6
50 link-left9 chain-left W y/2 0 1000,1312.85,-224,6,6 1000,1323.85,-224,8,7 1000,1335.85,-224,6,6
50 link-left10 chain-left W y/2 0 1000,1404.5,-224,6,6 1000,1415.5,-224,8,7 1000,1427.5,-224,6,6
50 link-left11 chain-left W y/2 0 1000,1496.15,-224,6,6 1000,1507.15,-224,8,7 1000,1519.15,-224,6,6
50 link-left12 chain-left W y/2 0 1000,1587.8,-224,6,6 1000,1598.8,-224,8,7 1000,1610.8,-224,6,6
50 link-left13 chain-left W y/2 0 1000,1679.45,-224,6,6 1000,1690.45,-224,8,7 1000,1702.45,-224,6,6
50 link-left14 chain-left W y/2 0 1000,1771.1,-224,6,6 1000,1782.1,-224,8,7 1000,1794.1,-224,6,6
50 link-left15 chain-left W y/2 0 1000,1862.75,-224,6,6 1000,1873.75,-224,8,7 1000,1885.75,-224,6,6
50 link-left16 chain-left W y/2 0 1000,1954.4,-224,6,6 1000,1965.4,-224,8,7 1000,1977.4,-224,6,6
50 link-left17 chain-left W y/2 0 1000,2046.05,-224,6,6 1000,2057.05,-224,8,7 1000,2069.05,-224,6,6
50 link-left18 chain-left W y/2 0 1000,2137.7,-224,6,6 1000,2148.7,-224,8,7 1000,2160.7,-224,6,6
50 link-left19 chain-left W y/2 0 1000,2229.35,-224,6,6 1000,2240.35,-224,8,7 1000,2252.35,-224,6,6
50 link-left20 chain-left W y/2 0 1000,2321,-224,6,6 1000,2332,-224,8,7 1000,2344,-224,6,6
100 link-left0 chain-left W y/2 0 1000,488,-224,6,6 1000,499,-224,8,7 1000,511,-224,6,6
100 link-left1 chain-left W y/2 0 1000,691.667,-224,6,6 1000,702.667,-224,8,7 1000,714.667,-224,6,6
100 link-left2 chain-left W y/2 0 1000,895.333,-224,6,6 1000,906.333,-224,8,7 1000,918.333,-224,6,6
100 link-left3 chain-left W y/2 0 1000,1099,-224,6,6 1000,1110,-224,8,7 1000,1122,-224,6,6
100 link-left4 chain-left W y/2 0 1000,1302.667,-224,6,6 1000,1313.667,-224,8,7 1000,1325.667,-224,6,6
100 link-left5 chain-left W y/2 0 1000,1506.333,-224,6,6 1000,1517.333,-224,8,7 1000,1529.333,-224,6,6
100 link-left6 chain-left W y/2 0 1000,1710,-224,6,6 1000,1721,-224,8,7 1000,1733,-224,6,6
100 link-left7 chain-left W y/2 0 1000,1913.667,-224,6,6 1000,1924.667,-224,8,7 1000,1936.667,-224,6,6
100 link-left8 chain-left W y/2 0 1000,2117.333,-224,6,6 1000,2128.333,-224,8,7 1000,2140.333,-224,6,6
100 link-left9 chain-left W y/2 0 1000,2321,-224,6,6 1000,2332,-224,8,7 1000,2344,-224,6,6
200 link-left0 chain-left W y/2 0 1000,488,-224,6,6 1000,499,-224,8,7 1000,511,-224,6,6
200 link-left1 chain-left W y/2 0 1000,946.25,-224,6,6 1000,957.25,-224,8,7 1000,969.25,-224,6,6
200 link-left2 chain-left W y/2 0 1000,1404.5,-224,6,6 1000,1415.5,-224,8,7 1000,1427.5,-224,6,6
200 link-left3 chain-left W y/2 0 1000,1862.75,-224,6,6 1000,1873.75,-224,8,7 1000,1885.75,-224,6,6
200 link-left4 chain-left W y/2 0 1000,2321,-224,6,6 1000,2332,-224,8,7 1000,2344,-224,6,6
all hanger-right beam K y/12 2 1000,2356,224,23,20 1000,2422,224,23,20
all chain-right chain-right K y/2 0 1000,467,224,5,5 1000,2365,224,5,5
50 link-right0 chain-right W y/2 0 1000,488,224,6,6 1000,499,224,8,7 1000,511,224,6,6
50 link-right1 chain-right W y/2 0 1000,579.65,224,6,6 1000,590.65,224,8,7 1000,602.65,224,6,6
50 link-right2 chain-right W y/2 0 1000,671.3,224,6,6 1000,682.3,224,8,7 1000,694.3,224,6,6
50 link-right3 chain-right W y/2 0 1000,762.95,224,6,6 1000,773.95,224,8,7 1000,785.95,224,6,6
50 link-right4 chain-right W y/2 0 1000,854.6,224,6,6 1000,865.6,224,8,7 1000,877.6,224,6,6
50 link-right5 chain-right W y/2 0 1000,946.25,224,6,6 1000,957.25,224,8,7 1000,969.25,224,6,6
50 link-right6 chain-right W y/2 0 1000,1037.9,224,6,6 1000,1048.9,224,8,7 1000,1060.9,224,6,6
50 link-right7 chain-right W y/2 0 1000,1129.55,224,6,6 1000,1140.55,224,8,7 1000,1152.55,224,6,6
50 link-right8 chain-right W y/2 0 1000,1221.2,224,6,6 1000,1232.2,224,8,7 1000,1244.2,224,6,6
50 link-right9 chain-right W y/2 0 1000,1312.85,224,6,6 1000,1323.85,224,8,7 1000,1335.85,224,6,6
50 link-right10 chain-right W y/2 0 1000,1404.5,224,6,6 1000,1415.5,224,8,7 1000,1427.5,224,6,6
50 link-right11 chain-right W y/2 0 1000,1496.15,224,6,6 1000,1507.15,224,8,7 1000,1519.15,224,6,6
50 link-right12 chain-right W y/2 0 1000,1587.8,224,6,6 1000,1598.8,224,8,7 1000,1610.8,224,6,6
50 link-right13 chain-right W y/2 0 1000,1679.45,224,6,6 1000,1690.45,224,8,7 1000,1702.45,224,6,6
50 link-right14 chain-right W y/2 0 1000,1771.1,224,6,6 1000,1782.1,224,8,7 1000,1794.1,224,6,6
50 link-right15 chain-right W y/2 0 1000,1862.75,224,6,6 1000,1873.75,224,8,7 1000,1885.75,224,6,6
50 link-right16 chain-right W y/2 0 1000,1954.4,224,6,6 1000,1965.4,224,8,7 1000,1977.4,224,6,6
50 link-right17 chain-right W y/2 0 1000,2046.05,224,6,6 1000,2057.05,224,8,7 1000,2069.05,224,6,6
50 link-right18 chain-right W y/2 0 1000,2137.7,224,6,6 1000,2148.7,224,8,7 1000,2160.7,224,6,6
50 link-right19 chain-right W y/2 0 1000,2229.35,224,6,6 1000,2240.35,224,8,7 1000,2252.35,224,6,6
50 link-right20 chain-right W y/2 0 1000,2321,224,6,6 1000,2332,224,8,7 1000,2344,224,6,6
100 link-right0 chain-right W y/2 0 1000,488,224,6,6 1000,499,224,8,7 1000,511,224,6,6
100 link-right1 chain-right W y/2 0 1000,691.667,224,6,6 1000,702.667,224,8,7 1000,714.667,224,6,6
100 link-right2 chain-right W y/2 0 1000,895.333,224,6,6 1000,906.333,224,8,7 1000,918.333,224,6,6
100 link-right3 chain-right W y/2 0 1000,1099,224,6,6 1000,1110,224,8,7 1000,1122,224,6,6
100 link-right4 chain-right W y/2 0 1000,1302.667,224,6,6 1000,1313.667,224,8,7 1000,1325.667,224,6,6
100 link-right5 chain-right W y/2 0 1000,1506.333,224,6,6 1000,1517.333,224,8,7 1000,1529.333,224,6,6
100 link-right6 chain-right W y/2 0 1000,1710,224,6,6 1000,1721,224,8,7 1000,1733,224,6,6
100 link-right7 chain-right W y/2 0 1000,1913.667,224,6,6 1000,1924.667,224,8,7 1000,1936.667,224,6,6
100 link-right8 chain-right W y/2 0 1000,2117.333,224,6,6 1000,2128.333,224,8,7 1000,2140.333,224,6,6
100 link-right9 chain-right W y/2 0 1000,2321,224,6,6 1000,2332,224,8,7 1000,2344,224,6,6
200 link-right0 chain-right W y/2 0 1000,488,224,6,6 1000,499,224,8,7 1000,511,224,6,6
200 link-right1 chain-right W y/2 0 1000,946.25,224,6,6 1000,957.25,224,8,7 1000,969.25,224,6,6
200 link-right2 chain-right W y/2 0 1000,1404.5,224,6,6 1000,1415.5,224,8,7 1000,1427.5,224,6,6
200 link-right3 chain-right W y/2 0 1000,1862.75,224,6,6 1000,1873.75,224,8,7 1000,1885.75,224,6,6
200 link-right4 chain-right W y/2 0 1000,2321,224,6,6 1000,2332,224,8,7 1000,2344,224,6,6
all seat seat K y/6 1 1000,427,0,91,250 1000,466,0,91,250
"""
def draw(a,s):
    plates(Kit("playground-swing",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("playground-swing",None,m),s,M,PLATES)
