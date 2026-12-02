"""🖋️ Five ribbed aluminium steps climb to a locking platform between splayed frames."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['alu-mill', 'steel-zinc', 'rubber-black']
NOTES=text(*["Five ribbed aluminium steps climb to a locking platform between splayed frames.","Fünf gerippte Aluminiumstufen führen zur arretierbaren Plattform zwischen gespreizten Holmen."])
DECISIONS=bilingual_decisions([["Tread grips, pivots and rubber shoes.","Trittrillen, Bolzen und Gummifüße."],["Rubber caps and paired spreaders.","Gummikappen und zwei Spreizsicherungen."],["Five treads and a hand loop.","Fünf Stufen und ein Haltebügel."],["Open stance and upper platform.","Offene Standform und obere Plattform."]],["Five ribbed aluminium steps climb to a locking platform between splayed frames.","Fünf gerippte Aluminiumstufen führen zur arretierbaren Plattform zwischen gespreizten Holmen."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all front-0 front-frame W y/6 0 464,0,-210,38,25 27,1052,-210,29,25 -87,1330,-210,23,23 -211,1644,-210,18,19
all back-0 rear-frame W y/7 0 -475,0,-210,33,23 -87,1330,-210,22,22
all brace-a-0 spreader-rear K x/5 1 -317,530,-210,10,5 -40,545,-210,10,5
all brace-b-0 spreader-front K x/5 1 -40,545,-210,10,5 244,530,-210,10,5
50/100 shoe-0 front-frame K y/12 2 469,0,-210,40,25 469,31,-210,40,25
all front-1 front-frame W y/6 0 464,0,210,38,25 27,1052,210,29,25 -87,1330,210,23,23 -211,1644,210,18,19
all back-1 rear-frame W y/7 0 -475,0,210,33,23 -87,1330,210,22,22
all brace-a-1 spreader-rear K x/5 1 -317,530,210,10,5 -40,545,210,10,5
all brace-b-1 spreader-front K x/5 1 -40,545,210,10,5 244,530,210,10,5
50/100 shoe-1 front-frame K y/12 2 469,0,210,40,25 469,31,210,40,25
all loop front-frame W z/2 0 -216,1646,-210,18,20 -224,1661,-175,18,18 -224,1661,175,18,18 -216,1646,210,18,20
all tread-0 front-frame W y/12 0 381.161,193,0,46,205 381.161,216,0,46,205
50/100/200 grip-0 front-frame K y/12 2 413.661,215,0,3.5,192 413.661,218,0,3.5,192
all tread-1 front-frame W y/12 0 294.018,404,0,46,205 294.018,427,0,46,205
50/100/200 grip-1 front-frame K y/12 2 326.518,426,0,3.5,192 326.518,429,0,3.5,192
all tread-2 front-frame W y/12 0 206.875,615,0,46,205 206.875,638,0,46,205
50/100/200 grip-2 front-frame K y/12 2 239.375,637,0,3.5,192 239.375,640,0,3.5,192
all tread-3 front-frame W y/12 0 119.732,826,0,46,205 119.732,849,0,46,205
50/100/200 grip-3 front-frame K y/12 2 152.232,848,0,3.5,192 152.232,851,0,3.5,192
all platform platform W y/12 0 -83.5,1037,0,150.5,215 -83.5,1060,0,150.5,215
50 plate-edge platform K y/12 1 -224,1058,0,5,202 -224,1062,0,5,202
"""
def draw(a,s):
    plates(Kit("stepladder",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("stepladder",None,m),s,M,PLATES)
