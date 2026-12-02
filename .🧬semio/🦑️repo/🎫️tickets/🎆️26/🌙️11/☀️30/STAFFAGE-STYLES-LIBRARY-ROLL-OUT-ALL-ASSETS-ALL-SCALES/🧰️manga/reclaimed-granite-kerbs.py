"""🖋️ Two courses of rounded granite kerbs sit under a scissor clamp beside their new haunched bed."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['granite', 'old-mortar', 'softwood', 'bed-concrete', 'clamp-steel', 'grip-rubber']
NOTES=text(*["Two courses of rounded granite kerbs sit under a scissor clamp beside their new haunched bed.","Zwei Lagen gerundeter Granitborde stehen unter der Scherenzange neben dem neuen Rückenbeton."])
DECISIONS=bilingual_decisions([["Eight kerbs, grip pads, worn edges and lifting eye.","Acht Borde, Klemmbacken, Stoßkanten und Hebeöse."],["Clamping arms cross above two stone layers.","Klemmarme kreuzen über zwei Steinlagen."],["Kerbs separate from bedding and hauling gear.","Borde lösen sich von Bettung und Hebezeug."],["Stack, high sling and empty setting bed.","Stapel, hohes Gehänge und leeres Setzbett."]],["Two courses of rounded granite kerbs sit under a scissor clamp beside their new haunched bed.","Zwei Lagen gerundeter Granitborde stehen unter der Scherenzange neben dem neuen Rückenbeton."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all stone0 kerb-1 W y/11 0 545,100,-762.5,545,75 545,350,-762.5,545,75 543,390,-759.5,541,72 541,400,-755.5,537,65
50/100 crust0 kerb-1 L y/12 1 210.5,100,-687,73.5,3.5 210.5,121,-687,73.5,3.5
all stone1 kerb-2 W y/11 0 465,100,-562.5,465,75 465,350,-562.5,465,75 463,390,-559.5,461,72 461,400,-555.5,457,65
all stone2 kerb-3 W y/11 0 585,100,-362.5,585,75 585,350,-362.5,585,75 583,390,-359.5,581,72 581,400,-355.5,577,65
50/100 crust2 kerb-3 L y/12 1 210.5,100,-287,73.5,3.5 210.5,121,-287,73.5,3.5
all stone3 kerb-4 W y/11 0 420.5,100,-162.5,420.5,75 420.5,350,-162.5,420.5,75 418.5,390,-159.5,416.5,72 416.5,400,-155.5,412.5,65
all stone4 kerb-5 W y/11 0 512.5,450,-762.5,512.5,75 512.5,700,-762.5,512.5,75 510.5,740,-759.5,508.5,72 508.5,750,-755.5,504.5,65
50/100 crust4 kerb-5 L y/12 1 210.5,450,-687,73.5,3.5 210.5,471,-687,73.5,3.5
all stone5 kerb-6 W y/11 0 590,450,-562.5,590,75 590,700,-562.5,590,75 588,740,-559.5,586,72 586,750,-555.5,582,65
all stone6 kerb-7 W y/11 0 487,450,-362.5,487,75 487,700,-362.5,487,75 485,740,-359.5,483,72 483,750,-355.5,479,65
50/100 crust6 kerb-7 L y/12 1 210.5,450,-287,73.5,3.5 210.5,471,-287,73.5,3.5
all stone7 kerb-8 W y/11 0 443.5,450,-162.5,443.5,75 443.5,700,-162.5,443.5,75 441.5,740,-159.5,439.5,72 439.5,750,-155.5,435.5,65
all bearer177 bearers L y/12 2 177,0,-462.75,67,474.75 177,100,-462.75,67,474.75
all batten177 battens L y/12 2 177,400,-466.5,33,397.5 177,450,-466.5,33,397.5
all bearer785 bearers L y/12 2 785,0,-462.75,67,474.75 785,100,-462.75,67,474.75
all batten785 battens L y/12 2 785,400,-466.5,33,397.5 785,450,-466.5,33,397.5
all bed bed L y/12 3 675,0,713.25,1625,224.25 675,151,713.25,1625,224.25
all haunch bed W z/10 3 675,113,765,1625,45 675,153,851,1625,101 675,106,935,1625,56
all jaw-a clamp-arm-a K y/2 4 500,718,-857,16,16 500,947,-711,16,16
all handle-a clamp-arm-a W y/2 4 500,947,-711,13,13 500,1245,-794,13,13
all grip-a clamp-arm-a D y/12 5 500.5,683,-857,41.5,9 500.5,754,-857,41.5,9
all jaw-b clamp-arm-b K y/2 4 500,718,-668,16,16 500,947,-817,16,16
all handle-b clamp-arm-b W y/2 4 500,947,-817,13,13 500,1245,-730,13,13
all grip-b clamp-arm-b D y/12 5 500.5,683,-668,41.5,9 500.5,754,-668,41.5,9
all pin clamp L x/2 4 476,930,-762,24,24 525,930,-762,24,24
all sling sling K y/2 4 500,1246,-762,9,9 500,1988,-762,9,9
all eye sling W x/2 4 483,1983,-762,23,19 517,1983,-762,23,19
"""
def draw(a,s):
    plates(Kit("reclaimed-granite-kerbs",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("reclaimed-granite-kerbs",None,m),s,M,PLATES)
