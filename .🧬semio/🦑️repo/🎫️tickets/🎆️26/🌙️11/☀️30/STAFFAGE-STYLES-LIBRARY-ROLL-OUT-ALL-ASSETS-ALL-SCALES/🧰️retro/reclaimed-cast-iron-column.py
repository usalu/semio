"""🏛️ Salvaged hollow Gründerzeit column laid in timber cradles with former bedding and two slings."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-65-study"
def column(s,base,cap,rust,bolts):
    f=Fig("reclaimed-cast-iron-column","🧱️components/reclaimed-cast-iron-column",s,pen={50:.0040,100:.0033,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    box("foot-flange","column-base",0,.030,.03593,.39593,-.180,.180,"burnt-orange-flat","cast-iron-rusted",1.15)
    f.turned("base-moulding","column",base,"mustard-flat","cast-iron-painted",1.17)
    f.turned("hollow-shaft","column",[(.150,.080),(.245,.086),(1.340,.079),(2.490,.073),(3.060,.070),(3.060,.050),(.150,.060)],"teal-flat","cast-iron-painted",1.16)
    f.turned("bell-capital","column",cap,"mustard-flat","cast-iron-painted",1.19)
    box("head-plate","column-capital",3.320,3.350,.04593,.38593,-.170,.170,"burnt-orange-flat","cast-iron-painted",1.20)
    box("shimming-plate","column-capital",3.350,3.356,.05093,.38093,-.105,.105,"brown-black","steel-rusted",1.22)
    for i,z in enumerate([-.135,.115]):
        box("lug-"+str(i),"column-capital",3.350,3.400,.04593,.38593,z,z+.020,"burnt-orange-flat","cast-iron-rusted",1.23)
    for i,(y,z) in enumerate(bolts):f.run("cut-stud-"+str(i),"column-capital",[(3.31,y,.010,.010,2),(3.362,y,.010,.010,2)],"brown-black","steel-rusted",1.22,zc=z)
    for tag,x in [("a",.55135),("b",2.85135)]:
        for i,(zl,zr,h) in enumerate([(-.35,-.091,.160),(-.091,.091,.119),(.091,.35,.160)]):
            box("cradle-"+tag+str(i),"cradle-"+tag,x-.080,x+.080,0,h,zl,zr,"mustard-flat","softwood",1.11)
    for tag,xa,xb in [("a",.768,1.688),("b",2.638,1.714)]:
        b="sling-"+tag
        f.path("loop-out-"+tag,b,[(xa,.295,-.089,.008),((xa+xb)/2,.307,-.091,.008),(xb,.301,0,.008)],"burnt-orange-flat","polyester-sling",1.23)
        f.path("loop-in-"+tag,b,[(xb,.301,0,.008),((xa+xb)/2,.308,.089,.008),(xa,.295,.088,.008)],"burnt-orange-flat","polyester-sling",1.23)
    for i,(x,y) in enumerate(rust):f.path("shaft-patina-"+str(i),"column",[(x,y,-.074,.003),(x+.062,y+.005,-.075,.003),(x+.141,y+.003,-.074,.003)],"burnt-orange-flat","cast-iron-rusted",1.19)
    f.slab("old-bedding","column-base",[(-.008,.076),(.001,.075),(.001,.178),(-.003,.168),(-.007,.142)],-.132,-.056,"cream","mortar",1.22)
    ch=decisions(("Salvaged tapered cast-iron column on timber cradles.","Geborgene verjüngte Gusseisenstütze auf Holzlagern."),("Moulded foot and bell capital frame the hollow shaft, with cut fittings and folded slings.","Profilierter Fuß und Glockenkapitell fassen den Hohlschaft mit abgetrennten Beschlägen und flachen Hebeschlingen."),(f"{len(cap)} capital profile stations.",f"{len(cap)} Profilpunkte am Kapitell."),("Small casting pores are omitted.","Einzelne Gussporen entfallen."))
    f.write(ch,ch,{"en":"Reclaimed cast-iron column.","de":"Wiedergewonnene Gusseisenstütze."} if s==50 else None)
if __name__=="__main__":
    column(50,[(.030,.124),(.041,.129),(.052,.126),(.056,.116),(.068,.116),(.073,.104),(.089,.093),(.111,.084),(.132,.082),(.137,.091),(.149,.091),(.150,.060),(.030,.060)],[(3.060,.070),(3.072,.081),(3.091,.081),(3.098,.075),(3.137,.077),(3.180,.086),(3.225,.101),(3.270,.125),(3.289,.133),(3.296,.140),(3.320,.140),(3.320,.050),(3.060,.050)],[(.335,.225),(1.637,.231),(2.292,.208)],[(.356,.080),(.075,-.080)])
    column(100,[(.030,.124),(.044,.129),(.059,.115),(.074,.104),(.105,.085),(.132,.082),(.138,.091),(.149,.091),(.150,.060),(.030,.060)],[(3.060,.070),(3.079,.081),(3.101,.075),(3.158,.080),(3.223,.101),(3.274,.127),(3.298,.140),(3.320,.140),(3.320,.050),(3.060,.050)],[(.356,.225),(2.283,.208)],[(.356,.080),(.075,-.080)])
    column(200,[(.030,.125),(.047,.129),(.075,.104),(.112,.084),(.149,.087),(.150,.060),(.030,.060)],[(3.060,.070),(3.083,.080),(3.142,.077),(3.224,.102),(3.298,.140),(3.320,.140),(3.320,.050),(3.060,.050)],[],[(.356,.080)])
    column(500,[(.030,.126),(.055,.128),(.102,.089),(.150,.084),(.150,.060),(.030,.060)],[(3.060,.070),(3.162,.078),(3.242,.109),(3.301,.140),(3.320,.140),(3.320,.050),(3.060,.050)],[],[])
