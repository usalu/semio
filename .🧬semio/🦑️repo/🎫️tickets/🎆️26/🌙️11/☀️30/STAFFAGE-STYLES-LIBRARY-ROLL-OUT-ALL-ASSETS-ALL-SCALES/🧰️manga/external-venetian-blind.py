"""🖋️ A stack of eighteen folded metal lamellae runs on side guides in front of a recessed window."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['aluminium', 'glass', 'masonry', 'eps', 'steel', 'polyamide']
NOTES=text(*["A stack of eighteen folded metal lamellae runs on side guides in front of a recessed window.","Achtzehn gefaltete Metalllamellen laufen vor einem zurückgesetzten Fenster in Seitenführungen."])
DECISIONS=bilingual_decisions([["Independent Z bends and ladder tape ends.","Einzelne Z-Kantungen und Bandenden."],["Each lamella tilts with its own pivot.","Jede Lamelle kippt um ihr eigenes Lager."],["Even slat pitch below the headbox.","Gleiche Teilung unter dem Kopfkasten."],["Headbox, guides and stacked slats.","Kopfkasten, Führungen und Lamellenstapel."]],["A stack of eighteen folded metal lamellae runs on side guides in front of a recessed window.","Achtzehn gefaltete Metalllamellen laufen vor einem zurückgesetzten Fenster in Seitenführungen."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all sill-wall facade L y/12 2 -168,0,0,102,600 -168,892,0,102,600
all sill facade W y/12 0 -59.5,892,0,208.5,602 -59.5,923,0,208.5,602
all lintel facade W y/12 2 -154.5,2496,0,115.5,600 -154.5,2750,0,115.5,600
all glass facade L y/12 1 -82.5,934,0,10.5,569 -82.5,2489,0,10.5,569
all frame-top facade W y/12 0 -91.5,2445,0,43.5,600 -91.5,2500,0,43.5,600
all frame-bottom facade W y/12 0 -91.5,914,0,43.5,600 -91.5,972,0,43.5,600
all box box W y/12 0 75,2320,0,75,600 75,2530,0,75,600
all guide1 facade K y/12 0 85.5,923,-589,14.5,14 85.5,2430,-589,14.5,14
all guide1179 facade K y/12 0 85.5,923,589,14.5,14 85.5,2430,589,14.5,14
all slat0 slat-0 W x/12 0 40,2411,0,3,571 49,2412,0,2,573 118,2400,0,2,573 130,2398,0,3,571
50/100 tape0-3 cord-out-0 K y/2 5 130,2322,-407,2,2 130,2398,-407,2,2
50/100 tape0-817 cord-out-0 K y/2 5 130,2322,407,2,2 130,2398,407,2,2
all slat1 slat-1 W x/12 0 40,2331,0,3,571 49,2332,0,2,573 118,2320,0,2,573 130,2318,0,3,571
50/100 tape1-3 cord-out-1 K y/2 5 130,2242,-407,2,2 130,2318,-407,2,2
50/100 tape1-817 cord-out-1 K y/2 5 130,2242,407,2,2 130,2318,407,2,2
all slat2 slat-2 W x/12 0 40,2251,0,3,571 49,2252,0,2,573 118,2240,0,2,573 130,2238,0,3,571
50/100 tape2-3 cord-out-2 K y/2 5 130,2162,-407,2,2 130,2238,-407,2,2
50/100 tape2-817 cord-out-2 K y/2 5 130,2162,407,2,2 130,2238,407,2,2
all slat3 slat-3 W x/12 0 40,2171,0,3,571 49,2172,0,2,573 118,2160,0,2,573 130,2158,0,3,571
50/100 tape3-3 cord-out-3 K y/2 5 130,2082,-407,2,2 130,2158,-407,2,2
50/100 tape3-817 cord-out-3 K y/2 5 130,2082,407,2,2 130,2158,407,2,2
all slat4 slat-4 W x/12 0 40,2091,0,3,571 49,2092,0,2,573 118,2080,0,2,573 130,2078,0,3,571
50/100 tape4-3 cord-out-4 K y/2 5 130,2002,-407,2,2 130,2078,-407,2,2
50/100 tape4-817 cord-out-4 K y/2 5 130,2002,407,2,2 130,2078,407,2,2
all slat5 slat-5 W x/12 0 40,2011,0,3,571 49,2012,0,2,573 118,2000,0,2,573 130,1998,0,3,571
50/100 tape5-3 cord-out-5 K y/2 5 130,1922,-407,2,2 130,1998,-407,2,2
50/100 tape5-817 cord-out-5 K y/2 5 130,1922,407,2,2 130,1998,407,2,2
all slat6 slat-6 W x/12 0 40,1931,0,3,571 49,1932,0,2,573 118,1920,0,2,573 130,1918,0,3,571
50/100 tape6-3 cord-out-6 K y/2 5 130,1842,-407,2,2 130,1918,-407,2,2
50/100 tape6-817 cord-out-6 K y/2 5 130,1842,407,2,2 130,1918,407,2,2
all slat7 slat-7 W x/12 0 40,1851,0,3,571 49,1852,0,2,573 118,1840,0,2,573 130,1838,0,3,571
50/100 tape7-3 cord-out-7 K y/2 5 130,1762,-407,2,2 130,1838,-407,2,2
50/100 tape7-817 cord-out-7 K y/2 5 130,1762,407,2,2 130,1838,407,2,2
all slat8 slat-8 W x/12 0 40,1771,0,3,571 49,1772,0,2,573 118,1760,0,2,573 130,1758,0,3,571
50/100 tape8-3 cord-out-8 K y/2 5 130,1682,-407,2,2 130,1758,-407,2,2
50/100 tape8-817 cord-out-8 K y/2 5 130,1682,407,2,2 130,1758,407,2,2
all slat9 slat-9 W x/12 0 40,1691,0,3,571 49,1692,0,2,573 118,1680,0,2,573 130,1678,0,3,571
50/100 tape9-3 cord-out-9 K y/2 5 130,1602,-407,2,2 130,1678,-407,2,2
50/100 tape9-817 cord-out-9 K y/2 5 130,1602,407,2,2 130,1678,407,2,2
all slat10 slat-10 W x/12 0 40,1611,0,3,571 49,1612,0,2,573 118,1600,0,2,573 130,1598,0,3,571
50/100 tape10-3 cord-out-10 K y/2 5 130,1522,-407,2,2 130,1598,-407,2,2
50/100 tape10-817 cord-out-10 K y/2 5 130,1522,407,2,2 130,1598,407,2,2
all slat11 slat-11 W x/12 0 40,1531,0,3,571 49,1532,0,2,573 118,1520,0,2,573 130,1518,0,3,571
50/100 tape11-3 cord-out-11 K y/2 5 130,1442,-407,2,2 130,1518,-407,2,2
50/100 tape11-817 cord-out-11 K y/2 5 130,1442,407,2,2 130,1518,407,2,2
all slat12 slat-12 W x/12 0 40,1451,0,3,571 49,1452,0,2,573 118,1440,0,2,573 130,1438,0,3,571
50/100 tape12-3 cord-out-12 K y/2 5 130,1362,-407,2,2 130,1438,-407,2,2
50/100 tape12-817 cord-out-12 K y/2 5 130,1362,407,2,2 130,1438,407,2,2
all slat13 slat-13 W x/12 0 40,1371,0,3,571 49,1372,0,2,573 118,1360,0,2,573 130,1358,0,3,571
50/100 tape13-3 cord-out-13 K y/2 5 130,1282,-407,2,2 130,1358,-407,2,2
50/100 tape13-817 cord-out-13 K y/2 5 130,1282,407,2,2 130,1358,407,2,2
all slat14 slat-14 W x/12 0 40,1291,0,3,571 49,1292,0,2,573 118,1280,0,2,573 130,1278,0,3,571
50/100 tape14-3 cord-out-14 K y/2 5 130,1202,-407,2,2 130,1278,-407,2,2
50/100 tape14-817 cord-out-14 K y/2 5 130,1202,407,2,2 130,1278,407,2,2
all slat15 slat-15 W x/12 0 40,1211,0,3,571 49,1212,0,2,573 118,1200,0,2,573 130,1198,0,3,571
50/100 tape15-3 cord-out-15 K y/2 5 130,1122,-407,2,2 130,1198,-407,2,2
50/100 tape15-817 cord-out-15 K y/2 5 130,1122,407,2,2 130,1198,407,2,2
all slat16 slat-16 W x/12 0 40,1131,0,3,571 49,1132,0,2,573 118,1120,0,2,573 130,1118,0,3,571
50/100 tape16-3 cord-out-16 K y/2 5 130,1042,-407,2,2 130,1118,-407,2,2
50/100 tape16-817 cord-out-16 K y/2 5 130,1042,407,2,2 130,1118,407,2,2
all slat17 slat-17 W x/12 0 40,1051,0,3,571 49,1052,0,2,573 118,1040,0,2,573 130,1038,0,3,571
50/100 tape17-3 cord-out-17 K y/2 5 130,962,-407,2,2 130,1038,-407,2,2
50/100 tape17-817 cord-out-17 K y/2 5 130,962,407,2,2 130,1038,407,2,2
all bottom bottom-rail D y/12 0 85,975,0,45,585 85,995,0,45,585
"""
def draw(a,s):
    plates(Kit("external-venetian-blind",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("external-venetian-blind",None,m),s,M,PLATES)
