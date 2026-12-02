"""🖋️ Long pinnate fronds sweep away from the boot-scarred trunk, with two hanging date bunches beneath the crown."""
import os,sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["Long pinnate fronds sweep away from the boot-scarred trunk, with two hanging date bunches beneath the crown.","Lange gefiederte Wedel streichen vom Stamm mit Blattnarben weg, darunter hängen zwei Datteltrauben."])
DECISIONS=bilingual_decisions([["Rows of individual leaflets and dark boot scars.","Reihen einzelner Fiedern und dunkle Blattnarben."],["Grouped pointed leaflets, two dark fruit bunches.","Gebündelte spitze Fiedern und zwei dunkle Fruchttrauben."],["Broad fronds retain a serrated edge.","Breite Wedel behalten einen gezackten Rand."],["Dark trunk and a fan of pointed fronds.","Dunkler Stamm und spitzer Wedelfächer."]],["Long pinnate fronds sweep away from the boot-scarred trunk, with two hanging date bunches beneath the crown.","Lange gefiederte Wedel streichen vom Stamm mit Blattnarben weg, darunter hängen zwei Datteltrauben."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
def figure(k,s):
    for bone,x,y,t,r0,r1 in (("root-plate",0,0,.33,.39,.33),("stem-1",0,.28,3.34,.33,.27),("stem-2",0,3.29,6.03,.27,.25),("stem-3",-.02,5.98,8.48,.25,.31),("crown",-.03,8.4,8.98,.32,.34)):
        k.loft(bone,bone,"black" if s=="500" else "white","y",[(x,y,0,r0,r0*.95),(x-.012,t,0,r1,r1*.96)],e=2.14,z=0,material="palm-stem-bark")
        if s in ("50","100"):
            for j in range(3 if s=="50" and "stem" in bone else 1):
                yy=y+(t-y)*(j+.6)/(3 if s=="50" and "stem" in bone else 1)
                k.loft(f"scar-{bone}-{j}",bone,"black","y",[(x+.06,yy,0,r1*.83,r1*.91),(x+.015,yy+.075,.012,r1*1.03,r1*.99),(x-.005,yy+.16,0,r1*.94,r1*.94)],e=1.86,z=.4,material="palm-stem-bark",role="texture")
    fan=[("l1",1.65,1.56,.29),("r1",1.80,1.71,.32),("l2",1.87,1.78,.29),("r2",1.79,1.70,.31),("l3",1.64,1.56,.29),("l4",1.65,1.52,.27),("r3",1.78,1.65,.30),("l5",1.71,1.59,.26),("r4",1.59,1.47,.28),("r5",1.60,1.48,.27),("l6",1.82,1.66,.25),("r6",1.82,1.66,.25),("l7",1.82,1.66,.26),("l8",1.82,1.66,.25),("r7",1.86,1.72,.24),("l9",1.86,1.72,.24)]
    for i,(tag,l,t,w) in enumerate(fan):
        w*={"50":.88,"100":.85,"200":.76,"500":.81}[s];a="fr-"+tag+"a";b="fr-"+tag+"b";ink="black" if i%4==1 else "white" if i%3 else "tone-light"
        k.limb("rachis-"+tag,a,ink,[(0,0,0,.038,.045),(.38*l,.025,0,.035,w*.61),(.74*l,.022,0,.034,w*.84),(l,0,0,.028,w*.72)],e=1.27,z=i*.02,material="palm-frond")
        k.limb("tip-"+tag,b,ink,[(0,0,0,.03,w*.72),(.32*t,.02,0,.037,w),(.73*t,.006,0,.020,w*.67),(t,0,0,.003,.004)],e=1.22,z=i*.02+.01,material="palm-frond")
        pinnae={"50":[(.12,.81),(.25,1.02),(.38,1.14),(.51,1.1),(.64,.94),(.77,.74),(.86,.43)],"100":[(.18,.93),(.39,1.14),(.60,.99),(.78,.68)],"200":[(.30,1.08),(.66,.93)],"500":[]}
        for j,(at,extent) in enumerate(pinnae[s]):
            for side in (-1,1):
                k.limb(f"pinna-{tag}-{j}-{1 if side==1 else 2}",b,ink,[(at*t,.017,side*.02,.015,.022),((at+.045)*t,.006,side*w*extent*.65,.017,.041),((at+.13)*t,-.032,side*w*extent,.002,.003)],e=1.2,z=i*.02+.015,material="palm-frond")
    if s!="500":
        for tag,sg in (("l",1),("r",-1)):
            k.limb("dates-"+tag,"bunch-"+tag,"black",[(.16,0,0,.042,.04),(.58,.01,0,.17,.13),(.98,.04,0,.14,.11),(1.15,.06,0,.036,.035)],e=1.87,z=1,material="date-fruit")
def draw(a,s):
    figure(Kit("date-palm",a,None),s)
def model(m,s):
    figure(Kit("date-palm",None,m),s)
