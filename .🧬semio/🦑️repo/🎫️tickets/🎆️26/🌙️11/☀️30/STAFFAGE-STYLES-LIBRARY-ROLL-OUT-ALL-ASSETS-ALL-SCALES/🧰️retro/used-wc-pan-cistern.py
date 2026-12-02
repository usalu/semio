"""🚽 Close-coupled ceramic WC with a taped cistern and buff seat on a half pallet."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-51-study"
def wc(s,segments,deck,hinges):
    f=Fig("used-wc-pan-cistern","🪑️objects/used-wc-pan-cistern",s,pen={50:.011,100:.008,200:.006,500:.004}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,c,m,order):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,c,m,order)
    for k,z in enumerate([-.244,0,.244]):
        box("runner-"+str(k),"pallet",-.4,.4,0,.022,z-.056,z+.056,"burnt-orange-flat","spruce-pallet",1.01)
        for j,x in enumerate([-.32,0,.32]):
            box(f"pallet-block-{k}-{j}","pallet",x-.060,x+.060,.022,.100,z-.056,z+.056,"mustard-flat","spruce-pallet",1.04)
    for i,x in enumerate([-.331,0,.331]):
        box("pallet-cross-"+str(i),"pallet",x-.068,x+.068,.100,.122,-.3,.3,"burnt-orange-flat","spruce-pallet",1.05)
    for i in range(deck):
        z=-.30+.60*i/deck
        box("deck-board-"+str(i),"pallet",-.40,.40,.122,.144,z,z+.60/deck-.005,"mustard-flat","spruce-pallet",1.06)
    box("cardboard-pad","pallet",-.270,.25,.144,.149,-.20,.20,"burnt-orange-flat","corrugated-board",1.08)
    f.stack("pedestal","pan",[(.149,-.010,.22,.105,5),(.166,-.007,.214,.103,5),(.194,-.011,.168,.085,4),(.261,-.035,.112,.071,3),(.332,-.044,.103,.078,3),(.384,-.022,.134,.093,3)],"cream","vitreous-china-pan",1.20)
    f.stack("rear-body","pan",[(.170,-.177,.053,.092,6),(.352,-.173,.073,.092,5),(.533,-.215,.103,.144,6),(.550,-.215,.103,.144,6)],"cream","vitreous-china-pan",1.23)
    f.run("outlet-cap","pan",[(-.3245,.329,.057,.058,2),(-.285,.329,.057,.058,2),(-.279,.329,.049,.049,2)],"burnt-orange-flat","pe-cap",1.28)
    rings=[(.349,.058,.094,.084),(.378,.071,.132,.107),(.430,.080,.183,.134),(.485,.093,.222,.163),(.534,.090,.245,.178),(.549,.090,.245,.180)]
    for k in range(segments):
        a,b=k*math.tau/segments,(k+1)*math.tau/segments
        cuts=[]
        for y,x,rx,rz in rings:
            xx=rx*(math.cos(a)+math.cos(b))/2;zz=rz*(math.sin(a)+math.sin(b))/2
            dx=rx*(math.cos(b)-math.cos(a));dz=rz*(math.sin(b)-math.sin(a));L=math.hypot(dx,dz)
            cuts.append(f.section("pan",(x+xx,y,zz),L/2+.001,.005,15,(dx/L,0,dz/L),(-dz/L,0,dx/L)))
        f._loft("bowl-wall-"+str(k),"pan",cuts,"cream","vitreous-china-pan",1.32,"body",kit.VIEWS,True,{})
    f.stack("bowl-well","pan",[(.349,.058,.095,.085,2),(.359,.058,.098,.086,2)],"teal-flat","vitreous-china-pan",1.26)
    f.stack("cistern-base","cistern",[(.549,-.256,.079,.161,8),(.563,-.255,.080,.169,8)],"cream","vitreous-china-cistern",1.32)
    for i,z in enumerate([-.18,.18]):
        f.stack("cassette-side-"+str(i),"cistern",[(.559,-.255,.079,.005,12),(.921,-.255,.080,.005,12)],"cream","vitreous-china-cistern",1.36,zc=z)
    for i,x in enumerate([-.331,-.179]):
        box("tank-wall-"+str(i),"cistern",x-.004,x+.004,.558,.921,-.181,.181,"cream","vitreous-china-cistern",1.36)
    f.stack("flush-valve","cistern",[(.562,-.255,.023,.023,2),(.887,-.255,.021,.021,2)],"teal-flat","pp-fittings",1.34)
    f.stack("cistern-cover","cistern-lid",[(.921,-.255,.085,.190,9),(.936,-.255,.085,.190,9),(.939,-.255,.080,.184,9)],"mustard-flat","vitreous-china-cistern",1.39)
    f.stack("dual-pushbutton","button",[(.937,-.255,.028,.028,2),(.944,-.255,.026,.026,2)],"teal-flat","chromed-zinc",1.43)
    for i in range(segments):
        a=i*math.tau/segments;b=(i+1)*math.tau/segments
        def arch(x,rx,rz,l,r):return [(x+rx*math.cos(t),rz*math.sin(t)) for t in (l,(l+r)/2,r)]
        f.board("seat-ring-"+str(i),"seat",arch(.2425,.2355,.178,a,b)+arch(.248,.152,.113,b,a),-.010,0,"mustard-flat","duroplast-seat",1.40)
    outline=[(.2425+.2355*math.cos(k*math.tau/segments),.178*math.sin(k*math.tau/segments)) for k in range(segments)]
    f.board("yellowed-seat-lid","lid",outline,.015,.020,"cream","duroplast-seat",1.44)
    for i,z in enumerate(hinges):
        f.path("hinge-"+str(i),"seat",[(-.145,.577,z-.019,.006),(-.145,.577,z+.019,.006)],"teal-flat","chromed-zinc",1.41)
    ch=decisions(("Close-coupled washdown toilet on a half pallet padded with cardboard.","Stand-WC mit aufgesetztem Spülkasten auf kartongepolsterter Halbpalette."),("The cream ceramic bowl, buff seat ring, separate hinged lid and orange outlet cap remain legible on the pallet.","Die cremefarbene Keramikschale, der ockerfarbene Sitzring, der separate Klappdeckel und die orange Ablaufkappe bleiben auf der Palette erkennbar."),(f"{segments} curved bowl and seat sections.",f"{segments} gekrümmte Schüssel- und Sitzsegmente."),("Fine limescale speckles are omitted.","Feine Kalksprenkel entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Used close-coupled WC on a half pallet.","de":"Gebrauchtes Stand-WC mit Spülkasten auf Halbpalette."} if s==50 else None)
if __name__=="__main__":
    wc(50,22,6,[-.10,.10])
    wc(100,18,5,[-.10,.10])
    wc(200,14,4,[-.10,.10])
    wc(500,10,3,[])
