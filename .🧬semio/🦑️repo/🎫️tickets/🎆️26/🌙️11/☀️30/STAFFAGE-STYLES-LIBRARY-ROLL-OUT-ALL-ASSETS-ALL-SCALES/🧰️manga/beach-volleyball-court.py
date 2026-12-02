"""🖋️ Dark webbing frames an unbroken white sand rectangle with shallow foot marks."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['sand-quartz', 'tape-webbing', 'elastic-cord', 'hdpe-anchor']
NOTES=text(*["Dark webbing frames an unbroken white sand rectangle with shallow foot marks.","Dunkle Gurtbänder rahmen das ungeteilte Sandfeld mit flachen Fußspuren."])
DECISIONS=bilingual_decisions([["Paired landing and approach prints, corner ripples","Landespuren, Anlauftritte und Eckrippel"],["Boundary tapes and selected footprints","Grenzbänder und ausgewählte Tritte"],["Four tapes around open sand","Vier Bänder um freien Sand"],["Sand bed and outer playing boundary","Sandbett und Spielfeldrand"]],["Dark webbing frames an unbroken white sand rectangle with shallow foot marks.","Dunkle Gurtbänder rahmen das ungeteilte Sandfeld mit flachen Fußspuren."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all sand-bed sand W x/12 0 -13000,-200,0,200,9000 13000,-200,0,200,9000
all baseline-0 sand K x/12 1 -8000,2.5,0,2.5,4000 -7950,2.5,0,2.5,4000
all sideline-0 sand K x/12 1 -8000,2.5,-3975,2.5,25 8000,2.5,-3975,2.5,25
all baseline-2 sand K x/12 1 7950,2.5,0,2.5,4000 8000,2.5,0,2.5,4000
all sideline-2 sand K x/12 1 -8000,2.5,3975,2.5,25 8000,2.5,3975,2.5,25
50/100 print-0 tread L x/2 0 -7363,3,-2410,3,24 -7301,3,-2405,3,44 -7238,3,-2402,3,39 -7189,3,-2401,3,27
50 print-1 tread L x/2 0 -7123,3,-2170,3,24 -7061,3,-2165,3,44 -6998,3,-2162,3,39 -6949,3,-2161,3,27
50 print-2 tread L x/2 0 -6323,3,1070,3,24 -6261,3,1075,3,44 -6198,3,1078,3,39 -6149,3,1079,3,27
50 print-3 tread L x/2 0 -6103,3,1280,3,24 -6041,3,1285,3,44 -5978,3,1288,3,39 -5929,3,1289,3,27
50/100 print-4 tread L x/2 0 -4763,3,-1140,3,24 -4701,3,-1135,3,44 -4638,3,-1132,3,39 -4589,3,-1131,3,27
50 print-5 tread L x/2 0 -4523,3,-970,3,24 -4461,3,-965,3,44 -4398,3,-962,3,39 -4349,3,-961,3,27
50 print-6 tread L x/2 0 -3773,3,1870,3,24 -3711,3,1875,3,44 -3648,3,1878,3,39 -3599,3,1879,3,27
50 print-7 tread L x/2 0 -3593,3,2060,3,24 -3531,3,2065,3,44 -3468,3,2068,3,39 -3419,3,2069,3,27
50/100 print-8 tread L x/2 0 -1363,3,-730,3,24 -1301,3,-725,3,44 -1238,3,-722,3,39 -1189,3,-721,3,27
50 print-9 tread L x/2 0 -1163,3,-537,3,24 -1101,3,-532,3,44 -1038,3,-529,3,39 -989,3,-528,3,27
50 print-10 tread L x/2 0 -693,3,550,3,24 -631,3,555,3,44 -568,3,558,3,39 -519,3,559,3,27
50 print-11 tread L x/2 0 -561,3,760,3,24 -499,3,765,3,44 -436,3,768,3,39 -387,3,769,3,27
50/100 print-12 tread L x/2 0 627,3,-1660,3,24 689,3,-1655,3,44 752,3,-1652,3,39 801,3,-1651,3,27
50 print-13 tread L x/2 0 814,3,-1470,3,24 876,3,-1465,3,44 939,3,-1462,3,39 988,3,-1461,3,27
50 print-14 tread L x/2 0 977,3,620,3,24 1039,3,625,3,44 1102,3,628,3,39 1151,3,629,3,27
50 print-15 tread L x/2 0 1167,3,830,3,24 1229,3,835,3,44 1292,3,838,3,39 1341,3,839,3,27
50/100 print-16 tread L x/2 0 2687,3,90,3,24 2749,3,95,3,44 2812,3,98,3,39 2861,3,99,3,27
50 print-17 tread L x/2 0 2897,3,280,3,24 2959,3,285,3,44 3022,3,288,3,39 3071,3,289,3,27
50 print-18 tread L x/2 0 4527,3,2370,3,24 4589,3,2375,3,44 4652,3,2378,3,39 4701,3,2379,3,27
50 print-19 tread L x/2 0 4727,3,2540,3,24 4789,3,2545,3,44 4852,3,2548,3,39 4901,3,2549,3,27
50/100 print-20 tread L x/2 0 6447,3,-1790,3,24 6509,3,-1785,3,44 6572,3,-1782,3,39 6621,3,-1781,3,27
50 print-21 tread L x/2 0 6677,3,-1575,3,24 6739,3,-1570,3,44 6802,3,-1567,3,39 6851,3,-1566,3,27
50 print-22 tread L x/2 0 7107,3,1460,3,24 7169,3,1465,3,44 7232,3,1468,3,39 7281,3,1469,3,27
50 print-23 tread L x/2 0 7327,3,1640,3,24 7389,3,1645,3,44 7452,3,1648,3,39 7501,3,1649,3,27
50 ripple-0 ripples L x/2 0 -10900,3,6410,3,3 -10330,3,6740,3,3
50 ripple-1 ripples L x/2 0 -10823,3,6489,3,3 -10240,3,6813,3,3
50 ripple-2 ripples L x/2 0 -10746,3,6568,3,3 -10150,3,6886,3,3
50 ripple-3 ripples L x/2 0 -10669,3,6647,3,3 -10060,3,6959,3,3
50 ripple-4 ripples L x/2 0 -10592,3,6726,3,3 -9970,3,7032,3,3
50 ripple-5 ripples L x/2 0 -10515,3,6805,3,3 -9880,3,7105,3,3
50 ripple-6 ripples L x/2 0 -10438,3,6884,3,3 -9790,3,7178,3,3
"""
def draw(a,s):
    plates(Kit("beach-volleyball-court",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("beach-volleyball-court",None,m),s,M,PLATES)
