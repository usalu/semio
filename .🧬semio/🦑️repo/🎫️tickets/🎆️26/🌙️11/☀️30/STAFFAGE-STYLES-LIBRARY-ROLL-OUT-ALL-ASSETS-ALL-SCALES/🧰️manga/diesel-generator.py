"""🖋️ A louvred container carries a roof silencer and a hinged discharge hood."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['container-steel', 'exhaust-steel', 'aluminium', 'galvanised-steel', 'acoustic-wool']
NOTES=text(*["A louvred container carries a roof silencer and a hinged discharge hood.","Ein Lamellencontainer trägt Dachschalldämpfer und eine klappbare Ausblashaube."])
DECISIONS=bilingual_decisions([["Individual louvres and silencer straps","Einzellamellen und Schalldämpferbänder"],["Stack flap and outlet hood","Auspuffklappe und Ausblashaube"],["Louvre banks and roof silhouette","Lamellenfelder und Dachkontur"],["Container, hood and exhaust","Container, Haube und Auspuff"]],["A louvred container carries a roof silencer and a hinged discharge hood.","Ein Lamellencontainer trägt Dachschalldämpfer und eine klappbare Ausblashaube."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all base container D y/12 0 0,0,0,3030,1220 0,144,0,3030,1220
all shell container W y/12 0 0,144,0,3012,1219 0,2590,0,3012,1219
all grille-00 container D y/12 2 -2020,430,-1222,550,4 -2020,2100,-1222,550,4
100 slat-000 container W x/8 2 -2528,545,-1230,14,14 -1512,545,-1230,14,14
100 slat-001 container W x/8 2 -2528,743,-1230,14,14 -1512,743,-1230,14,14
100 slat-002 container W x/8 2 -2528,941,-1230,14,14 -1512,941,-1230,14,14
100 slat-003 container W x/8 2 -2528,1139,-1230,14,14 -1512,1139,-1230,14,14
100 slat-004 container W x/8 2 -2528,1337,-1230,14,14 -1512,1337,-1230,14,14
100 slat-005 container W x/8 2 -2528,1535,-1230,14,14 -1512,1535,-1230,14,14
100 slat-006 container W x/8 2 -2528,1733,-1230,14,14 -1512,1733,-1230,14,14
100 slat-007 container W x/8 2 -2528,1931,-1230,14,14 -1512,1931,-1230,14,14
all grille-01 container D y/12 2 1590,430,-1222,550,4 1590,2100,-1222,550,4
100 slat-010 container W x/8 2 1082,545,-1230,14,14 2098,545,-1230,14,14
100 slat-011 container W x/8 2 1082,743,-1230,14,14 2098,743,-1230,14,14
100 slat-012 container W x/8 2 1082,941,-1230,14,14 2098,941,-1230,14,14
100 slat-013 container W x/8 2 1082,1139,-1230,14,14 2098,1139,-1230,14,14
100 slat-014 container W x/8 2 1082,1337,-1230,14,14 2098,1337,-1230,14,14
100 slat-015 container W x/8 2 1082,1535,-1230,14,14 2098,1535,-1230,14,14
100 slat-016 container W x/8 2 1082,1733,-1230,14,14 2098,1733,-1230,14,14
100 slat-017 container W x/8 2 1082,1931,-1230,14,14 2098,1931,-1230,14,14
all door-0 container W y/12 0 -151.5,203,-1222,803.5,6 -151.5,2311,-1222,803.5,6
all grille-20 container D y/12 2 -2020,430,1222,550,4 -2020,2100,1222,550,4
100 slat-200 container W x/8 2 -2528,545,1230,14,14 -1512,545,1230,14,14
100 slat-201 container W x/8 2 -2528,743,1230,14,14 -1512,743,1230,14,14
100 slat-202 container W x/8 2 -2528,941,1230,14,14 -1512,941,1230,14,14
100 slat-203 container W x/8 2 -2528,1139,1230,14,14 -1512,1139,1230,14,14
100 slat-204 container W x/8 2 -2528,1337,1230,14,14 -1512,1337,1230,14,14
100 slat-205 container W x/8 2 -2528,1535,1230,14,14 -1512,1535,1230,14,14
100 slat-206 container W x/8 2 -2528,1733,1230,14,14 -1512,1733,1230,14,14
100 slat-207 container W x/8 2 -2528,1931,1230,14,14 -1512,1931,1230,14,14
all grille-21 container D y/12 2 1590,430,1222,550,4 1590,2100,1222,550,4
100 slat-210 container W x/8 2 1082,545,1230,14,14 2098,545,1230,14,14
100 slat-211 container W x/8 2 1082,743,1230,14,14 2098,743,1230,14,14
100 slat-212 container W x/8 2 1082,941,1230,14,14 2098,941,1230,14,14
100 slat-213 container W x/8 2 1082,1139,1230,14,14 2098,1139,1230,14,14
100 slat-214 container W x/8 2 1082,1337,1230,14,14 2098,1337,1230,14,14
100 slat-215 container W x/8 2 1082,1535,1230,14,14 2098,1535,1230,14,14
100 slat-216 container W x/8 2 1082,1733,1230,14,14 2098,1733,1230,14,14
100 slat-217 container W x/8 2 1082,1931,1230,14,14 2098,1931,1230,14,14
all door-2 container W y/12 0 -151.5,203,1222,803.5,6 -151.5,2311,1222,803.5,6
all silencer silencer L x/2 1 -2010,2930,0,226,260 -599,2930,0,226,260
all stack stack D y/2 1 -1190,3090,0,107,107 -1190,3460,0,107,107
all rain-cap cap-flap W x/6 1 -1330,3500,0,43,43 -1049,3470,0,43,43
all hood outlet-hood L x/8 3 1900,2740,0,163,896 2350,2890,0,316,1060 3030,2912,0,338,1080
all outlet outlet-flap D y/12 3 3035.5,2600,0,10.5,1052 3035.5,3250,0,10.5,1052
50 clamp-0 silencer D y/3 1 -1856,2710,0,14,263 -1856,3152,0,14,263
50 clamp-1 silencer D y/3 1 -1366,2710,0,14,263 -1366,3152,0,14,263
50 clamp-2 silencer D y/3 1 -876,2710,0,14,263 -876,3152,0,14,263
"""
def draw(a,s):
    plates(Kit("diesel-generator",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("diesel-generator",None,m),s,M,PLATES)
