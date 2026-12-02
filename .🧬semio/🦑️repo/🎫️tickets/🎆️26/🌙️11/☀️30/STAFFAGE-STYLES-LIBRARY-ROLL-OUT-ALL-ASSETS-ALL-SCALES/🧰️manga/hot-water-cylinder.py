"""🖋️ A domed insulated tank rises from a dark plinth with side stubs and a thermometer."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['foam-jacket', 'cap-plastic', 'powder-steel', 'window-glass', 'brass', 'enamelled-steel', 'magnesium']
NOTES=text(*["A domed insulated tank rises from a dark plinth with side stubs and a thermometer.","Ein gewölbter Speicher steht auf dunklem Sockel mit Seitenstutzen und Thermometer."])
DECISIONS=bilingual_decisions([["Gauge needle, seams and valve unions.","Zeiger, Mantelfugen und Ventilmuttern."],["Four jacket bands.","Vier Mantelabschnitte."],["Thermometer and domed cover.","Thermometer und gewölbter Deckel."],["Continuous rounded cylinder.","Durchgehender runder Speicher."]],["A domed insulated tank rises from a dark plinth with side stubs and a thermometer.","Ein gewölbter Speicher steht auf dunklem Sockel mit Seitenstutzen und Thermometer."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all plinth base K y/2 2 0,0,0,262,262 0,61,0,282,282
all jacket4 zone-4 W y/2 0 0,60,0,295,295 0,67,0,300,300 0,385,0,300,300 0,390,0,297,297
all jacket3 zone-3 W y/2 0 0,390,0,295,295 0,397,0,300,300 0,715,0,300,300 0,720,0,297,297
all jacket2 zone-2 W y/2 0 0,720,0,295,295 0,727,0,300,300 0,1045,0,300,300 0,1050,0,297,297
all jacket1 zone-1 W y/2 0 0,1050,0,295,295 0,1057,0,300,300 0,1375,0,300,300 0,1380,0,297,297
all dome cap L y/2 1 0,1380,0,300,300 0,1410,0,290,290 0,1454,0,222,222 0,1480,0,96,96
all stub0 connections L x/2 4 280.5,259,0,20,20 330,259,0,20,20
all stub1 connections L x/2 4 -330,1210,0,20,20 -280.5,1210,0,20,20
all gauge zone-2 W z/2 3 0,885,-310,39,39 0,885,-292,41,41
all hand needle K x/2 2 -15,875,-311,3,3 13,901,-311,3,3
50/100 tick zone-2 K y/2 2 0,910,-311,2,2 0,917,-311,2,2
"""
def draw(a,s):
    plates(Kit("hot-water-cylinder",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("hot-water-cylinder",None,m),s,M,PLATES)
