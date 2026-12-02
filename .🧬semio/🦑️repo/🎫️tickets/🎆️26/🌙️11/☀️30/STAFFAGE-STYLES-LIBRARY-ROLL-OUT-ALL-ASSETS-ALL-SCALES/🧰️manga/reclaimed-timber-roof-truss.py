"""🖋️ An upright Fink truss spans its timber stillage with bolted plates at the W-web nodes."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['softwood-weathered', 'softwood-sawn', 'steel-primed', 'chain-steel', 'polyester-sling']
NOTES=text(*["An upright Fink truss spans its timber stillage with bolted plates at the W-web nodes.","Ein stehender Finkbinder überspannt das Holzgestell mit verschraubten Knotenblechen am W-Fachwerk."])
DECISIONS=bilingual_decisions([["Bolts, heel plates, bracing stubs and chain legs.","Bolzen, Fußplatten, Windrispenreste und Kettenstränge."],["Open W-web below paired rafters.","Offenes W-Fachwerk unter den Obergurten."],["Stillage and truss remain separate.","Lagergestell und Binder bleiben getrennt."],["Triangular timber truss on trestles.","Dreieckiger Holzbinder auf Böcken."]],["An upright Fink truss spans its timber stillage with bolted plates at the W-web nodes.","Ein stehender Finkbinder überspannt das Holzgestell mit verschraubten Knotenblechen am W-Fachwerk."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all tie truss W y/12 0 4700,120,0,4700,40 4700,300,0,4700,40
all chord-l top-chord-l W x/10 0 200,210,0,90,90 4700,2410,0,90,90
all chord-r top-chord-r W x/10 0 4700,2410,0,90,90 9200,210,0,90,90
all web-bf web-bf W x/9 0 1850,1017,0,59,59 3200,210,0,59,59
all web-fc web-fc W y/9 0 3200,210,0,59,59 4700,2410,0,59,59
all web-gc web-gc W y/9 0 6200,210,0,59,59 4700,2410,0,59,59
all web-gd web-gd W x/9 0 6200,210,0,59,59 7550,1017,0,59,59
all plate0 truss L y/12 2 230,162,45.5,120,3.5 230,286,45.5,120,3.5
50/100 bolt0-2 truss K z/5 2 167,224,49,13,13 167,224,57,13,13
50/100 bolt0-128 truss K z/5 2 293,224,49,13,13 293,224,57,13,13
all plate1 truss L y/12 2 3195,180,45.5,120,3.5 3195,304,45.5,120,3.5
50/100 bolt1-2 truss K z/5 2 3132,242,49,13,13 3132,242,57,13,13
50/100 bolt1-128 truss K z/5 2 3258,242,49,13,13 3258,242,57,13,13
all plate2 truss L y/12 2 6210,180,45.5,120,3.5 6210,304,45.5,120,3.5
50/100 bolt2-2 truss K z/5 2 6147,242,49,13,13 6147,242,57,13,13
50/100 bolt2-128 truss K z/5 2 6273,242,49,13,13 6273,242,57,13,13
all plate3 truss L y/12 2 9153,172,45.5,120,3.5 9153,296,45.5,120,3.5
50/100 bolt3-2 truss K z/5 2 9090,234,49,13,13 9090,234,57,13,13
50/100 bolt3-128 truss K z/5 2 9216,234,49,13,13 9216,234,57,13,13
all plate4 truss L y/12 2 4700,2290,45.5,120,3.5 4700,2414,45.5,120,3.5
50/100 bolt4-2 truss K z/5 2 4637,2352,49,13,13 4637,2352,57,13,13
50/100 bolt4-128 truss K z/5 2 4763,2352,49,13,13 4763,2352,57,13,13
all plate5 truss L y/12 2 1920,989,45.5,120,3.5 1920,1113,45.5,120,3.5
50/100 bolt5-2 truss K z/5 2 1857,1051,49,13,13 1857,1051,57,13,13
50/100 bolt5-128 truss K z/5 2 1983,1051,49,13,13 1983,1051,57,13,13
all plate6 truss L y/12 2 7480,989,45.5,120,3.5 7480,1113,45.5,120,3.5
50/100 bolt6-2 truss K z/5 2 7417,1051,49,13,13 7417,1051,57,13,13
50/100 bolt6-128 truss K z/5 2 7543,1051,49,13,13 7543,1051,57,13,13
all basel trestle-l L y/12 0 2000,0,0,91,750 2000,120,0,91,750
all bracel1 trestle-l W y/9 0 2000,111,-659,38,38 2000,1460,-75,38,38
all bracel1319 trestle-l W y/9 0 2000,111,659,38,38 2000,1460,75,38,38
all baser trestle-r L y/12 0 7400,0,0,91,750 7400,120,0,91,750
all bracer1 trestle-r W y/9 0 7400,111,-659,38,38 7400,1460,-75,38,38
all bracer1319 trestle-r W y/9 0 7400,111,659,38,38 7400,1460,75,38,38
all chainl chain-l K x/2 3 2681,1555,15,9,9 4700,2542,15,9,9
all chainr chain-r K x/2 3 4700,2542,-15,9,9 6719,1555,-15,9,9
all link master-link D z/2 3 4700,2542,-9,36,22 4700,2542,9,36,22
"""
def draw(a,s):
    plates(Kit("reclaimed-timber-roof-truss",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("reclaimed-timber-roof-truss",None,m),s,M,PLATES)
