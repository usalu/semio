"""🧱 Thin external insulation over a bonded 365 mm brick wall, in a one-metre section."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-63-study"
def wall(s,levels,headerCuts,stretcherCuts,woolJoints,pins):
    f=Fig("etics-brick-wall-12","🧱️components/etics-brick-wall-12",s,pen={50:.0040,100:.0033,200:.0025,500:.0018}[s])
    def block(tag,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,"root",[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    block("inside-plaster",0,.015,0,1,-.500,.500,"cream","lime-plaster",1.14)
    block("mortar-bed",.015,.380,0,1,-.499,.499,"cream","masonry-mortar",1.12)
    for row,(y0,y1) in enumerate(levels):
        split=.135 if row%2==0 else .259
        for half,(x0,x1,cuts) in enumerate([(.015,split-.004,stretcherCuts if row%2==0 else headerCuts),(split+.004,.380,headerCuts if row%2==0 else stretcherCuts)]):
            for j,(a,b) in enumerate(zip(cuts,cuts[1:])):
                edge0=a if j==0 else a+.003
                edge1=b if j==len(cuts)-2 else b-.003
                block("brick-"+str(row)+"-"+str(half)+"-"+str(j),x0,x1,y0,y1,edge0,edge1,"burnt-orange-flat","solid-brick",1.17)
    block("adhesive",.380,.390,0,1,-.500,.500,"brown-black","etics-adhesive",1.16)
    for j,(y0,y1,zcut) in enumerate(woolJoints):
        for k,(a,b) in enumerate([(-.500,zcut),(zcut,.500)]):
            block("wool-"+str(j)+"-"+str(k),.390,.510,y0,y1,a,b,"mustard-flat","mineral-wool",1.18)
    block("render-bed",.510,.518,0,1,-.500,.500,"teal-flat","mineral-render",1.20)
    block("finish",.518,.530,0,1,-.500,.500,"cream","mineral-render",1.21)
    for j,(z,y) in enumerate(pins):
        f.run("pin-"+str(j),"root",[(.334,y,.003,.003,2),(.505,y,.003,.003,2)],"brown-black","etics-anchor",1.19,zc=z)
        f.run("anchor-plate-"+str(j),"root",[(.505,y,.027,.027,2),(.510,y,.028,.028,2)],"teal-flat","etics-anchor",1.19,zc=z)
    for sh in f.views["elevation"]:
        if sh["id"]=="mortar-bed":sh["z"]=1.09
    ch=decisions(("Solid-brick wall section with 120 mm mineral wool and exterior render.","Vollziegel-Wandschnitt mit 120 mm Mineralwolle und Außenputz."),("The bonded brick and alternating bed joints remain visible at the cut ends beside the narrower insulation layer.","Neben der schmaleren Dämmschicht bleiben Ziegelverband und versetzte Fugen an den Schnittflächen sichtbar."),(f"{len(levels)} masonry courses.",f"{len(levels)} Mauerwerksschichten."),("Wool fibres are omitted.","Einzelne Wollfasern entfallen."))
    f.write(ch,ch,{"en":"Brick wall with 12 cm external insulation.","de":"Ziegelwand mit 12 cm Außendämmung."} if s==50 else None)
if __name__=="__main__":
    wall(50,[(.012,.083),(.095,.167),(.179,.250),(.262,.333),(.345,.417),(.429,.500),(.512,.583),(.595,.667),(.679,.750),(.762,.833),(.845,.917),(.929,1)],[-.500,-.472,-.348,-.224,-.100,.024,.148,.272,.396,.500],[-.500,-.411,-.160,.091,.342,.500],[(0,.400,.150),(.400,1,-.250)],[(.150,.400),(-.250,.400),(-.250,.088),(.150,.800)])
    wall(100,[(.009,.122),(.134,.247),(.259,.372),(.384,.497),(.509,.622),(.634,.747),(.759,.872),(.884,1)],[-.500,-.356,-.187,-.019,.150,.319,.500],[-.500,-.275,-.018,.240,.500],[(0,.400,.150),(.400,1,-.250)],[(.150,.400),(-.250,.088)])
    wall(200,[(.008,.193),(.207,.393),(.407,.593),(.607,.793),(.807,1)],[-.500,-.290,-.044,.210,.500],[-.500,-.166,.177,.500],[(0,.400,.150),(.400,1,-.250)],[])
    wall(500,[(.006,.319),(.337,.649),(.667,1)],[-.500,-.092,.240,.500],[-.500,.033,.500],[(0,1,.100)],[])
