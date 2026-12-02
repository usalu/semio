"""🎼 Gilded forty-seven-string pedal harp on a carpeted trolley under its patched cover."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-45-study"
def harp(s,tones,flutes,trim):
    f=Fig("used-concert-harp","🪑️objects/used-concert-harp",s,pen={50:.010,100:.008,200:.006,500:.004}[s])
    for i,(tag,x) in enumerate([("rear",-.010),("front",.530)]):
        for j,z in enumerate([-.19,.19]):
            f.orb(f"castor-{tag}-{j}","castors-"+tag,(x,.025,z),(.025,.025,.011),"brown-black","polyurethane-grey",1.01)
            f.path(f"fork-{tag}-{j}","castors-"+tag,[(x,.025,z,.009),(x+.012,.068,z,.011)],"mustard-flat","steel-zinc",1.04)
    f.stack("birch-dolly","trolley",[(.068,.26,.34,.25,15),(.087,.26,.34,.25,15)],"burnt-orange-flat","plywood-birch",1.08)
    f.stack("carpet","trolley",[(.086,.26,.336,.246,14),(.091,.26,.336,.246,14)],"teal-flat","carpet-felt",1.09)
    for i,z in enumerate([-.241,.241]):
        f.path("trolley-rim-"+str(i),"trolley",[(-.074,.095,z,.008),(.594,.095,z,.008)],"mustard-flat","pine-batten",1.11)
    for i,x in enumerate([.010,.50]):
        for j,z in enumerate([-.17,.17]):
            f.orb(f"rubber-foot-{i}-{j}","harp",(x,.106,z),(.020,.015,.020),"brown-black","rubber-black",1.13)
    f.stack("pedestal","harp",[(.116,.262,.292,.215,5),(.145,.260,.29,.198,5),(.192,.265,.279,.189,5),(.221,.258,.261,.181,5)],"burnt-orange-flat","maple-lacquer",1.17)
    f.stack("pedestal-moulding","harp",[(.194,.265,.282,.197,5),(.207,.265,.279,.194,5)],"mustard-flat","gold-leaf-worn",1.19)
    for name,z in zip("dc befga".replace(" ",""),[.14,.10,.06,-.06,-.10,-.14,-.18]):
        b="pedal-"+name
        f.path(b+"-lever",b,[(.20,.176,z,.007),(.006,.168,z,.008),(-.079,.194,z,.009)],"mustard-flat","brass-tarnished",1.20)
        f.orb(b+"-toe",b,(-.082,.194,z),(.020,.011,.010),"brown-black","pedal-rubber",1.21)
    f.stack("column-pediment","column",[(.221,.48,.058,.058,3),(.258,.48,.058,.058,3),(.276,.48,.046,.046,2),(.31,.48,.050,.050,2),(.342,.48,.036,.036,2)],"mustard-flat","gold-leaf-worn",1.25)
    f.stack("fluted-pillar","column",[(.339,.48,.036,.036,2),(1.691,.48,.036,.036,2)],"mustard-flat","gold-leaf-worn",1.25)
    for k in range(flutes):
        a=k*math.tau/flutes
        x,z=.48+.034*math.cos(a),.034*math.sin(a)
        f.path("flute-"+str(k),"column",[(x,.355,z,.002),(x,1.678,z,.002)],"burnt-orange-flat","maple-lacquer",1.26)
    f.stack("worn-crown","column",[(1.69,.48,.041,.041,2),(1.719,.48,.060,.060,4),(1.777,.48,.054,.054,3),(1.852,.48,.074,.074,5),(1.908,.48,.066,.066,4),(1.941,.48,.026,.026,2)],"mustard-flat","gold-leaf-worn",1.31)
    upper=[(-.539,1.615),(-.512,1.688),(-.409,1.727),(-.284,1.716),(-.146,1.678),(.012,1.705),(.154,1.779),(.304,1.870),(.454,1.903),(.470,1.827),(.333,1.784),(.168,1.689),(.01,1.610),(-.149,1.568),(-.314,1.598),(-.447,1.632),(-.50,1.535)]
    f.slab("swept-neck","neck",upper,-.024,.024,"burnt-orange-flat","maple-lacquer",1.34)
    f.stack("sloped-soundbox","soundbox",[(.221,.168,.172,.208,3),(.35,.163,.167,.225,3),(.62,.013,.147,.194,3),(.95,-.165,.126,.159,3),(1.31,-.344,.090,.107,3),(1.583,-.478,.047,.061,3)],"burnt-orange-flat","spruce-varnished",1.33)
    f.path("soundboard-spine","soundbox",[(.343,.355,0,.013),(.108,.743,0,.012),(-.191,1.237,0,.009),(-.442,1.591,0,.006)],"mustard-flat","spruce-varnished",1.38)
    for i in tones:
        x=.300-.697*i/46
        lo=.447+1.098*i/46
        hi=1.800-.180*math.sin(math.pi*i/46)-.174*i/46
        pigment="burnt-orange-flat" if i%7==0 else "teal-flat" if i%7==3 else "cream"
        f.path("string-"+str(i),"strings",[(x,lo,0,.0013),(x,hi,0,.0013)],pigment,"wound-string" if i<12 else "gut-string" if i<32 else "nylon-string",1.42,slender=True)
    outline=[(-.072,.291),(.564,.291),(.570,1.864),(.531,1.956),(.434,1.942),(.238,1.858),(.042,1.767),(-.14,1.746),(-.315,1.780),(-.486,1.751),(-.553,1.654),(-.490,1.411),(-.310,.941)]
    for j,z in enumerate([-.247,.247]):
        f.slab("padded-cheek-"+str(j),"cover",outline,z-.007,z+.007,"teal-flat","padded-nylon",1.82)
    for j,((x,y),(xx,yy)) in enumerate(zip(outline,outline[1:]+outline[:1])):
        if j==0:continue
        L=math.hypot(xx-x,yy-y);px=-.009*(yy-y)/L;py=.009*(xx-x)/L
        f.slab("cover-welt-"+str(j),"cover",[(x,y),(xx,yy),(xx+px,yy+py),(x+px,y+py)],-.247,.247,"teal-flat","padded-nylon",1.83)
    for j,z in enumerate([-.255,.255]):
        f.slab("repair-tape-"+str(j),"cover",[(.14,1.46),(.15,1.51),(.36,1.558),(.35,1.512)],z-.001,z+.001,"mustard-flat","padded-nylon",1.85)
        if trim:
            f.path("hem-stitch-"+str(j),"cover",[(-.056,.312,z,.0025),(.539,.312,z,.0025)],"cream","padded-nylon",1.86)
    ch=decisions(("Covered concert pedal harp on a carpeted four-caster mover.","Abgedeckte Konzertpedalharfe auf einem teppichbelegten Rollbrett."),("The patched bag lifts away from the gilded pillar, curved neck and seven independent pedals.","Die geflickte Hülle lässt sich von vergoldeter Säule, geschwungenem Hals und sieben unabhängigen Pedalen lösen."),(f"{len(tones)} individually placed strings remain at this scale.",f"{len(tones)} einzeln gesetzte Saiten bleiben in diesem Maßstab."),("Individual tuning discs are omitted.","Einzelne Stimmscheiben entfallen."))
    f.write(ch,ch,{"en":"Used concert harp with transport cover.","de":"Gebrauchte Konzertharfe mit Transporthülle."} if s==50 else None)
if __name__=="__main__":
    harp(50,range(47),8,True)
    harp(100,range(0,47,2),5,True)
    harp(200,range(0,47,3),3,False)
    harp(500,range(0,47,6),0,False)
