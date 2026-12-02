"""🍳 Single-burner domino hob with a square iron trivet and a recessed black control."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-56-study"
def domino(s,edge,ports,slits,crown):
    f=Fig("gas-hob","🔌️appliances/gas-hob",s,pen={50:.0025,100:.0017,200:.0012,500:.001}[s])
    f.board("underpan","hob",[(-.14,-.234),(.14,-.234),(.14,.25),(-.14,.25)],.0075,.057,"burnt-orange-flat","steel-enamel",1.08)
    for i,z in enumerate([-.21,.221]):
        f.board("rubber-rail-"+str(i),"hob",[(-.13,z-.010),(.13,z-.010),(.13,z+.010),(-.13,z+.010)],0,.008,"brown-black","rubber",1.01)
    f.board("cooktop","hob",edge,.056,.066,"cream","steel-enamel",1.12)
    f.stack("enamel-well","hob",[(.064,0,.086,.086,2),(.067,0,.086,.086,2)],"teal-flat","steel-enamel",1.14,zc=.030)
    f.stack("burner-ring","burner",[(.064,0,.041,.041,2),(.069,0,.045,.045,2),(.079,0,.045,.045,2)],"mustard-flat","brass",1.18,zc=.030)
    f.stack("burner-cap","burner",[(.078,0,.048,.048,2),(.084,0,.048,.048,2),(.086,0,.044,.044,2)],"brown-black","cast-iron",1.20,zc=.030)
    for i in range(ports):
        a=math.tau*i/ports
        f.orb("port-"+str(i),"burner",(.044*math.cos(a),.076,.030+.044*math.sin(a)),(.002,.002,.002),"brown-black","brass",1.21)
    for i,(x,z) in enumerate([(-.128,-.098),(.128,-.098),(.128,.158),(-.128,.158)]):
        f.path("trivet-leg-"+str(i),"trivet",[(x,.067,z,.006),(x,.108,z,.006)],"brown-black","cast-iron",1.23)
    corners=[(-.129,-.099),(.129,-.099),(.129,.159),(-.129,.159)]
    for i,((x,z),(xx,zz)) in enumerate(zip(corners,corners[1:]+corners[:1])):
        f.path("iron-rail-"+str(i),"trivet",[(x,.108,z,.006),(xx,.108,zz,.006)],"brown-black","cast-iron",1.24)
        f.path("pot-finger-"+str(i),"trivet",[(x,.108,z,.006),(x*.32,.108,.030+(z-.030)*.32,.006)],"brown-black","cast-iron",1.25)
    for i in range(crown):
        a=math.tau*i/crown;x,z=.052*math.cos(a),.030+.052*math.sin(a)
        f.stack("flame-"+str(i),"flame-body",[(.076,x,.005,.005,2),(.084,x,.005,.004,2),(.094,x+.005*math.cos(a),.001,.001,2)],"teal-flat","flame",1.22,zc=z)
    for i,x in enumerate(slits):
        f.path("vent-"+str(i),"hob",[(x,.067,.173,.002),(x,.067,.209,.002)],"mustard-flat","steel-enamel",1.15)
    f.orb("inlet","hob",(.105,.030,.251),(.014,.014,.009),"mustard-flat","brass",1.10)
    f.orb("knob","knob",(.105,.031,-.246),(.021,.021,.0143),"brown-black","bakelite",1.27)
    f.path("index","knob",[(.105,.032,-.258,.0016),(.112,.044,-.258,.0016)],"mustard-flat","bakelite",1.28)
    ch=decisions(("Single gas burner in a narrow enamel hob with a square pan support.","Einzelbrenner im schmalen Emaillefeld mit quadratischem Topfträger."),("Four iron fingers frame the dark cap and turquoise flame ring.","Vier gusseiserne Finger umrahmen den dunklen Deckel und den türkisen Flammenkranz."),(f"{ports} burner-port marks and {len(slits)} vent slots.",f"{ports} Brenneröffnungen und {len(slits)} Lüftungsschlitze."),("Tiny enamel chips are omitted.","Kleine Emaillesplitter entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Single-burner domino hob.","de":"Einflammiges Domino-Kochfeld."} if s==50 else None)
if __name__=="__main__":
    domino(50,[(-.150,-.225),(-.139,-.236),(.139,-.236),(.150,-.225),(.150,.249),(.139,.260),(-.139,.260),(-.150,.249)],16,[-.108,-.084,-.060,-.036,-.012,.012,.036,.060,.084,.108],12)
    domino(100,[(-.150,-.223),(-.137,-.236),(.137,-.236),(.150,-.223),(.150,.247),(.137,.260),(-.137,.260),(-.150,.247)],12,[-.10,-.06,-.02,.02,.06,.10],10)
    domino(200,[(-.150,-.221),(-.135,-.236),(.135,-.236),(.150,-.221),(.150,.245),(.135,.260),(-.135,.260),(-.150,.245)],8,[-.088,-.03,.03,.088],8)
    domino(500,[(-.150,-.219),(-.133,-.236),(.133,-.236),(.150,-.219),(.150,.243),(.133,.260),(-.133,.260),(-.150,.243)],4,[-.07,.07],6)
