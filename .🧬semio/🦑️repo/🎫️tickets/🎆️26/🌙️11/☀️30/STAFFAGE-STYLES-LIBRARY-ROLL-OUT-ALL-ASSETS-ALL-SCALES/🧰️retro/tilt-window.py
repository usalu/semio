"""🪟 Deep timber lining and a bottom-hung insulated sash with quadrant stays and lift grip."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-70-study"
def window(s,beads,stays,light):
    f=Fig("tilt-window","🧱️components/tilt-window",s,pen={50:.0040,100:.0035,200:.0027,500:.002}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):
        f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for i,z in enumerate([-.45,.40]):box("frame-jamb-"+str(i),"sill",-.15,.15,0,1.324,z,z+.05,"burnt-orange-flat","timber",1.14)
    for j,(y,v) in enumerate([(0,.05),(1.274,1.324)]):box("lining-rail-"+str(j),"sill",-.15,.15,y,v,-.40,.40,"burnt-orange-flat","timber",1.14)
    for i,z in enumerate([-.388,.318]):box("sash-stile-"+str(i),"sash",-.045,.045,.062,1.262,z,z+.07,"mustard-flat","timber",1.17)
    for j,(y,v) in enumerate([(.062,.142),(1.192,1.262)]):box("sash-rail-"+str(j),"sash",-.045,.045,y,v,-.336,.336,"mustard-flat","timber",1.17)
    for j,x in enumerate([-.019,.001]):box("low-e-pane-"+str(j),"sash",x,x+.004,.128,1.206,-.332,.332,"cream","glass",1.12+j*.001)
    if beads:
        for i,z in enumerate([-.332,.316]):box("glazing-bead-"+str(i),"sash",.005,.024,.142,1.192,z,z+.016,"burnt-orange-flat","edge-zone",1.15)
    f.slab("weather-bar","sash",[(.045,.080),(.083,.080),(.078,.103),(.045,.142)],-.37,.37,"teal-flat","steel",1.20)
    for i,z in enumerate([-.30,.30]):f.path("heel-hinge-"+str(i),"sill",[(-.053,.058,z-.030,.008),(-.053,.058,z+.030,.008)],"teal-flat","steel",1.21)
    for i,z in enumerate(stays):f.path("quadrant-stay-"+str(i),"sill",[(-.141,1.197,z,.006),(-.078,1.214,z,.006),(.026,1.219,z,.006)],"teal-flat","steel",1.21)
    f.path("head-grip","sash",[(-.078,1.227,-.056,.006),(-.078,1.227,.056,.006)],"teal-flat","steel",1.22)
    for j,z in enumerate([-.049,.049]):box("grip-return-"+str(j),"sash",-.078,-.044,1.220,1.234,z-.006,z+.006,"teal-flat","steel",1.22)
    if light:f.path("pane-reflection","sash",[(.0055,.64,-.20,.005),(.0055,.87,.02,.005)],"mustard-flat","glass",1.13)
    ch=decisions(("A deep timber lining encloses the bottom-hung double-glazed sash.","Eine tiefe Holzlaibung fasst den unten angeschlagenen Isolierglasflügel."),("Two panes and a projecting weather bar retain the section profile as the sash tilts.","Zwei Scheiben und die vorspringende Regenschiene behalten beim Kippen das Schnittprofil."),(f"{len(stays)} quadrant stays shown.",f"{len(stays)} Ausstellscheren dargestellt."),("Individual glazing spacers are omitted.","Einzelne Glasabstandhalter entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Bottom-hung timber tilt window.","de":"Unten angeschlagenes Holzkippfenster."} if s==50 else None)
if __name__=="__main__":
    window(50,True,[-.395,.395],True)
    window(100,True,[-.392,.392],False)
    window(200,False,[-.39,.39],False)
    window(500,False,[],False)
