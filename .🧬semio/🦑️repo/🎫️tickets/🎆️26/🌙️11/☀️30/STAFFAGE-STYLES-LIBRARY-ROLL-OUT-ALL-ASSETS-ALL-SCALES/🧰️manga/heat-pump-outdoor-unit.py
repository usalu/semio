"""🖋️ A single fan sits behind a domed guard beside the sealed compressor bay."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['powder-coat', 'aluminium', 'galvanised-steel', 'rubber', 'copper', 'painted-steel', 'stainless-steel']
NOTES=text(*["A single fan sits behind a domed guard beside the sealed compressor bay.","Ein Einzellüfter sitzt hinter einem gewölbten Gitter neben dem Verdichterfach."])
DECISIONS=bilingual_decisions([["Domed guard ribs, hub and coil louvres","Gitterrippen, Nabe und Lamellen"],["Louvre bank and hinged cover","Lamellenfeld und Klappdeckel"],["Fan opening and compressor bay","Lüfteröffnung und Verdichterfach"],["Single fan and supported cabinet","Einzellüfter und Gehäusefüße"]],["A single fan sits behind a domed guard beside the sealed compressor bay.","Ein Einzellüfter sitzt hinter einem gewölbten Gitter neben dem Verdichterfach."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot-0 unit K y/6 3 0.5,0,-369,204.5,55 0.5,79,-369,204.5,55
all foot-2 unit K y/6 3 0.5,0,369,204.5,55 0.5,79,369,204.5,55
all pan unit D y/12 2 -4.5,78,0,229.5,552 -4.5,111,0,229.5,552
all case unit W y/12 0 -19,110,0,206,550 -19,1410,0,206,550
all column unit L y/12 0 195.5,120,370,8.5,171 195.5,1395,370,8.5,171
all lid lid W y/12 0 -4.5,1409,0,239.5,557 -4.5,1450,0,239.5,557
all coil-side unit D y/12 1 -26,182,-552.5,182,2.5 -26,1338,-552.5,182,2.5
all louvre-0 unit W y/12 2 -28,208,-554.5,173,2.5 -28,219,-554.5,173,2.5
50 louvre-1 unit W y/12 2 -28,290,-554.5,173,2.5 -28,301,-554.5,173,2.5
all louvre-2 unit W y/12 2 -28,372,-554.5,173,2.5 -28,383,-554.5,173,2.5
50 louvre-3 unit W y/12 2 -28,454,-554.5,173,2.5 -28,465,-554.5,173,2.5
all louvre-4 unit W y/12 2 -28,536,-554.5,173,2.5 -28,547,-554.5,173,2.5
50 louvre-5 unit W y/12 2 -28,618,-554.5,173,2.5 -28,629,-554.5,173,2.5
all louvre-6 unit W y/12 2 -28,700,-554.5,173,2.5 -28,711,-554.5,173,2.5
50 louvre-7 unit W y/12 2 -28,782,-554.5,173,2.5 -28,793,-554.5,173,2.5
all louvre-8 unit W y/12 2 -28,864,-554.5,173,2.5 -28,875,-554.5,173,2.5
50 louvre-9 unit W y/12 2 -28,946,-554.5,173,2.5 -28,957,-554.5,173,2.5
all louvre-10 unit W y/12 2 -28,1028,-554.5,173,2.5 -28,1039,-554.5,173,2.5
50 louvre-11 unit W y/12 2 -28,1110,-554.5,173,2.5 -28,1121,-554.5,173,2.5
all louvre-12 unit W y/12 2 -28,1192,-554.5,173,2.5 -28,1203,-554.5,173,2.5
50 louvre-13 unit W y/12 2 -28,1274,-554.5,173,2.5 -28,1285,-554.5,173,2.5
all rim-0 unit D y/2 6 206,800,154,5,5 206,916.336,130.859,5,5
all rim-1 unit D y/2 6 206,916.336,130.859,5,5 206,1014.96,64.96,5,5
all rim-2 unit D z/2 6 206,1080.859,-33.664,5,5 206,1014.96,64.96,5,5
all rim-3 unit D z/2 6 206,1104,-150,5,5 206,1080.859,-33.664,5,5
all rim-4 unit D z/2 6 206,1080.859,-266.336,5,5 206,1104,-150,5,5
all rim-5 unit D z/2 6 206,1014.96,-364.96,5,5 206,1080.859,-266.336,5,5
all rim-6 unit D y/2 6 206,916.336,-430.859,5,5 206,1014.96,-364.96,5,5
all rim-7 unit D y/2 6 206,800,-454,5,5 206,916.336,-430.859,5,5
all rim-8 unit D y/2 6 206,683.664,-430.859,5,5 206,800,-454,5,5
all rim-9 unit D y/2 6 206,585.04,-364.96,5,5 206,683.664,-430.859,5,5
all rim-10 unit D z/2 6 206,585.04,-364.96,5,5 206,519.141,-266.336,5,5
all rim-11 unit D z/2 6 206,519.141,-266.336,5,5 206,496,-150,5,5
all rim-12 unit D z/2 6 206,496,-150,5,5 206,519.141,-33.664,5,5
all rim-13 unit D z/2 6 206,519.141,-33.664,5,5 206,585.04,64.96,5,5
all rim-14 unit D y/2 6 206,585.04,64.96,5,5 206,683.664,130.859,5,5
all rim-15 unit D y/2 6 206,683.664,130.859,5,5 206,800,154,5,5
100 mid-0 unit D y/2 6 225,800,77,5,5 225,886.869,59.721,5,5
100 mid-1 unit D y/2 6 225,886.869,59.721,5,5 225,960.513,10.513,5,5
100 mid-2 unit D z/2 6 225,1009.721,-63.131,5,5 225,960.513,10.513,5,5
100 mid-3 unit D z/2 6 225,1027,-150,5,5 225,1009.721,-63.131,5,5
100 mid-4 unit D z/2 6 225,1009.721,-236.869,5,5 225,1027,-150,5,5
100 mid-5 unit D z/2 6 225,960.513,-310.513,5,5 225,1009.721,-236.869,5,5
100 mid-6 unit D y/2 6 225,886.869,-359.721,5,5 225,960.513,-310.513,5,5
100 mid-7 unit D y/2 6 225,800,-377,5,5 225,886.869,-359.721,5,5
100 mid-8 unit D y/2 6 225,713.131,-359.721,5,5 225,800,-377,5,5
100 mid-9 unit D y/2 6 225,639.487,-310.513,5,5 225,713.131,-359.721,5,5
100 mid-10 unit D z/2 6 225,639.487,-310.513,5,5 225,590.279,-236.869,5,5
100 mid-11 unit D z/2 6 225,590.279,-236.869,5,5 225,573,-150,5,5
100 mid-12 unit D z/2 6 225,573,-150,5,5 225,590.279,-63.131,5,5
100 mid-13 unit D z/2 6 225,590.279,-63.131,5,5 225,639.487,10.513,5,5
100 mid-14 unit D y/2 6 225,639.487,10.513,5,5 225,713.131,59.721,5,5
100 mid-15 unit D y/2 6 225,713.131,59.721,5,5 225,800,77,5,5
50 inner-0 unit D y/2 6 225,800,-4,5,5 225,855.872,-15.114,5,5
50 inner-1 unit D y/2 6 225,855.872,-15.114,5,5 225,903.238,-46.762,5,5
50 inner-2 unit D z/2 6 225,934.886,-94.128,5,5 225,903.238,-46.762,5,5
50 inner-3 unit D z/2 6 225,946,-150,5,5 225,934.886,-94.128,5,5
50 inner-4 unit D z/2 6 225,934.886,-205.872,5,5 225,946,-150,5,5
50 inner-5 unit D z/2 6 225,903.238,-253.238,5,5 225,934.886,-205.872,5,5
50 inner-6 unit D y/2 6 225,855.872,-284.886,5,5 225,903.238,-253.238,5,5
50 inner-7 unit D y/2 6 225,800,-296,5,5 225,855.872,-284.886,5,5
50 inner-8 unit D y/2 6 225,744.128,-284.886,5,5 225,800,-296,5,5
50 inner-9 unit D y/2 6 225,696.762,-253.238,5,5 225,744.128,-284.886,5,5
50 inner-10 unit D z/2 6 225,696.762,-253.238,5,5 225,665.114,-205.872,5,5
50 inner-11 unit D z/2 6 225,665.114,-205.872,5,5 225,654,-150,5,5
50 inner-12 unit D z/2 6 225,654,-150,5,5 225,665.114,-94.128,5,5
50 inner-13 unit D z/2 6 225,665.114,-94.128,5,5 225,696.762,-46.762,5,5
50 inner-14 unit D y/2 6 225,696.762,-46.762,5,5 225,744.128,-15.114,5,5
50 inner-15 unit D y/2 6 225,744.128,-15.114,5,5 225,800,-4,5,5
all blade-0 fan L z/3 5 195,800,-108,37,37 195,944.621,75.629,37,37
all blade-1 fan L y/3 5 195,839.944,-137.021,37,37 195,1059.277,-217.82,37,37
all blade-2 fan L z/3 5 195,815.621,-417.544,37,37 195,824.687,-183.979,37,37
all blade-3 fan L y/3 5 195,550.377,-247.532,37,37 195,775.313,-183.979,37,37
all blade-4 fan L z/3 5 195,760.056,-137.021,37,37 195,630.104,57.266,37,37
all hub fan D x/2 5 197,800,-150,55,55 220,800,-150,47,47
"""
def draw(a,s):
    plates(Kit("heat-pump-outdoor-unit",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("heat-pump-outdoor-unit",None,m),s,M,PLATES)
