"""🖋️ Two pocket-spring mattresses and their slatted bases lie above dismantled pine rails."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['pine-aged', 'spruce-batten', 'birch-slat', 'birch-slat-new', 'pp-cap', 'steel-fitting', 'ticking-faded', 'pocket-spring', 'webbing', 'moving-blanket', 'hardware-bag']
NOTES=text(*["Two pocket-spring mattresses and their slatted bases lie above dismantled pine rails.","Zwei Federkernmatratzen und ihre Lattenroste liegen auf zerlegten Kiefernzargen."])
DECISIONS=bilingual_decisions([["Slats, bindings and mattress piping.","Latten, Bindungen und Matratzenkeder."],["Paired mattress bands and separate headboard.","Zwei Matratzenbänder und separates Kopfteil."],["A few broad slats show each base.","Wenige breite Latten zeigen jeden Rost."],["Two mattresses define the bundle.","Zwei Matratzen kennzeichnen das Bündel."]],["Two pocket-spring mattresses and their slatted bases lie above dismantled pine rails.","Zwei Federkernmatratzen und ihre Lattenroste liegen auf zerlegten Kiefernzargen."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all blanket blanket W y/12 9 1180,0,0,1200,900 1180,6,0,1200,900
all beam beam K y/12 1 1102,6,0,1025,32 1102,104,0,1025,32
all head headboard W y/12 0 560,207,0,460,838 560,249,0,460,838
all foot footboard W y/12 0 1895,206,0,210,838 1895,244,0,210,838
all leg leg K y/12 0 1168.5,186,0,65.5,24 1168.5,228,0,65.5,24
all rail-l rail-l W y/12 0 1102.5,6,814,1002.5,15 1102.5,183,814,1002.5,15
all frame-la base-l K y/12 1 1102,81,36,1000,14 1102,120,36,1000,14
all frame-lb base-l K y/12 1 1102,81,778,1000,14 1102,120,778,1000,14
50 slat-l0 base-l W y/12 2 160,109,407,29,375 160,128,407,29,375
50 slat-l1 base-l W y/12 2 330.909,109,407,29,375 330.909,128,407,29,375
50 slat-l2 base-l W y/12 2 501.818,109,407,29,375 501.818,128,407,29,375
50 slat-l3 base-l W y/12 3 672.727,109,407,29,375 672.727,128,407,29,375
50 slat-l4 base-l W y/12 2 843.636,109,407,29,375 843.636,128,407,29,375
50 slat-l5 base-l W y/12 2 1014.545,109,407,29,375 1014.545,128,407,29,375
50 slat-l6 base-l W y/12 2 1185.455,109,407,29,375 1185.455,128,407,29,375
50 slat-l7 base-l W y/12 2 1356.364,109,407,29,375 1356.364,128,407,29,375
50 slat-l8 base-l W y/12 2 1527.273,109,407,29,375 1527.273,128,407,29,375
50 slat-l9 base-l W y/12 2 1698.182,109,407,29,375 1698.182,128,407,29,375
50 slat-l10 base-l W y/12 2 1869.091,109,407,29,375 1869.091,128,407,29,375
50 slat-l11 base-l W y/12 2 2040,109,407,29,375 2040,128,407,29,375
100 slat-l0 base-l W y/12 2 160,109,407,29,375 160,128,407,29,375
100 slat-l1 base-l W y/12 2 473.333,109,407,29,375 473.333,128,407,29,375
100 slat-l2 base-l W y/12 2 786.667,109,407,29,375 786.667,128,407,29,375
100 slat-l3 base-l W y/12 3 1100,109,407,29,375 1100,128,407,29,375
100 slat-l4 base-l W y/12 2 1413.333,109,407,29,375 1413.333,128,407,29,375
100 slat-l5 base-l W y/12 2 1726.667,109,407,29,375 1726.667,128,407,29,375
100 slat-l6 base-l W y/12 2 2040,109,407,29,375 2040,128,407,29,375
200 slat-l0 base-l W y/12 2 160,109,407,29,375 160,128,407,29,375
200 slat-l1 base-l W y/12 2 786.667,109,407,29,375 786.667,128,407,29,375
200 slat-l2 base-l W y/12 2 1413.333,109,407,29,375 1413.333,128,407,29,375
200 slat-l3 base-l W y/12 3 2040,109,407,29,375 2040,128,407,29,375
500 slat-l0 base-l W y/12 2 160,109,407,29,375 160,128,407,29,375
500 slat-l1 base-l W y/12 2 2040,109,407,29,375 2040,128,407,29,375
all mattress-l mattress-l W y/8 6 1103,277,407,983,387 1103,300,407,1000,398 1103,449,407,999,398 1103,476,407,980,386
50/100 welt-l mattress-l K y/12 6 1103.5,439,803.5,978.5,2.5 1103.5,444,803.5,978.5,2.5
all rail-r rail-r W y/12 0 1102.5,6,-814,1002.5,15 1102.5,183,-814,1002.5,15
all frame-ra base-r K y/12 1 1102,81,-778,1000,14 1102,120,-778,1000,14
all frame-rb base-r K y/12 1 1102,81,-36,1000,14 1102,120,-36,1000,14
50 slat-r0 base-r W y/12 2 160,109,-407,29,375 160,128,-407,29,375
50 slat-r1 base-r W y/12 2 330.909,109,-407,29,375 330.909,128,-407,29,375
50 slat-r2 base-r W y/12 2 501.818,109,-407,29,375 501.818,128,-407,29,375
50 slat-r3 base-r W y/12 3 672.727,109,-407,29,375 672.727,128,-407,29,375
50 slat-r4 base-r W y/12 2 843.636,109,-407,29,375 843.636,128,-407,29,375
50 slat-r5 base-r W y/12 2 1014.545,109,-407,29,375 1014.545,128,-407,29,375
50 slat-r6 base-r W y/12 2 1185.455,109,-407,29,375 1185.455,128,-407,29,375
50 slat-r7 base-r W y/12 2 1356.364,109,-407,29,375 1356.364,128,-407,29,375
50 slat-r8 base-r W y/12 2 1527.273,109,-407,29,375 1527.273,128,-407,29,375
50 slat-r9 base-r W y/12 2 1698.182,109,-407,29,375 1698.182,128,-407,29,375
50 slat-r10 base-r W y/12 2 1869.091,109,-407,29,375 1869.091,128,-407,29,375
50 slat-r11 base-r W y/12 2 2040,109,-407,29,375 2040,128,-407,29,375
100 slat-r0 base-r W y/12 2 160,109,-407,29,375 160,128,-407,29,375
100 slat-r1 base-r W y/12 2 473.333,109,-407,29,375 473.333,128,-407,29,375
100 slat-r2 base-r W y/12 2 786.667,109,-407,29,375 786.667,128,-407,29,375
100 slat-r3 base-r W y/12 3 1100,109,-407,29,375 1100,128,-407,29,375
100 slat-r4 base-r W y/12 2 1413.333,109,-407,29,375 1413.333,128,-407,29,375
100 slat-r5 base-r W y/12 2 1726.667,109,-407,29,375 1726.667,128,-407,29,375
100 slat-r6 base-r W y/12 2 2040,109,-407,29,375 2040,128,-407,29,375
200 slat-r0 base-r W y/12 2 160,109,-407,29,375 160,128,-407,29,375
200 slat-r1 base-r W y/12 2 786.667,109,-407,29,375 786.667,128,-407,29,375
200 slat-r2 base-r W y/12 2 1413.333,109,-407,29,375 1413.333,128,-407,29,375
200 slat-r3 base-r W y/12 3 2040,109,-407,29,375 2040,128,-407,29,375
500 slat-r0 base-r W y/12 2 160,109,-407,29,375 160,128,-407,29,375
500 slat-r1 base-r W y/12 2 2040,109,-407,29,375 2040,128,-407,29,375
all mattress-r mattress-r W y/8 6 1103,277,-407,983,387 1103,300,-407,1000,398 1103,449,-407,999,398 1103,476,-407,980,386
50/100 welt-r mattress-r K y/12 6 1103.5,439,-10.5,978.5,2.5 1103.5,444,-10.5,978.5,2.5
"""
def draw(a,s):
    plates(Kit("used-double-bed",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-double-bed",None,m),s,M,PLATES)
