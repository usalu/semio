"""🖋️ Two kitchen carcasses share a sink counter with a high bent tap and cut hoses."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['melamine-chipboard-aged', 'swollen-chipboard', 'foil-mdf-front', 'hdf-back', 'hpl-worktop', 'stainless-steel-sink', 'chrome-brass', 'pp-plastic', 'moving-blanket', 'aluminium-handle', 'stainless-bar-handle', 'zinc-steel-runner', 'braided-hose']
NOTES=text(*["Two kitchen carcasses share a sink counter with a high bent tap and cut hoses.","Zwei Küchenunterschränke teilen eine Spülenplatte mit gebogener Armatur und gekappten Schläuchen."])
DECISIONS=bilingual_decisions([["Hoses, sink rim, drainer ribs and distinct pulls.","Schläuche, Spülenrand, Abtropfrippen und Griffe."],["Sink well, tap and drawer face.","Becken, Armatur und Schubladenfront."],["Dark sink inset in the pale worktop.","Dunkle Spüle in heller Arbeitsplatte."],["Two doors carry the continuous counter.","Zwei Türen tragen die durchgehende Platte."]],["Two kitchen carcasses share a sink counter with a high bent tap and cut hoses.","Zwei Küchenunterschränke teilen eine Spülenplatte mit gebogener Armatur und gekappten Schläuchen."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all blanket blanket W y/12 8 290,0,0,290,600 290,12,0,290,600
all toe carcass K y/12 7 465,12,0,9,584 465,158,0,9,584
all wall-0 carcass W y/12 0 285.5,158,-590,275.5,8 285.5,883,-590,275.5,8
all wall-1 carcass W y/12 0 285.5,158,0,275.5,8 285.5,883,0,275.5,8
all wall-2 carcass W y/12 0 285.5,158,590,275.5,8 285.5,883,590,275.5,8
all back carcass K y/12 3 14,151,0,4,590 14,879,0,4,590
all floor carcass W y/12 0 285,147,0,273,595 285,163,0,273,595
all counter worktop W y/12 4 300,882,0,300,600 300,920,0,300,600
all rim sink K y/8 5 300,920,0,250,430 300,924,0,250,430
all drainer sink W y/7 5 300.5,922,-217,236.5,205 300.5,925,-217,236.5,205
all well sink W y/4 5 298,924,210,214,197 298,926,210,214,197
all well-shadow sink K y/4 5 302.5,926,216,185.5,167 302.5,928,216,185.5,167
all tap tap W y/2 6 100,926,340,15,15 100,1021,340,12,12 117,1055,340,12,12 149,1069,340,11,11
all spout tap W x/2 6 148,1058,340,11,11 193,1057,340,10,10 219,1032,340,10,10
all leaf-0 door-a W y/12 2 570,162,300.5,10,297.5 570,878,300.5,10,297.5
all pull-0 door-a K y/12 10 594.5,813,92,14.5,51 594.5,826,92,14.5,51
all leaf-1 door-b W y/12 2 570,162,-300.5,10,297.5 570,737,-300.5,10,297.5
all pull-1 door-b K y/12 9 594.5,672,-86,14.5,47 594.5,685,-86,14.5,47
all drawer-front drawer W y/12 2 571,743,-300.5,11,296.5 571,881,-300.5,11,296.5
all drawer-box drawer W y/12 0 307.5,743,-300,247.5,285 307.5,799,-300,247.5,285
all drawer-pull drawer K y/12 9 592.5,818,-300,12.5,53 592.5,831,-300,12.5,53
50/100 rib-0 sink K y/12 5 302.5,925,-351,181.5,2 302.5,928,-351,181.5,2
50 rib-1 sink K y/12 5 302.5,925,-287,181.5,2 302.5,928,-287,181.5,2
50/100 rib-2 sink K y/12 5 302.5,925,-223,181.5,2 302.5,928,-223,181.5,2
50 rib-3 sink K y/12 5 302.5,925,-159,181.5,2 302.5,928,-159,181.5,2
50/100 rib-4 sink K y/12 5 302.5,925,-95,181.5,2 302.5,928,-95,181.5,2
50/100/200 hose-0 tap K y/2 12 139,560,321,6,6 129,615,330,7,7 100,924,321,8,8
50/100/200 hose-1 tap K y/2 12 139,560,353,6,6 129,615,362,7,7 100,924,353,8,8
all foot-00 carcass K y/3 7 50,12,-565,20,20 50,156,-565,25,25
all foot-01 carcass K y/3 7 50,12,-35,20,20 50,156,-35,25,25
all foot-02 carcass K y/3 7 50,12,35,20,20 50,156,35,25,25
all foot-03 carcass K y/3 7 50,12,565,20,20 50,156,565,25,25
all foot-10 carcass K y/3 7 470,12,-565,20,20 470,156,-565,25,25
all foot-11 carcass K y/3 7 470,12,-35,20,20 470,156,-35,25,25
all foot-12 carcass K y/3 7 470,12,35,20,20 470,156,35,25,25
all foot-13 carcass K y/3 7 470,12,565,20,20 470,156,565,25,25
"""
def draw(a,s):
    plates(Kit("used-kitchen-base-cabinet",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-kitchen-base-cabinet",None,m),s,M,PLATES)
