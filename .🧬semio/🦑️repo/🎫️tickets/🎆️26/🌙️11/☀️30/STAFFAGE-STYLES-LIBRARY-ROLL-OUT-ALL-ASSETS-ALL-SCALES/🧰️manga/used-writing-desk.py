"""🖋️ A teak pedestal with three drawers and a panel leg supports the worn writing surface."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['teak-veneered-chipboard', 'solid-teak', 'chipboard-p2', 'hardboard', 'chrome-steel', 'brass', 'moving-blanket', 'paper-label']
NOTES=text(*["A teak pedestal with three drawers and a panel leg supports the worn writing surface.","Ein Teakcontainer mit drei Schüben und eine Wange tragen die abgenutzte Schreibplatte."])
DECISIONS=bilingual_decisions([["Ring arcs, key escutcheon and replacement pull.","Glasränder, Schlüsselloch und Ersatzgriff."],["Three fronts and lock plate.","Drei Fronten und Schlossplatte."],["An open knee space separates leg and pedestal.","Ein freier Knieraum trennt Wange und Container."],["Two supports and a continuous desktop.","Zwei Stützen und durchgehende Platte."]],["A teak pedestal with three drawers and a panel leg supports the worn writing surface.","Ein Teakcontainer mit drei Schüben und eine Wange tragen die abgenutzte Schreibplatte."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all blanket blanket W y/12 6 0,0,0,620,320 0,20,0,620,320
all lid top W y/12 0 0,735,0,600,300 0,760,0,600,300
all end leg-panel W y/12 0 -557.5,20,0,10.5,275 -557.5,735,0,10.5,275
all modesty top W y/12 0 -184.5,423,256.5,363.5,8.5 -184.5,726,256.5,363.5,8.5
all case-0 carcass W y/12 0 184.5,20,1,8.5,271 184.5,735,1,8.5,271
all case-1 carcass W y/12 0 567.5,20,1,8.5,271 567.5,735,1,8.5,271
all back carcass K y/12 3 375.5,64,262,184.5,7 375.5,726,262,184.5,7
all base carcass K y/12 2 376,20,8,185,247 376,93,8,185,247
all tray-bottom drawer-bottom W y/12 2 371.5,100,-4,178.5,246 371.5,143,-4,178.5,246
all front-bottom drawer-bottom W y/12 0 371.5,95,-265,179.5,9 371.5,409,-265,179.5,9
all pull-bottom drawer-bottom K y/12 1 371.5,371,-283,56.5,13 371.5,384,-283,56.5,13
all tray-middle drawer-middle W y/12 2 371.5,425,-4,178.5,246 371.5,468,-4,178.5,246
all front-middle drawer-middle W y/12 0 371.5,420,-265,179.5,9 371.5,595,-265,179.5,9
all pull-middle drawer-middle K y/12 4 371.5,557,-283,56.5,13 371.5,570,-283,56.5,13
all tray-top drawer-top W y/12 2 371.5,610,-4,178.5,246 371.5,653,-4,178.5,246
all front-top drawer-top W y/12 0 371.5,605,-265,179.5,9 371.5,725,-265,179.5,9
all pull-top drawer-top K y/12 1 371.5,687,-283,56.5,13 371.5,700,-283,56.5,13
50/100 key drawer-top K z/2 5 490,683,-276,7,10 490,683,-272,7,10
50 ring-0 top K x/2 0 -386,760,135,1,1 -365,760,146,1,2 -342,760,137,1,1
50 ring-1 top K x/2 0 -214,760,88,1,1 -193,760,99,1,2 -170,760,90,1,1
50/100/200 chip top K y/12 0 578,745,-297,20,2 578,752,-297,20,2
"""
def draw(a,s):
    plates(Kit("used-writing-desk",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-writing-desk",None,m),s,M,PLATES)
