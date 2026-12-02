"""🖋️ A glass register sits above the marked Ferraris disc and terminal hood."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['abs-plastic', 'polycarbonate', 'aluminium-disc', 'steel-zinc', 'copper-winding']
NOTES=text(*["A glass register sits above the marked Ferraris disc and terminal hood.","Ein Zählwerkfenster sitzt über markierter Ferrarisscheibe und Klemmenhaube."])
DECISIONS=bilingual_decisions([["Individual number drums and disc marker.","Einzelne Zählrollen und Scheibenmarke."],["Framed register and disc edge.","Zählwerkrahmen und Scheibenkante."],["Register window above terminal hood.","Zählwerkfenster über Klemmenhaube."],["Stepped meter cover.","Gestuftes Zählergehäuse."]],["A glass register sits above the marked Ferraris disc and terminal hood.","Ein Zählwerkfenster sitzt über markierter Ferrarisscheibe und Klemmenhaube."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
50/100 back body K y/12 0 0,-106,-48.5,66,10.5 0,106,-48.5,66,10.5
200/500 back body K y/12 0 0,-106,-48.5,66,10.5 0,94,-48.5,66,10.5
50/100 case body W y/7 0 0,-53,2,64,44 0,103,2,64,44
200/500 case body W y/7 0 0,-53,2,64,44 0,94,2,64,44
50/100 register-surround body D y/6 1 0,3,50,47,5 0,69,50,47,5
200/500 register-surround body D y/6 1 0,3,50,47,5 0,69,50,47,5
50/100 roller-slot body K y/12 0 0,32,55.5,36,1.5 0,55,55.5,36,1.5
200/500 roller-slot body K y/12 0 0,32,55.5,36,1.5 0,55,55.5,36,1.5
50/100 numeral3 body W y/12 0 -25.5,39,57,1.5,1 -25.5,49,57,1.5,1
50/100 numeral15 body W y/12 0 -13.5,39,57,1.5,1 -13.5,49,57,1.5,1
50/100 numeral27 body W y/12 0 -1.5,39,57,1.5,1 -1.5,49,57,1.5,1
50/100 numeral39 body W y/12 0 10.5,39,57,1.5,1 10.5,49,57,1.5,1
50/100 numeral51 body W y/12 0 22.5,39,57,1.5,1 22.5,49,57,1.5,1
50/100 numeral60 body W y/12 0 31.5,39,57,1.5,1 31.5,49,57,1.5,1
50/100 terminal body L y/12 0 0,-100,5,57,44 0,-50,5,57,44
200/500 terminal body L y/12 0 0,-100,5,57,44 0,-50,5,57,44
50/100 aluminium disc W y/2 2 0,-32,4,45,47 0,-28,4,45,47
200/500 aluminium disc W y/2 2 0,-32,4,45,47 0,-28,4,45,47
50/100 disc-window body D y/12 1 0,-37,52.5,44,5.5 0,-21,52.5,44,5.5
200/500 disc-window body D y/12 1 0,-37,52.5,44,5.5 0,-21,52.5,44,5.5
50/100 disc-line body W y/12 2 0,-31,58.5,34,0.5 0,-28,58.5,34,0.5
200/500 disc-line body W y/12 2 0,-31,58.5,34,0.5 0,-28,58.5,34,0.5
50/100 mark body K y/12 2 -0.5,-32,59.1,2.5,0.1 -0.5,-27,59.1,2.5,0.1
"""
def draw(a,s):
    plates(Kit("electricity-meter",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("electricity-meter",None,m),s,M,PLATES)
