"""☕ Inverted oak coffee table on a blanket over a steel-legged depot table."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-37-study"

def depot(s,rail,glides,edge):
    f=Fig("used-coffee-table","🛋️furniture/used-coffee-table",s,pen={50:.026,100:.020,200:.015,500:.010}[s])
    for i,(x,z) in enumerate([(-.36,-.56),(.36,-.56),(-.36,.56),(.36,.56)]):
        f.stack("depot-upright-"+str(i),"depot-table",[(0,x,.018,.018,5),(.022,x,.020,.020,5),(.718,x,.020,.020,5)],"teal-flat","powder-coated-steel",1.82,zc=z)
        if glides:f.stack("rubber-shoe-"+str(i),"depot-table",[(0,x,.020,.020,5),(.021,x,.021,.021,5)],"brown-black","glide-plastic",1.88,zc=z)
    for i,z in enumerate([-.558,.558]):
        f.slab("cross-stretcher-"+str(i),"depot-table",[(-.36,.658),(.36,.658),(.36,.716),(-.36,.716)],z-.015,z+.015,"teal-flat","powder-coated-steel",1.91)
    f.slab("depot-surface","depot-table",[(-.400,.715),(.400,.715),(.400,.740),(-.400,.740)],-.600,.600,"cream","melamine-chipboard",1.94)
    f.slab("folded-moving-pad","blanket",[(-.360,.743),(-.352,.740),(.352,.740),(.360,.744),(.356,.752),(-.356,.752)],-.580,.580,"teal-flat","felt-blanket",2.01)
    f.slab("inverted-top","table",[(-.300,.755),(-.297,.752),(.297,.752),(.300,.755),(.300,.774),(.297,.777),(-.297,.777),(-.300,.774)],-.550,.550,"mustard-flat","veneered-chipboard",2.12)
    for i,(x,z) in enumerate([(-.248,-.498),(.248,-.498),(-.248,.498),(.248,.498)]):
        f.stack("upended-oak-leg-"+str(i),"frame",[(.777,x,.023,.023,5),(.805,x,.024,.024,5),(1.149,x,.021,.021,5),(1.202,x,.019,.019,5)],"burnt-orange-flat","oak-solid",2.23,zc=z)
    for i,z in enumerate([-.496,.496]):
        f.slab("short-apron-"+str(i),"frame",[(-.246,.778),(.246,.778),(.246,.832),(-.246,.832)],z-.014,z+.014,"burnt-orange-flat","oak-solid",2.24)
    if rail:
        for i,x in enumerate([-.248,.248]):
            f.slab("long-apron-"+str(i),"frame",[(x-.012,.777),(x+.012,.777),(x+.012,.832),(x-.012,.832)],-.498,.498,"mustard-flat","oak-solid",2.24)
    f.slab("lower-shelf-facing-up","shelf",[(-.260,1.076),(-.255,1.072),(.255,1.072),(.260,1.076),(.260,1.091),(-.260,1.091)],-.510,.510,"mustard-flat","veneered-chipboard",2.37)
    if edge:
        for i,z in enumerate([-.508,.508]):
            f.slab("veneer-lipping-"+str(i),"shelf",[(-.254,1.074),(.254,1.074),(.254,1.090),(-.254,1.090)],z-.002,z+.002,"burnt-orange-flat","oak-solid",2.39)
    ch=decisions(("Upturned coffee table with four feet above its shelf.","Umgedrehter Couchtisch mit vier Füßen über dem Ablageboden."),("The depot worktop and its protective felt pad stay on their own rig.","Magazintisch und schützende Filzdecke bleiben am eigenen Gestell."),("Oak aprons frame the inverted veneered top.","Eichenzargen rahmen die umgedrehte furnierte Platte."),("Fine wood grain is omitted.","Die feine Holzmaserung entfällt."))
    f.write(ch,ch,{"en":"Upturned coffee table on padded depot bench.","de":"Umgedrehter Couchtisch auf gepolstertem Magazintisch."} if s==50 else None)

if __name__=="__main__":
    depot(50,True,True,True)
    depot(100,True,False,True)
    depot(200,True,False,False)
    depot(500,False,False,False)
