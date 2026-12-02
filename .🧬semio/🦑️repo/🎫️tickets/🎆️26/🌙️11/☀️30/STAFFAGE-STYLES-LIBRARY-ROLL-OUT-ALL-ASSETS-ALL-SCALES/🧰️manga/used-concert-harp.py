"""🖋️ A covered pedal harp rides on a carpeted trolley; its curved neck spans the soundboard and gold column."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['spruce-varnished', 'maple-lacquer', 'gold-leaf-worn', 'brass-tarnished', 'steel-nickel', 'pedal-rubber', 'rubber-black', 'wound-string', 'gut-string', 'nylon-string', 'padded-nylon', 'plywood-birch', 'carpet-felt', 'pine-batten', 'polyurethane-grey', 'steel-zinc']
NOTES=text(*["A covered pedal harp rides on a carpeted trolley; its curved neck spans the soundboard and gold column.","Eine verhüllte Pedalharfe steht auf einem Rollbrett. Ihr geschwungener Hals überspannt Klangdecke und Goldsäule."])
DECISIONS=bilingual_decisions([["Forty-seven strings, seven pedals and moving cover.","Siebenundvierzig Saiten, sieben Pedale und Hülle."],["String groups, crown and brassy pedals.","Saitengruppen, Krone und Messingpedale."],["Strings bridge the curved triangular frame.","Saiten überspannen den dreieckigen Rahmen."],["Column and soundbox frame the string opening.","Säule und Klangkörper rahmen die Saitenöffnung."]],["A covered pedal harp rides on a carpeted trolley; its curved neck spans the soundboard and gold column.","Eine verhüllte Pedalharfe steht auf einem Rollbrett. Ihr geschwungener Hals überspannt Klangdecke und Goldsäule."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all trolley trolley W y/12 11 260,56,0,340,248 260,91,0,340,248
all castor-rear0 castors-rear K z/2 14 -10,25,-204,25,25 -10,25,-182,25,25
all castor-rear1 castors-rear K z/2 14 -10,25,182,25,25 -10,25,204,25,25
all castor-front0 castors-front K z/2 14 530,25,-204,25,25 530,25,-182,25,25
all castor-front1 castors-front K z/2 14 530,25,182,25,25 530,25,204,25,25
all base harp K y/5 1 287,91,0,280,210 299,160,0,279,205 315,223,0,236,184
all column column W y/2 2 480,222,0,59,59 480,300,0,72,72 480,390,0,47,47 480,1724,0,44,44 480,1818,0,69,69
all neck neck W x/3 1 -472,1421,0,61,80 -327,1460,0,62,70 -126,1548,0,47,56 81,1544,0,58,52 237,1637,0,69,54 432,1815,0,72,71 500,1842,0,68,66
all soundbox soundbox W y/3 0 345,257,0,112,171 232,420,0,113,177 -180,1046,0,96,124 -478,1434,0,66,79
50 string-0 strings W y/2 7 -423,1404,0,1.3,1.3 -423,1453,0,1.3,1.3
50 string-1 strings K y/2 7 -404.609,1379.87,0,1.3,1.3 -404.609,1453.184,0,1.3,1.3
50 string-2 strings K y/2 7 -386.217,1355.739,0,1.3,1.3 -386.217,1453.737,0,1.3,1.3
50 string-3 strings K y/2 7 -367.826,1331.609,0,1.3,1.3 -367.826,1454.659,0,1.3,1.3
50 string-4 strings K y/2 7 -349.435,1307.478,0,1.3,1.3 -349.435,1455.949,0,1.3,1.3
50 string-5 strings K y/2 7 -331.043,1283.348,0,1.3,1.3 -331.043,1457.608,0,1.3,1.3
50 string-6 strings K y/2 7 -312.652,1259.217,0,1.3,1.3 -312.652,1459.635,0,1.3,1.3
50 string-7 strings W y/2 7 -294.261,1235.087,0,1.3,1.3 -294.261,1462.031,0,1.3,1.3
50 string-8 strings K y/2 7 -275.87,1210.957,0,1.3,1.3 -275.87,1464.796,0,1.3,1.3
50 string-9 strings K y/2 7 -257.478,1186.826,0,1.3,1.3 -257.478,1467.929,0,1.3,1.3
50 string-10 strings K y/2 7 -239.087,1162.696,0,1.3,1.3 -239.087,1471.431,0,1.3,1.3
50 string-11 strings K y/2 7 -220.696,1138.565,0,1.3,1.3 -220.696,1475.302,0,1.3,1.3
50 string-12 strings K y/2 7 -202.304,1114.435,0,1.3,1.3 -202.304,1479.541,0,1.3,1.3
50 string-13 strings K y/2 7 -183.913,1090.304,0,1.3,1.3 -183.913,1484.148,0,1.3,1.3
50 string-14 strings W y/2 8 -165.522,1066.174,0,1.3,1.3 -165.522,1489.125,0,1.3,1.3
50 string-15 strings K y/2 8 -147.13,1042.043,0,1.3,1.3 -147.13,1494.47,0,1.3,1.3
50 string-16 strings K y/2 8 -128.739,1017.913,0,1.3,1.3 -128.739,1500.183,0,1.3,1.3
50 string-17 strings K y/2 8 -110.348,993.783,0,1.3,1.3 -110.348,1506.266,0,1.3,1.3
50 string-18 strings K y/2 8 -91.957,969.652,0,1.3,1.3 -91.957,1512.716,0,1.3,1.3
50 string-19 strings K y/2 8 -73.565,945.522,0,1.3,1.3 -73.565,1519.536,0,1.3,1.3
50 string-20 strings K y/2 8 -55.174,921.391,0,1.3,1.3 -55.174,1526.724,0,1.3,1.3
50 string-21 strings W y/2 8 -36.783,897.261,0,1.3,1.3 -36.783,1534.281,0,1.3,1.3
50 string-22 strings K y/2 8 -18.391,873.13,0,1.3,1.3 -18.391,1542.206,0,1.3,1.3
50 string-23 strings K y/2 8 0,849,0,1.3,1.3 0,1550.5,0,1.3,1.3
50 string-24 strings K y/2 8 18.391,824.87,0,1.3,1.3 18.391,1559.163,0,1.3,1.3
50 string-25 strings K y/2 8 36.783,800.739,0,1.3,1.3 36.783,1568.194,0,1.3,1.3
50 string-26 strings K y/2 8 55.174,776.609,0,1.3,1.3 55.174,1577.594,0,1.3,1.3
50 string-27 strings K y/2 8 73.565,752.478,0,1.3,1.3 73.565,1587.362,0,1.3,1.3
50 string-28 strings W y/2 8 91.957,728.348,0,1.3,1.3 91.957,1597.499,0,1.3,1.3
50 string-29 strings K y/2 8 110.348,704.217,0,1.3,1.3 110.348,1608.005,0,1.3,1.3
50 string-30 strings K y/2 8 128.739,680.087,0,1.3,1.3 128.739,1618.879,0,1.3,1.3
50 string-31 strings K y/2 8 147.13,655.957,0,1.3,1.3 147.13,1630.122,0,1.3,1.3
50 string-32 strings K y/2 8 165.522,631.826,0,1.3,1.3 165.522,1641.733,0,1.3,1.3
50 string-33 strings K y/2 8 183.913,607.696,0,1.3,1.3 183.913,1653.714,0,1.3,1.3
50 string-34 strings K y/2 8 202.304,583.565,0,1.3,1.3 202.304,1666.062,0,1.3,1.3
50 string-35 strings W y/2 8 220.696,559.435,0,1.3,1.3 220.696,1678.78,0,1.3,1.3
50 string-36 strings K y/2 8 239.087,535.304,0,1.3,1.3 239.087,1691.866,0,1.3,1.3
50 string-37 strings K y/2 8 257.478,511.174,0,1.3,1.3 257.478,1705.32,0,1.3,1.3
50 string-38 strings K y/2 8 275.87,487.043,0,1.3,1.3 275.87,1719.144,0,1.3,1.3
50 string-39 strings K y/2 8 294.261,462.913,0,1.3,1.3 294.261,1733.336,0,1.3,1.3
50 string-40 strings K y/2 8 312.652,438.783,0,1.3,1.3 312.652,1747.896,0,1.3,1.3
50 string-41 strings K y/2 8 331.043,414.652,0,1.3,1.3 331.043,1762.825,0,1.3,1.3
50 string-42 strings W y/2 8 349.435,390.522,0,1.3,1.3 349.435,1778.123,0,1.3,1.3
50 string-43 strings K y/2 8 367.826,366.391,0,1.3,1.3 367.826,1793.789,0,1.3,1.3
50 string-44 strings K y/2 8 386.217,342.261,0,1.3,1.3 386.217,1809.824,0,1.3,1.3
50 string-45 strings K y/2 8 404.609,318.13,0,1.3,1.3 404.609,1826.228,0,1.3,1.3
50 string-46 strings K y/2 8 423,294,0,1.3,1.3 423,1843,0,1.3,1.3
100 string-0 strings W y/2 7 -423,1404,0,2.5,2.5 -423,1453,0,2.5,2.5
100 string-1 strings K y/2 7 -382.714,1351.143,0,2.5,2.5 -382.714,1453.884,0,2.5,2.5
100 string-2 strings K y/2 7 -342.429,1298.286,0,2.5,2.5 -342.429,1456.537,0,2.5,2.5
100 string-3 strings K y/2 7 -302.143,1245.429,0,2.5,2.5 -302.143,1460.959,0,2.5,2.5
100 string-4 strings K y/2 7 -261.857,1192.571,0,2.5,2.5 -261.857,1467.15,0,2.5,2.5
100 string-5 strings K y/2 7 -221.571,1139.714,0,2.5,2.5 -221.571,1475.109,0,2.5,2.5
100 string-6 strings K y/2 7 -181.286,1086.857,0,2.5,2.5 -181.286,1484.837,0,2.5,2.5
100 string-7 strings W y/2 8 -141,1034,0,2.5,2.5 -141,1496.333,0,2.5,2.5
100 string-8 strings K y/2 8 -100.714,981.143,0,2.5,2.5 -100.714,1509.599,0,2.5,2.5
100 string-9 strings K y/2 8 -60.429,928.286,0,2.5,2.5 -60.429,1524.633,0,2.5,2.5
100 string-10 strings K y/2 8 -20.143,875.429,0,2.5,2.5 -20.143,1541.435,0,2.5,2.5
100 string-11 strings K y/2 8 20.143,822.571,0,2.5,2.5 20.143,1560.007,0,2.5,2.5
100 string-12 strings K y/2 8 60.429,769.714,0,2.5,2.5 60.429,1580.347,0,2.5,2.5
100 string-13 strings K y/2 8 100.714,716.857,0,2.5,2.5 100.714,1602.456,0,2.5,2.5
100 string-14 strings W y/2 8 141,664,0,2.5,2.5 141,1626.333,0,2.5,2.5
100 string-15 strings K y/2 8 181.286,611.143,0,2.5,2.5 181.286,1651.98,0,2.5,2.5
100 string-16 strings K y/2 8 221.571,558.286,0,2.5,2.5 221.571,1679.395,0,2.5,2.5
100 string-17 strings K y/2 8 261.857,505.429,0,2.5,2.5 261.857,1708.578,0,2.5,2.5
100 string-18 strings K y/2 8 302.143,452.571,0,2.5,2.5 302.143,1739.531,0,2.5,2.5
100 string-19 strings K y/2 8 342.429,399.714,0,2.5,2.5 342.429,1772.252,0,2.5,2.5
100 string-20 strings K y/2 8 382.714,346.857,0,2.5,2.5 382.714,1806.741,0,2.5,2.5
100 string-21 strings W y/2 8 423,294,0,2.5,2.5 423,1843,0,2.5,2.5
200 string-0 strings W y/2 7 -423,1404,0,2.5,2.5 -423,1453,0,2.5,2.5
200 string-1 strings K y/2 7 -346.091,1303.091,0,2.5,2.5 -346.091,1456.223,0,2.5,2.5
200 string-2 strings K y/2 7 -269.182,1202.182,0,2.5,2.5 -269.182,1465.893,0,2.5,2.5
200 string-3 strings K y/2 7 -192.273,1101.273,0,2.5,2.5 -192.273,1482.008,0,2.5,2.5
200 string-4 strings K y/2 8 -115.364,1000.364,0,2.5,2.5 -115.364,1504.57,0,2.5,2.5
200 string-5 strings K y/2 8 -38.455,899.455,0,2.5,2.5 -38.455,1533.579,0,2.5,2.5
200 string-6 strings K y/2 8 38.455,798.545,0,2.5,2.5 38.455,1569.033,0,2.5,2.5
200 string-7 strings W y/2 8 115.364,697.636,0,2.5,2.5 115.364,1610.934,0,2.5,2.5
200 string-8 strings K y/2 8 192.273,596.727,0,2.5,2.5 192.273,1659.281,0,2.5,2.5
200 string-9 strings K y/2 8 269.182,495.818,0,2.5,2.5 269.182,1714.074,0,2.5,2.5
200 string-10 strings K y/2 8 346.091,394.909,0,2.5,2.5 346.091,1775.314,0,2.5,2.5
200 string-11 strings K y/2 8 423,294,0,2.5,2.5 423,1843,0,2.5,2.5
500 string-0 strings W y/2 7 -423,1404,0,2.5,2.5 -423,1453,0,2.5,2.5
500 string-1 strings K y/2 7 -253.8,1182,0,2.5,2.5 -253.8,1468.6,0,2.5,2.5
500 string-2 strings K y/2 8 -84.6,960,0,2.5,2.5 -84.6,1515.4,0,2.5,2.5
500 string-3 strings K y/2 8 84.6,738,0,2.5,2.5 84.6,1593.4,0,2.5,2.5
500 string-4 strings K y/2 8 253.8,516,0,2.5,2.5 253.8,1702.6,0,2.5,2.5
500 string-5 strings K y/2 8 423,294,0,2.5,2.5 423,1843,0,2.5,2.5
all pedal-d pedal-d K x/4 5 85,157,140,9,9 199,176,140,9,9
all pedal-c pedal-c K x/4 5 85,157,100,9,9 199,176,100,9,9
all pedal-b pedal-b K x/4 5 85,157,60,9,9 199,176,60,9,9
all pedal-e pedal-e K x/4 5 85,157,-60,9,9 199,176,-60,9,9
all pedal-f pedal-f K x/4 5 85,157,-100,9,9 199,176,-100,9,9
all pedal-g pedal-g K x/4 5 85,157,-140,9,9 199,176,-140,9,9
all pedal-a pedal-a K x/4 5 85,157,-180,9,9 199,176,-180,9,9
all cover cover W y/4 10 15,100,0,553,254 16,325,0,552,233 -13,1300,0,519,144 -18,1511,0,522,134 243,1730,0,284,112 445,1912,0,104,96 465,1956,0,65,57
50/100 patch cover K y/12 10 373.5,1834,84,39.5,12 373.5,1869,84,39.5,12
50/100/200 strap trolley K y/12 12 260,80,0,333,246 260,89,0,333,246
"""
def draw(a,s):
    plates(Kit("used-concert-harp",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-concert-harp",None,m),s,M,PLATES)
