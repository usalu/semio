"""🕯️ Tiny rolled aluminium candle cup with wax well, black wick and two-part flame."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-43-study"

def candle(s,creases,tip,highlight):
    f=Fig("tealight","🪑️objects/tealight",s,pen={50:.0014,100:.0011,200:.0008,500:.0006}[s])
    f.turned("foil-cup","cup",[(0,0),(0,.0175),(.0006,.0185),(.002,.0188),(.0147,.0188),(.0153,.019),(.016,.019),(.016,.0184),(.0151,.0182),(.002,.0182),(.0009,.0171),(.0009,0)],"teal-flat","aluminium-cup",2.01)
    f.turned("wax-well","wax",[(0,0),(0,.0173),(.001,.0180),(.0128,.0180),(.014,.0174),(.0138,.0130),(.0129,.006),(.0126,0)],"cream","paraffin",2.05)
    for k,x in enumerate(creases):
        z=-(.01865**2-x*x)**.5
        f.path("pressed-crease-"+str(k),"cup",[(x,.001,z,.0003),(x+.0003,.0128,z,.0003)],"mustard-flat","aluminium-cup",2.11,slender=True)
    f.turned("wick-tab","wick",[(-.014,0),(-.014,.0058),(-.013,.0058),(-.013,0)],"brown-black","wick-cotton",2.07)
    f.path("burnt-wick","wick",[(0,.0137,0,.0007),(.0001,.0177,0,.0007),(.0006,.0214,0,.0006)],"brown-black","wick-cotton",2.16,slender=True)
    f.stack("flame-base","flame-body",[(.0185,.0002,.0007,.0007,2),(.0203,.0001,.0024,.0022,2),(.0241,-.0001,.004,.0038,2),(.0272,0,.0036,.0034,2),(.0318,.0006,.0007,.0007,2)],"burnt-orange-flat","flame",2.20)
    f.stack("flame-tongue","flame-tip",tip,"mustard-flat","flame",2.22)
    if highlight:f.orb("warm-heart","flame-body",(.0002,.024,-.0028),(.0015,.0029,.0007),"cream","flame",2.23,steps=8)
    for view in ["elevation","front"]:
        for shape in f.views[view]:
            if shape["id"]=="foil-cup":shape["z"]=2.10
    ch=decisions(("Small tea candle in a shallow folded foil cup.","Kleines Teelicht in flach gefaltetem Aluminiumbecher."),("The wax, charred wick and separate lower and upper flame follow the flicker rig.","Wachs, verkohlter Docht und getrennte untere und obere Flamme folgen der Flackerbewegung."),(f"{len(creases)} visible foil creases.",f"{len(creases)} sichtbare Folienfalten."),("Microscopic wax grain is omitted.","Mikroskopische Wachskörnung entfällt."))
    f.write(ch if s!=500 else None,ch,{"en":"Small tea candle with a pointed yellow flame.","de":"Kleines Teelicht mit spitzer gelber Flamme."} if s==50 else None)

if __name__=="__main__":
    candle(50,[-.013,-.006,.002,.009,.014],[(.024,0,.0013,.0012,2),(.028,0,.0032,.0030,2),(.032,.0005,.0027,.0024,2),(.036,.0012,.0014,.0012,2),(.0405,.0019,.0003,.0003,2)],True)
    candle(100,[-.011,.001,.012],[(.024,0,.0014,.0012,2),(.028,0,.0032,.0030,2),(.033,.0008,.0023,.0021,2),(.0405,.0019,.0003,.0003,2)],True)
    candle(200,[-.009,.010],[(.024,0,.0015,.0014,2),(.028,.0002,.0032,.0029,2),(.0405,.0018,.0003,.0003,2)],False)
    candle(500,[],[(.024,0,.0017,.0015,2),(.028,.0002,.0032,.0030,2),(.0405,.0016,.0004,.0004,2)],False)
