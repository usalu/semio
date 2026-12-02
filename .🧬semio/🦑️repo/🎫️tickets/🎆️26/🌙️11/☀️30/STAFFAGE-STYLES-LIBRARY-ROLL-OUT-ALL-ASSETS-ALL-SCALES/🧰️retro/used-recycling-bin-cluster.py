"""♻️ Three pivoting sorting bins on four posts, with a discarded bottle on the pad."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-49-study"
def cluster(s,bolts,labels,graffiti):
    f=Fig("used-recycling-bin-cluster","🪑️objects/used-recycling-bin-cluster",s,pen={50:.014,100:.011,200:.008,500:.006}[s])
    f.stack("precast-pad","pad",[(0,0,.280,.850,20),(.080,0,.280,.850,20)],"cream","concrete-weathered",1.01)
    for tag,z in [("r",-.726),("cr",-.242),("cl",.242),("l",.726)]:
        b="post-"+tag
        f.stack(b+"-plate",b,[(.080,0,.064,.064,12),(.090,0,.064,.064,12)],"mustard-flat","steel-rusted",1.05,zc=z)
        f.stack(b+"-shaft",b,[(.09,0,.032,.032,14),(.177,0,.032,.032,14),(1.091,0,.030,.030,14)],"brown-black","steel-powder-coated",1.10,zc=z)
        f.stack(b+"-cap",b,[(1.090,0,.033,.033,12),(1.10,0,.031,.031,10)],"mustard-flat","steel-powder-coated",1.13,zc=z)
        for k,(x,dz) in enumerate(bolts):
            f.orb(f"{b}-bolt-{k}",b,(x,.095,z+dz),(.006,.006,.006),"burnt-orange-flat","steel-rusted",1.09)
    for tag,z,col,stock in [("r",-.484,"mustard-flat","hdpe-yellow-faded"),("c",0,"teal-flat","hdpe-blue-faded"),("l",.484,"burnt-orange-flat","hdpe-grey-faded")]:
        b="bin-"+tag;l="lid-"+tag
        f.stack(b+"-base",b,[(.46,0,.140,.158,8),(.47,0,.142,.159,8)],col,stock,1.17,zc=z)
        for k,sign in enumerate([-1,1]):
            f.stack(b+"-face-"+str(k),b,[(.466,sign*.139,.004,.161,12),(.95,sign*.176,.004,.200,12),(.96,sign*.176,.004,.200,12)],col,stock,1.27,zc=z)
            lower=f.section(b,(0,.467,z+sign*.157),.141,.004,12,kit.X,kit.Z)
            upper=f.section(b,(0,.960,z+sign*.196),.179,.004,12,kit.X,kit.Z)
            f._loft(b+"-side-"+str(k),b,[lower,upper],col,stock,1.26,"body",kit.VIEWS,True,{})
        f.path(b+"-pivot",b,[(0,.88,z-.22,.012),(0,.88,z+.22,.012)],"mustard-flat","steel-powder-coated",1.19)
        lidstock="hdpe-grey-new" if tag=="l" else stock
        f.stack(l+"-cap",l,[(.947,0,.190,.205,12),(.960,0,.192,.208,12),(.965,0,.191,.207,12)],"cream" if tag=="l" else col,lidstock,1.32,zc=z)
        f.path(l+"-grip",l,[(.190,.947,z-.077,.007),(.202,.940,z-.067,.008),(.202,.940,z+.067,.008),(.190,.947,z+.077,.007)],"brown-black",lidstock,1.34)
        if labels:
            f.stack(b+"-label",b,[(.805,.170,.003,.059,10),(.855,.173,.003,.059,10)],"cream",stock,1.29,zc=z)
    if graffiti:
        for i,(y,z,yy,zz) in enumerate([(.675,-.051,.713,-.018),(.713,-.018,.681,.003),(.681,.003,.72,.041)]):
            f.path("tag-stroke-"+str(i),"bin-c",[(.162,y,z,.003),(.165,yy,zz,.003)],"brown-black","hdpe-blue-faded",1.31)
    f.turned("glass-bottle","bottle",[(0,0),(0,.035),(.009,.0385),(.177,.038),(.209,.035),(.232,.017),(.288,.016),(.290,.018),(.30,.017),(.30,.011),(.23,.011)],"teal-flat","glass-green",1.39)
    ch=decisions(("Three tipping bins share a concrete pad and four dark uprights.","Drei Kippbehälter teilen sich eine Betonplatte und vier dunkle Pfosten."),("Gold, teal and orange identify the three fractions. The left bin has a replacement lid and a bottle beside it.","Gold, Petrol und Orange kennzeichnen die drei Fraktionen. Der linke Behälter hat einen Ersatzdeckel, daneben steht eine Flasche."),(f"{len(bolts)} nuts per post base.",f"{len(bolts)} Muttern je Pfostenfuß."),("Fine scratches in the tubs are omitted.","Feine Kratzer der Wannen entfallen."))
    f.write(ch,ch,{"en":"Used three-bin recycling station.","de":"Gebrauchte Dreifach-Wertstoffstation."} if s==50 else None)
if __name__=="__main__":
    cluster(50,[(-.048,-.048),(.048,-.048),(-.048,.048),(.048,.048)],True,True)
    cluster(100,[(-.048,-.048),(.048,.048)],True,True)
    cluster(200,[(.048,.048)],True,False)
    cluster(500,[],False,False)
