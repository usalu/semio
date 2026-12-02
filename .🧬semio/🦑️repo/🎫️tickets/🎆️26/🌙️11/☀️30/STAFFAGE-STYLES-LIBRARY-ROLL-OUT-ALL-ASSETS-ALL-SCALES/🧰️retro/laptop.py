"""💻 Fourteen-inch hinged aluminium notebook, recessed keyboard and separate glass trackpad."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-57-study"
def notebook(s,edge,rows,speakers,feet):
    f=Fig("laptop","🔌️appliances/laptop",s,pen={50:.0012,100:.001,200:.0007,500:.0005}[s])
    def plan(tag,b,outline,y0,y1,c,mat,z):
        oo=f.basis(b)[1]
        f.board(tag,b,[(x-oo[0],w-oo[2]) for x,w in outline],y0-oo[1],y1-oo[1],c,mat,z)
    def rect(tag,b,x0,x1,w0,w1,y0,y1,c,mat,z):
        plan(tag,b,[(x0,w0),(x1,w0),(x1,w1),(x0,w1)],y0,y1,c,mat,z)
    plan("base-tub","base",edge,.003,.0125,"mustard-flat","alu-anodised",1.04)
    for i,(x,z) in enumerate(feet):
        f.orb("foot-"+str(i),"base",(x,.003,z),(.009,.0013,.013),"brown-black","rubber-foot",1.01)
    rect("keyboard-recess","base",-.092,.012,-.1395,.1395,.0123,.01255,"brown-black","keycap-plastic",1.08)
    for row,(x,count) in enumerate(rows):
        pitch=.263/count
        for i in range(count):
            lo=-.1315+i*pitch
            rect("key-"+str(row)+"-"+str(i),"base",x,x+.009,lo+.001,lo+pitch-.001,.0124,.01265,"teal-flat","keycap-plastic",1.10)
    rect("trackpad","base",.019,.097,-.065,.065,.0123,.0126,"burnt-orange-flat","alu-anodised",1.09)
    for i,z in enumerate(speakers):
        f.path("speaker-slot-"+str(i),"base",[(-.086,.0127,z,.0007),(-.009,.0127,z,.0007)],"brown-black","alu-anodised",1.11)
    plan("lid-shell","lid",edge,.0131,.019,"burnt-orange-flat","alu-anodised",1.15)
    rect("bezel","lid",-.099,.105,-.154,.154,.0128,.0132,"brown-black","display-glass",1.17)
    rect("active-panel","lid",-.0885,.100,-.1508,.1508,.0126,.0129,"teal-flat","display-glass",1.19)
    f.orb("webcam","lid",(.103,.0128,0),(.0014,.0002,.0014),"brown-black","display-glass",1.20)
    f.path("hinge","base",[(-.1045,.0145,-.135,.0045),(-.1045,.0145,.135,.0045)],"brown-black","hinge-steel",1.14)
    ch=decisions(("Hinged aluminium notebook with a separate dark keyboard bed and glass panel.","Aluminium-Notebook mit dunkler Tastaturwanne und eigenem Glaspanel."),("The flat orange trackpad sits in front of the teal keyboard.","Das flache orange Trackpad liegt vor der türkisen Tastatur."),(f"{len(rows)} keyboard rows.",f"{len(rows)} Tastaturreihen."),("Individual key legends are omitted.","Einzelne Tastenbeschriftungen entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Fourteen-inch aluminium laptop.","de":"14-Zoll-Aluminium-Notebook."} if s==50 else None)
if __name__=="__main__":
    notebook(50,[(-.109,-.148),(-.101,-.1566),(.101,-.1566),(.109,-.148),(.109,.148),(.101,.1566),(-.101,.1566),(-.109,.148)],[(-.087,14),(-.072,14),(-.057,13),(-.042,13),(-.027,12),(-.011,7)],[-.145,.145],[(-.087,-.137),(-.087,.137),(.092,-.137),(.092,.137)])
    notebook(100,[(-.109,-.146),(-.099,-.1566),(.099,-.1566),(.109,-.146),(.109,.146),(.099,.1566),(-.099,.1566),(-.109,.146)],[(-.085,12),(-.067,12),(-.049,11),(-.031,10),(-.013,6)],[-.145,.145],[(-.087,-.137),(-.087,.137),(.092,-.137),(.092,.137)])
    notebook(200,[(-.109,-.144),(-.097,-.1566),(.097,-.1566),(.109,-.144),(.109,.144),(.097,.1566),(-.097,.1566),(-.109,.144)],[(-.081,9),(-.059,9),(-.037,8),(-.015,5)],[],[(-.087,-.137),(-.087,.137),(.092,-.137),(.092,.137)])
    notebook(500,[(-.109,-.142),(-.095,-.1566),(.095,-.1566),(.109,-.142),(.109,.142),(.095,.1566),(-.095,.1566),(-.109,.142)],[(-.077,6),(-.049,6),(-.021,4)],[],[(-.087,-.137),(.092,.137)])
