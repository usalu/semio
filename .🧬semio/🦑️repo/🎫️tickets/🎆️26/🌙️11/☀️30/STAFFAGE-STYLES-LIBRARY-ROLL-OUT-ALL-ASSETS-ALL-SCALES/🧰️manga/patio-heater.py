"""🖋️ A mushroom reflector crowns a perforated emitter, long mast and bottle housing."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['powder-steel', 'stainless-brushed', 'stainless-hot', 'alu-reflector', 'plastic-black', 'bottle-steel']
NOTES=text(*["A mushroom reflector crowns a perforated emitter, long mast and bottle housing.","Ein Pilzreflektor krönt einen gelochten Strahler, langen Mast und Flaschensockel."])
DECISIONS=bilingual_decisions([["Emitter bands, door latch and bottle details.","Strahlerbänder, Türverschluss und Flaschendetails."],["Perforation bands and reflector lip.","Lochbänder und Reflektorkante."],["Three emitter bands below the dome.","Drei Strahlerbänder unter der Haube."],["One dark burner below a pale reflector.","Dunkler Brenner unter hellem Reflektor."]],["A mushroom reflector crowns a perforated emitter, long mast and bottle housing.","Ein Pilzreflektor krönt einen gelochten Strahler, langen Mast und Flaschensockel."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all housing base W y/2 0 0,0,0,235,235 0,30,0,242,242 0,95,0,207,207 0,628,0,184,184 0,701,0,148,148 0,730,0,67,67
all bottle bottle K y/2 5 0,40,0,141,141 0,102,0,148,148 0,531,0,146,146 0,610,0,80,80
all door door W y/4 0 0,108,-169,124,30 0,641,-158,111,22
all pole pole W y/2 1 0,714,0,42,42 0,1658,0,40,40
all head burner-head K y/2 1 0,1648,0,81,81 0,1755,0,101,101 0,1794,0,122,122
all emitter burner-head W y/2 2 0,1783,0,121,121 0,1998,0,107,107 0,2029,0,93,93
all dome reflector W y/2 3 0,2025,0,393,393 0,2040,0,400,400 0,2100,0,348,348 0,2185,0,202,202 0,2240,0,67,67 0,2250,0,29,29
all knob knob K y/12 4 103,1724,0,13,15 103,1754,0,13,15
50 band-0 burner-head K y/2 2 0,1810,0,120.2,120.2 0,1816,0,120.2,120.2
50 band-1 burner-head K y/2 2 0,1832.857,0,118.829,118.829 0,1838.857,0,118.829,118.829
50 band-2 burner-head K y/2 2 0,1855.714,0,117.457,117.457 0,1861.714,0,117.457,117.457
50 band-3 burner-head K y/2 2 0,1878.571,0,116.086,116.086 0,1884.571,0,116.086,116.086
50 band-4 burner-head K y/2 2 0,1901.429,0,114.714,114.714 0,1907.429,0,114.714,114.714
50 band-5 burner-head K y/2 2 0,1924.286,0,113.343,113.343 0,1930.286,0,113.343,113.343
50 band-6 burner-head K y/2 2 0,1947.143,0,111.971,111.971 0,1953.143,0,111.971,111.971
50 band-7 burner-head K y/2 2 0,1970,0,110.6,110.6 0,1976,0,110.6,110.6
100 band-0 burner-head K y/2 2 0,1810,0,120.2,120.2 0,1816,0,120.2,120.2
100 band-1 burner-head K y/2 2 0,1850,0,117.8,117.8 0,1856,0,117.8,117.8
100 band-2 burner-head K y/2 2 0,1890,0,115.4,115.4 0,1896,0,115.4,115.4
100 band-3 burner-head K y/2 2 0,1930,0,113,113 0,1936,0,113,113
100 band-4 burner-head K y/2 2 0,1970,0,110.6,110.6 0,1976,0,110.6,110.6
200 band-0 burner-head K y/2 2 0,1810,0,120.2,120.2 0,1816,0,120.2,120.2
200 band-1 burner-head K y/2 2 0,1890,0,115.4,115.4 0,1896,0,115.4,115.4
200 band-2 burner-head K y/2 2 0,1970,0,110.6,110.6 0,1976,0,110.6,110.6
500 band-0 burner-head K y/2 2 0,1810,0,120.2,120.2 0,1816,0,120.2,120.2
all wheel-0 wheels K z/2 4 -239,50,-192,50,50 -239,50,-168,50,50
all wheel-1 wheels K z/2 4 -239,50,168,50,50 -239,50,192,50,50
50/100 latch door K y/12 1 86,491,-185.5,11,6.5 86,526,-185.5,11,6.5
"""
def draw(a,s):
    plates(Kit("patio-heater",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("patio-heater",None,m),s,M,PLATES)
