"""🖋️ An open service cabinet reveals two exchangers and a scroll compressor."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['softwood', 'galvanised-steel', 'painted-steel', 'casing-panel', 'acoustic-foam', 'compressor-steel', 'copper', 'brass', 'armaflex', 'stainless-steel', 'steel-pipe', 'cast-iron', 'polymer', 'rubber', 'stainless-hose', 'aluminium']
NOTES=text(*["An open service cabinet reveals two exchangers and a scroll compressor.","Der offene Schaltschrank zeigt zwei Tauscher und einen Scrollverdichter."])
DECISIONS=bilingual_decisions([["Hose caps and pipe bends","Schlauchkappen und Rohrbögen"],["Exchanger plates and pumps","Tauscherplatten und Pumpen"],["Open front with main circuit","Offene Front mit Hauptkreis"],["Cabinet and pallet","Schrank und Palette"]],["An open service cabinet reveals two exchangers and a scroll compressor.","Der offene Schaltschrank zeigt zwei Tauscher und einen Scrollverdichter."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all skid-0 pallet L y/12 0 0,0,-245,400,35 0,85,-245,400,35
all skid-1 pallet L y/12 0 0,0,-15,400,35 0,85,-15,400,35
all skid-2 pallet L y/12 0 0,0,215,400,35 0,85,215,400,35
all board-0 pallet W y/12 0 -311,85,0,89,300 -311,144,0,89,300
all board-1 pallet W y/12 0 -101,85,0,89,300 -101,144,0,89,300
all board-2 pallet W y/12 0 109,85,0,89,300 109,144,0,89,300
all board-3 pallet W y/12 0 319,85,0,89,300 319,144,0,89,300
all pan unit D y/12 1 0,164,0,350,300 0,203,0,350,300
all side-0 unit W y/12 3 0,203,-290,350,10 0,1314,-290,350,10
all side-2 unit W y/12 3 0,203,290,350,10 0,1314,290,350,10
all back unit L y/12 2 -339,203,0,11,288 -339,1314,0,11,288
all roof unit W y/12 3 0,1280,0,350,300 0,1314,0,350,300
all compressor unit D y/2 5 130,210,-98,90,90 130,265,-98,110,110 130,650,-98,108,108 130,690,-98,55,55
all plate-0 unit L y/5 9 125,470,119.5,95,39.5 125,927,119.5,95,39.5
50 pleat-0-0 unit K y/12 9 221.5,493,119.5,1.5,39.5 221.5,499,119.5,1.5,39.5
50 pleat-0-1 unit K y/12 9 221.5,554,119.5,1.5,39.5 221.5,560,119.5,1.5,39.5
50 pleat-0-2 unit K y/12 9 221.5,615,119.5,1.5,39.5 221.5,621,119.5,1.5,39.5
50 pleat-0-3 unit K y/12 9 221.5,676,119.5,1.5,39.5 221.5,682,119.5,1.5,39.5
50 pleat-0-4 unit K y/12 9 221.5,737,119.5,1.5,39.5 221.5,743,119.5,1.5,39.5
50 pleat-0-5 unit K y/12 9 221.5,798,119.5,1.5,39.5 221.5,804,119.5,1.5,39.5
50 pleat-0-6 unit K y/12 9 221.5,859,119.5,1.5,39.5 221.5,865,119.5,1.5,39.5
all riser-0 unit D y/2 6 24,700,80,16,16 24,1389,80,16,16
all cap-0 unit K y/12 12 23.5,1389,80,19.5,19 23.5,1420,80,19.5,19
all plate-1 unit L y/5 9 125,470,224.5,95,39.5 125,927,224.5,95,39.5
50 pleat-1-0 unit K y/12 9 221.5,493,224.5,1.5,39.5 221.5,499,224.5,1.5,39.5
50 pleat-1-1 unit K y/12 9 221.5,554,224.5,1.5,39.5 221.5,560,224.5,1.5,39.5
50 pleat-1-2 unit K y/12 9 221.5,615,224.5,1.5,39.5 221.5,621,224.5,1.5,39.5
50 pleat-1-3 unit K y/12 9 221.5,676,224.5,1.5,39.5 221.5,682,224.5,1.5,39.5
50 pleat-1-4 unit K y/12 9 221.5,737,224.5,1.5,39.5 221.5,743,224.5,1.5,39.5
50 pleat-1-5 unit K y/12 9 221.5,798,224.5,1.5,39.5 221.5,804,224.5,1.5,39.5
50 pleat-1-6 unit K y/12 9 221.5,859,224.5,1.5,39.5 221.5,865,224.5,1.5,39.5
all riser-1 unit D y/2 6 24,700,185,16,16 24,1389,185,16,16
all cap-1 unit K y/12 12 23.5,1389,185,19.5,19 23.5,1420,185,19.5,19
all circulator-0 unit D x/2 11 110,967,90,52,52 210,967,90,64,64 245,967,90,48,48
all circulator-1 unit D x/2 11 110,967,-104,52,52 210,967,-104,64,64 245,967,-104,48,48
"""
def draw(a,s):
    plates(Kit("used-brine-water-heat-pump",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-brine-water-heat-pump",None,m),s,M,PLATES)
