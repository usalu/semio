"""🖋️ Robinia slats follow a reclining curve between two buried portal footings."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['robinia-weathered', 'steel-coated-weathered', 'steel-rusted', 'concrete-c25']
NOTES=text(*["Robinia slats follow a reclining curve between two buried portal footings.","Robinienlatten folgen einer Liegekurve zwischen zwei eingelassenen Portalfundamenten."])
DECISIONS=bilingual_decisions([["Twenty-four slats and uneven timber wear.","Vierundzwanzig Latten und ungleiche Abnutzung."],["Fourteen slats follow the sloping back.","Vierzehn Latten folgen der Rückenneigung."],["Eight broad boards retain the hip hollow.","Acht breite Bretter erhalten die Sitzmulde."],["Four slat groups describe the profile.","Vier Lattengruppen zeigen das Profil."]],["Robinia slats follow a reclining curve between two buried portal footings.","Robinienlatten folgen einer Liegekurve zwischen zwei eingelassenen Portalfundamenten."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all concrete-head footing-head W y/12 3 500,-500,0,125,400 500,0,0,125,400
all post-head0 leg-head K y/12 1 500,0,-269,21,22 500,477,-269,21,22
50/100 shoe-head0 leg-head W y/12 2 500,0,-269,42,40 500,13,-269,42,40
all post-head1 leg-head K y/12 1 500,0,269,21,22 500,477,269,21,22
50/100 shoe-head1 leg-head W y/12 2 500,0,269,42,40 500,13,269,42,40
all concrete-foot footing-foot W y/12 3 1550,-500,0,125,400 1550,0,0,125,400
all post-foot0 leg-foot K y/12 1 1550,0,-269,21,22 1550,383,-269,21,22
50/100 shoe-foot0 leg-foot W y/12 2 1550,0,-269,42,40 1550,13,-269,42,40
all post-foot1 leg-foot K y/12 1 1550,0,269,21,22 1550,383,269,21,22
50/100 shoe-foot1 leg-foot W y/12 2 1550,0,269,42,40 1550,13,269,42,40
all rail-00 stringer-back K x/5 1 0,711,-272,19,9 200,644,-272,19,9 490,472,-272,19,9 860,321,-272,19,9
all rail-01 stringer-leg K x/5 1 860,321,-272,19,9 1080,319,-272,19,9 1350,370,-272,19,9 1560,385,-272,19,9 1999,308,-272,19,9
all rail-10 stringer-back K x/5 1 0,711,272,19,9 200,644,272,19,9 490,472,272,19,9 860,321,272,19,9
all rail-11 stringer-leg K x/5 1 860,321,272,19,9 1080,319,272,19,9 1350,370,272,19,9 1560,385,272,19,9 1999,308,272,19,9
50 slat-0 stringer-back W x/10 0 2,748.33,0,15,350 81.292,721.767,0,15,350
50 slat-1 stringer-back W x/10 0 85.292,720.427,0,15,350 164.583,693.865,0,15,350
50 slat-2 stringer-back W x/10 0 168.583,692.525,0,15,350 247.875,653.605,0,15,350
50 slat-3 stringer-back W x/10 0 251.875,651.233,0,15,350 331.167,604.205,0,15,350
50 slat-4 stringer-back W x/10 0 335.167,601.832,0,15,350 414.458,554.804,0,15,350
50 slat-5 stringer-back W x/10 0 418.458,552.432,0,15,350 497.75,506.837,0,15,350
50 slat-6 stringer-back W x/10 0 501.75,505.205,0,15,350 581.042,472.845,0,15,350
50 slat-7 stringer-back W x/10 0 585.042,471.213,0,15,350 664.333,438.853,0,15,350
50 slat-8 stringer-back W x/10 0 668.333,437.221,0,15,350 747.625,404.861,0,15,350
50 slat-9 stringer-back W x/10 0 751.625,403.229,0,15,350 830.917,370.869,0,15,350
50 slat-10 stringer-leg W x/10 0 834.917,369.237,0,15,350 914.208,358.507,0,15,350
50 slat-11 stringer-leg W x/10 0 918.208,358.471,0,15,350 997.5,357.75,0,15,350
50 slat-12 stringer-leg W x/10 0 1001.5,357.714,0,15,350 1080.792,357.15,0,15,350
50 slat-13 stringer-leg W x/10 0 1084.792,357.905,0,15,350 1164.083,372.882,0,15,350
50 slat-14 stringer-leg W x/10 0 1168.083,373.638,0,15,350 1247.375,388.615,0,15,350
50 slat-15 stringer-leg W x/10 0 1251.375,389.371,0,15,350 1330.667,404.348,0,15,350
50 slat-16 stringer-leg W x/10 0 1334.667,405.104,0,15,350 1413.958,412.568,0,15,350
50 slat-17 stringer-leg W x/10 0 1417.958,412.854,0,15,350 1497.25,418.518,0,15,350
50 slat-18 stringer-leg W x/10 0 1501.25,418.804,0,15,350 1580.542,419.397,0,15,350
50 slat-19 stringer-leg W x/10 0 1584.542,418.695,0,15,350 1663.833,404.788,0,15,350
50 slat-20 stringer-leg W x/10 0 1667.833,404.086,0,15,350 1747.125,390.179,0,15,350
50 slat-21 stringer-leg W x/10 0 1751.125,389.477,0,15,350 1830.417,375.569,0,15,350
50 slat-22 stringer-leg W x/10 0 1834.417,374.868,0,15,350 1913.708,360.96,0,15,350
50 slat-23 stringer-leg W x/10 0 1917.708,360.258,0,15,350 1997,346.351,0,15,350
100 slat-0 stringer-back W x/10 0 2,748.33,0,15,350 140.786,701.837,0,15,350
100 slat-1 stringer-back W x/10 0 144.786,700.497,0,15,350 283.571,632.433,0,15,350
100 slat-2 stringer-back W x/10 0 287.571,630.061,0,15,350 426.357,547.747,0,15,350
100 slat-3 stringer-back W x/10 0 430.357,545.374,0,15,350 569.143,477.701,0,15,350
100 slat-4 stringer-back W x/10 0 573.143,476.069,0,15,350 711.929,419.429,0,15,350
100 slat-5 stringer-back W x/10 0 715.929,417.797,0,15,350 854.714,361.157,0,15,350
100 slat-6 stringer-leg W x/10 0 858.714,359.525,0,15,350 997.5,357.75,0,15,350
100 slat-7 stringer-leg W x/10 0 1001.5,357.714,0,15,350 1140.286,368.387,0,15,350
100 slat-8 stringer-leg W x/10 0 1144.286,369.143,0,15,350 1283.071,395.358,0,15,350
100 slat-9 stringer-leg W x/10 0 1287.071,396.113,0,15,350 1425.857,413.418,0,15,350
100 slat-10 stringer-leg W x/10 0 1429.857,413.704,0,15,350 1568.643,421.484,0,15,350
100 slat-11 stringer-leg W x/10 0 1572.643,420.782,0,15,350 1711.429,396.44,0,15,350
100 slat-12 stringer-leg W x/10 0 1715.429,395.738,0,15,350 1854.214,371.395,0,15,350
100 slat-13 stringer-leg W x/10 0 1858.214,370.694,0,15,350 1997,346.351,0,15,350
200 slat-0 stringer-back W x/10 0 2,748.33,0,15,350 247.875,653.605,0,15,350
200 slat-1 stringer-back W x/10 0 251.875,651.233,0,15,350 497.75,506.837,0,15,350
200 slat-2 stringer-back W x/10 0 501.75,505.205,0,15,350 747.625,404.861,0,15,350
200 slat-3 stringer-leg W x/10 0 751.625,403.229,0,15,350 997.5,357.75,0,15,350
200 slat-4 stringer-leg W x/10 0 1001.5,357.714,0,15,350 1247.375,388.615,0,15,350
200 slat-5 stringer-leg W x/10 0 1251.375,389.371,0,15,350 1497.25,418.518,0,15,350
200 slat-6 stringer-leg W x/10 0 1501.25,418.804,0,15,350 1747.125,390.179,0,15,350
200 slat-7 stringer-leg W x/10 0 1751.125,389.477,0,15,350 1997,346.351,0,15,350
500 slat-0 stringer-back W x/10 0 2,748.33,0,15,350 497.75,506.837,0,15,350
500 slat-1 stringer-back W x/10 0 501.75,505.205,0,15,350 997.5,357.75,0,15,350
500 slat-2 stringer-leg W x/10 0 1001.5,357.714,0,15,350 1497.25,418.518,0,15,350
500 slat-3 stringer-leg W x/10 0 1501.25,418.804,0,15,350 1997,346.351,0,15,350
"""
def draw(a,s):
    plates(Kit("used-sun-lounger-bench",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-sun-lounger-bench",None,m),s,M,PLATES)
