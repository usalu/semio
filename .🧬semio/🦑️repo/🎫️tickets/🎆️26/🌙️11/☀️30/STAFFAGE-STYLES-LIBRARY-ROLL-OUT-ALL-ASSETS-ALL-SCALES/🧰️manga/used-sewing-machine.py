"""🖋️ A free-arm machine, detached case hood and foot controller sit on a folding blanket and sewing table."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['cast-aluminium', 'chromed-zinc', 'chromed-steel', 'abs-ivory', 'abs-brown', 'pvc-cable', 'vinyl-chipboard', 'rubber', 'thread', 'cotton', 'laminate-chipboard', 'beech-lacquered', 'felt-blanket']
NOTES=text(*["A free-arm machine, detached case hood and foot controller sit on a folding blanket and sewing table.","Freiarmmaschine, abgenommene Haube und Fußanlasser stehen auf Decke und Nähtisch."])
DECISIONS=bilingual_decisions([["Needle, presser, handwheel and pedal lead.","Nadel, Nähfuß, Handrad und Pedalkabel."],["Open throat below the upper arm.","Freier Durchlass unter dem Näharm."],["Machine and hood stay separate.","Maschine und Haube bleiben getrennt."],["Table, case and arched machine head.","Tisch, Koffer und gebogener Maschinenkopf."]],["A free-arm machine, detached case hood and foot controller sit on a folding blanket and sewing table.","Freiarmmaschine, abgenommene Haube und Fußanlasser stehen auf Decke und Nähtisch."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all top table W y/12 10 -40,726,0,400,300 -40,750,0,400,300
all leg11-6 table W y/12 11 -389,0,-254,19,19 -389,727,-254,19,19
all leg11-514 table W y/12 11 -389,0,254,19,19 -389,727,254,19,19
all leg710-6 table W y/12 11 310,0,-254,19,19 310,727,-254,19,19
all leg710-514 table W y/12 11 310,0,254,19,19 310,727,254,19,19
all blanket blanket L y/12 12 -43,750,0,358,255 -43,762,0,358,255
all base case D y/12 6 92.5,768,0,212.5,105 92.5,802,0,212.5,105
all bed machine W y/12 0 100,804,0,193,87 100,850,0,193,87
all pillar machine W y/5 0 219,839,0,72,81 227,950,0,62,68 218,1056,0,69,65 206,1106,0,62,65
all arm machine W x/5 0 -50,1030,0,58,57 16,1062,0,64,61 103,1068,0,43,59 221,1067,0,59,64
all foot presser L y/12 1 7.5,858,0,20.5,10 7.5,867,0,20.5,10
all needle needle-bar K y/2 2 9,861,0,2,2 9,994,0,2,2
all handwheel handwheel D z/2 3 219,1038,-78,42,42 219,1038,-65,42,42
50/100 spool machine K y/2 2 161,1110,0,5,5 161,1144,0,5,5
all hood hood W y/7 3 -287,762,0,123,98 -287,985,0,119,96 -283,1056,0,99,81 -281,1074,0,85,69
all hood-handle hood K y/12 4 -284.5,1071,0,39.5,13 -284.5,1095,0,39.5,13
all pedal pedal D x/5 4 142,784,154,10,40 250,793,154,20,45 274,789,154,14,41
all cable cable K z/2 5 212,792,164,3,3 252,767,211,3,3
all cable-tail cable K x/2 5 109,766,229,3,3 252,767,211,3,3
50/100 cloth fabric W y/12 9 19,850,-30.5,58,65.5 19,855,-30.5,58,65.5
"""
def draw(a,s):
    plates(Kit("used-sewing-machine",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-sewing-machine",None,m),s,M,PLATES)
