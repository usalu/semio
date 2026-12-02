"""🎺 Student B-flat trumpet in an open accessory case with two mutes and valve oil."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-50-study"
def horn(s,bends,rings,labels):
    f=Fig("used-trumpet","🪑️objects/used-trumpet",s,pen={50:.008,100:.006,200:.0045,500:.0035}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,c,m,order):
        f.stack(tag,b,[(y0,(x1+x0)/2,(x1-x0)/2,(z1-z0)/2,14),(y1,(x1+x0)/2,(x1-x0)/2,(z1-z0)/2,14)],c,m,order,zc=(z1+z0)/2)
    box("case-bottom","case",-.32,.32,0,.006,-.165,.165,"burnt-orange-flat","case-ply-tolex",1.01)
    box("plush-bed","case",-.311,.311,.006,.020,-.156,.156,"teal-flat","plush-foam",1.06)
    for i,z in enumerate([-.162,.162]):
        box("case-long-wall-"+str(i),"case",-.320,.320,.006,.118,z-.003,z+.003,"burnt-orange-flat","case-ply-tolex",1.14)
    for i,x in enumerate([-.317,.317]):
        box("case-end-"+str(i),"case",x-.003,x+.003,.006,.118,-.16,.16,"burnt-orange-flat","case-ply-tolex",1.14)
    box("compartment-divider","case",-.31,.31,.016,.047,.001,.010,"mustard-flat","plush-foam",1.16)
    def ld(tag,x0,x1,w0,w1,v0,v1,c,m,z):
        f.board(tag,"lid",[(x0,w0),(x1,w0),(x1,w1),(x0,w1)],v0,v1,c,m,z)
    ld("lid-exterior",0,.64,-.334,0,.052,.058,"teal-flat","case-ply-tolex",1.22)
    ld("lid-velvet",.010,.630,-.325,-.009,.047,.052,"mustard-flat","plush-foam",1.20)
    for i,w in enumerate([-.334,-.005]):
        ld("lid-long-edge-"+str(i),0,.64,w,w+.005,0,.058,"teal-flat","case-ply-tolex",1.24)
    for i,x in enumerate([0,.635]):
        ld("lid-end-"+str(i),x,x+.005,-.330,0,0,.058,"teal-flat","case-ply-tolex",1.24)
    f.path("handle","case",[(-.076,.074,-.163,.006),(-.066,.074,-.194,.007),(.066,.074,-.194,.007),(.078,.074,-.163,.006)],"brown-black","handle-pvc",1.27)
    for j,x in enumerate([-.182,.182]):
        box("latch-"+str(j),"case",x-.012,x+.012,.083,.118,-.169,-.162,"mustard-flat","nickel-steel",1.29)
    f.turned("straight-mute","straight-mute",[(0,0),(0,.049),(.018,.048),(.110,.019),(.141,.012),(.144,.012),(.144,0)],"cream","aluminium-spun",1.31)
    f.turned("cup-mute","cup-mute",[(0,0),(0,.051),(.010,.052),(.044,.045),(.073,.021),(.131,.010),(.143,.009),(.143,0)],"burnt-orange-flat","fibre-painted",1.31)
    f.turned("valve-oil","oil-bottle",[(0,0),(0,.015),(.053,.016),(.060,.014),(.065,.009),(.071,.008),(.071,0)],"cream","pe-bottle",1.32)
    f.path("leadpipe","trumpet",[(-.177,.042,-.09,.006),(-.135,.042,-.09,.006),(.107,.042,-.078,.006),(.163,.042,-.076,.006)],"mustard-flat","brass-lacquer",1.40)
    def uturn(tag,b,x,z,r,width,y,count):
        curve=[(x+r*math.cos(-math.pi/2+j*math.pi/count),y,z+r*math.sin(-math.pi/2+j*math.pi/count),.006) for j in range(count+1)]
        f.path(tag,b,[(x-width,y,z-r,.006),*curve,(x-width,y,z+r,.006)],"mustard-flat","brass-lacquer",1.43)
    uturn("main-tuning-bow","main-slide",.215,-.058,.019,.058,.042,bends)
    f.path("lower-main-pipe","trumpet",[(.175,.042,-.039,.006),(.085,.042,-.032,.006),(.070,.060,-.042,.006)],"mustard-flat","brass-lacquer",1.41)
    for i,(tag,x,z,r,w,y) in enumerate([("slide-1",-.024,-.051,.012,.018,.042),("slide-2",.100,-.019,.011,.021,.042),("slide-3",-.056,-.028,.018,.039,.082)]):
        uturn("valve-loop-"+str(i),tag,x,z,r,w,y,bends)
    f.path("bell-return","trumpet",[(.033,.064,-.048,.006),(-.129,.066,-.047,.006),(-.160,.069,-.052,.007),(-.175,.075,-.066,.007),(-.174,.081,-.081,.007),(-.152,.082,-.090,.007),(.136,.082,-.090,.009)],"mustard-flat","brass-lacquer",1.44)
    f.turned("bell-flare","bell",[(.298,.009),(.350,.012),(.383,.016),(.414,.024),(.443,.036),(.465,.052),(.474,.0615),(.476,.061),(.466,.050),(.445,.0345),(.416,.022),(.385,.014),(.351,.010),(.298,.007)],"mustard-flat","brass-lacquer",1.48)
    f.turned("silver-mouthpiece","mouthpiece",[(-.065,.008),(-.064,.014),(-.058,.014),(-.053,.011),(-.044,.009),(-.021,.007),(.023,.005),(.023,.003),(-.047,.006),(-.060,.009)],"cream","silver-plate",1.47)
    for j,x in enumerate([.023,.047,.071],1):
        b="casing-"+str(j);piston="piston-"+str(j)
        f.path(b,b,[(x,.061,-.108,.010),(x,.061,-.018,.010)],"burnt-orange-flat","brass-worn",1.50)
        f.path("valve-stem-"+str(j),piston,[(x,.061,-.108,.004),(x,.061,-.140,.004)],"cream","nickel-silver",1.52)
        f.orb("pearl-"+str(j),piston,(x,.061,-.141),(.008,.008,.004),"cream","button-pearl",1.54)
        for k,z in enumerate(rings):
            f.path(f"valve-cap-{j}-{k}",b,[(x,.061,z-.002,.011),(x,.061,z+.002,.011)],"mustard-flat","nickel-silver",1.51)
    f.path("finger-ring","ring-3",[(-.042+.013*math.cos(k*math.tau/16),.082,-.003+.013*math.sin(k*math.tau/16),.002) for k in range(17)],"mustard-flat","brass-worn",1.53)
    if labels:ld("inventory-card",.088,.167,-.238,-.192,.058,.0585,"cream","tolex-torn",1.28)
    ch=decisions(("Student trumpet with three independent piston valves and a flared brass bell in an open hard case.","Schülertrompete mit drei unabhängigen Pumpventilen und Messingschallbecher im offenen Koffer."),("Two mutes and a valve-oil bottle sit in a separate plush-lined compartment beside the folded tubing.","Zwei Dämpfer und ein Ventilölfläschchen liegen im eigenen Plüschfach neben den gefalteten Rohren."),(f"{bends} facets per tuning bow.",f"{bends} Abschnitte je Stimmzugbogen."),("Fine lacquer scratches are omitted.","Feine Lackkratzer entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Used B-flat student trumpet, mutes and valve oil.","de":"Gebrauchte B-Schülertrompete, Dämpfer und Ventilöl."} if s==50 else None)
if __name__=="__main__":
    horn(50,12,[-.108,-.019],True)
    horn(100,9,[-.108,-.019],True)
    horn(200,7,[-.108],False)
    horn(500,5,[],False)
