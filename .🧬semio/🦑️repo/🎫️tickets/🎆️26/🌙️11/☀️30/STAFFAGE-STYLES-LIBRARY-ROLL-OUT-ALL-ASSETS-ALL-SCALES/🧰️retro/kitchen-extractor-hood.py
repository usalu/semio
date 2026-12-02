"""🍳 Wall-mounted chimney hood with three washable cassettes and a telescopic upper sleeve."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-57-study"
def canopy(s,taper,mesh,vents,vanes):
    f=Fig("kitchen-extractor-hood","🔌️appliances/kitchen-extractor-hood",s,pen={50:.0045,100:.0035,200:.0025,500:.0018}[s])
    def box(tag,b,l,r,bot,top,lo,hi,c,m,z):
        f.slab(tag,b,[(l,bot),(r,bot),(r,top),(l,top)],lo,hi,c,m,z)
    box("rolled-rim","canopy",0,.500,0,.045,-.450,.450,"burnt-orange-flat","stainless-steel",1.14)
    f.stack("pitched-canopy","canopy",taper,"mustard-flat","stainless-steel",1.16)
    box("chimney-lower","chimney",0,.190,.246,.646,-.125,.125,"teal-flat","stainless-steel",1.20)
    box("chimney-extension","chimney-top",.002,.187,.646,.915,-.122,.122,"cream","stainless-steel",1.21)
    for k,sg in [("left",1),("right",-1)]:
        for i,y in enumerate(vents):box("vent-"+k+str(i),"chimney-top",.027,.158,y,y+.006,sg*.123-.001,sg*.123+.001,"teal-flat","stainless-steel",1.22)
    for j,z in enumerate([-.282,0,.282]):
        box("filter-rim-"+str(j),"canopy",.038,.363,.002,.013,z-.136,z+.136,"brown-black","stainless-steel",1.23)
        box("grease-mesh-"+str(j),"canopy",.052,.348,.0015,.008,z-.128,z+.128,"teal-flat","filter-mesh",1.24)
        for i,x in enumerate(mesh):f.path("mesh-bar-"+str(j)+"-"+str(i),"canopy",[(x,.0015,z-.113,.002),(x+.018,.0015,z+.113,.002)],"mustard-flat","filter-mesh",1.25)
        box("latch-"+str(j),"canopy",.324,.344,0,.006,z-.023,z+.023,"cream","switch-plastic",1.26)
    for j,z in enumerate([-.200,.200]):box("lamp-"+str(j),"canopy",.400,.450,.003,.006,z-.060,z+.060,"cream","lamp-diffuser",1.25)
    box("switch-strip","canopy",.499,.5035,.013,.033,-.124,.124,"brown-black","switch-plastic",1.28)
    for i,z in enumerate([-.075,-.025,.025,.075]):box("button-"+str(i),"canopy",.502,.5036,.018,.028,z-.013,z+.013,"cream","switch-plastic",1.29)
    f.orb("blower-hub","blower-wheel",(.135,.135,.080),(.015,.038,.038),"burnt-orange-flat","galvanised-steel",1.05)
    for i in range(vanes):
        a=math.tau*i/vanes
        f.path("impeller-vane-"+str(i),"blower-wheel",[(.123,.135+.047*math.cos(a),.080+.047*math.sin(a),.004),(.146,.135+.064*math.cos(a+.12),.080+.064*math.sin(a+.12),.004)],"teal-flat","galvanised-steel",1.06)
    for k,sg in [("left",1),("right",-1)]:
        z0,z1=sorted([sg*.001,sg*.070])
        box("damper-"+k,"damper-"+k,.017,.153,.2575,.2585,z0,z1,"mustard-flat","galvanised-steel",1.07)
    for shape in f.views["plan"]:
        if shape["id"].startswith(("filter-rim-","grease-mesh-","mesh-bar-","latch-","lamp-")):shape["z"]=1.11
    ch=decisions(("Wall chimney hood with a pitched apron, telescopic flue and three filter cassettes.","Wandhaube mit schräger Schürze, Teleskopkamin und drei Filterkassetten."),("The ochre canopy sits on an orange rolled lip beneath two chimney sleeves.","Die ockerfarbene Haube sitzt auf orangem Rand unter zwei Kaminschüben."),(f"{len(mesh)} mesh bars per filter.",f"{len(mesh)} Gitterstäbe je Filter."),("Individual wire crossings are omitted.","Einzelne Drahtkreuzungen entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Stainless kitchen extractor hood.","de":"Küchenabzugshaube aus Edelstahl."} if s==50 else None)
if __name__=="__main__":
    canopy(50,[(.045,.250,.250,.449,18),(.065,.238,.238,.427,18),(.221,.117,.117,.156,16),(.246,.100,.100,.130,16)],[.071,.100,.129,.158,.187,.216,.245,.274,.303],[.742,.757,.772,.787,.802,.817,.832,.847],12)
    canopy(100,[(.045,.250,.250,.449,16),(.071,.231,.231,.418,16),(.246,.100,.100,.130,14)],[.078,.124,.170,.216,.262,.308],[.75,.775,.800,.825,.85],9)
    canopy(200,[(.045,.250,.250,.449,14),(.246,.100,.100,.130,14)],[.091,.161,.231,.301],[.757,.800,.843],6)
    canopy(500,[(.045,.250,.250,.449,12),(.246,.100,.100,.130,12)],[.116,.201,.286],[.767,.831],4)
