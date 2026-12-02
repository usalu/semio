"""🧺 Pine A-frame picnic table with two hinged bench seats and painted plank ends."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-34-study"

def picnic(s,bolts,endcaps,grains):
    f=Fig("picnic-table","🛋️furniture/picnic-table",s,pen={50:.035,100:.027,200:.020,500:.014}[s])
    timber="pine-timber";steel="steel-galvanised"
    for j,(a,b) in enumerate([(-.350,-.237),(-.231,-.119),(-.113,-.003),(.003,.113),(.119,.231),(.237,.350)]):
        f.slab("table-plank-"+str(j),"top",[(a,.716),(a+.004,.710),(b-.004,.710),(b,.716),(b,.746),(b-.004,.750),(a+.004,.750),(a,.746)],-.900,.900,"mustard-flat" if j not in [1,4] else "burnt-orange-flat",timber,2.52)
        if endcaps:
            for k,z in enumerate([-.898,.898]):f.slab(f"plank-tip-{j}-{k}","top",[(a+.002,.715),(b-.002,.715),(b-.002,.747),(a+.002,.747)],z-.002,z+.002,"burnt-orange-flat",timber,2.59)
        if j in grains:f.path("grain-"+str(j),"top",[(a+.039,.749,-.670,.002),(a+.044,.749,-.433,.0025),(a+.030,.749,-.290,.0025),(a+.037,.749,-.173,.001)],"cream",timber,2.61,slender=True)
    for k,z in enumerate([-.800,.800]):
        for side,sign in [("left",-1),("right",1)]:
            p0=[(.622,0),(.714,0),(.297,.710),(.200,.710)]
            f.slab("a-leg-"+side+"-"+str(k),"frame",[(sign*x,y) for x,y in p0],z-.0225,z+.0225,"teal-flat",timber,2.10)
            f.path("diagonal-brace-"+side+"-"+str(k),"frame",[(sign*.378,.389,z,.021),(sign*.255,.611,z*.57,.019),(sign*.235,.707,z*.37,.017)],"burnt-orange-flat",timber,2.15,slender=True)
            if bolts:
                for j,(x,y) in enumerate([(.455,.376),(.261,.664)]):f.orb(f"bolt-{side}-{k}-{j}","frame",(sign*x,y,z+(.025 if z>0 else -.025)),(.011,.011,.003),"brown-black",steel,2.35,steps=8)
        f.slab("bench-tie-"+str(k),"frame",[(-.529,.332),(-.517,.327),(.517,.327),(.529,.332),(.529,.417),(.517,.423),(-.517,.423),(-.529,.417)],z-.022,z+.022,"mustard-flat",timber,2.18)
        f.slab("top-cleat-"+str(k),"frame",[(-.330,.632),(-.310,.615),(.310,.615),(.330,.632),(.330,.711),(-.330,.711)],z-.023,z+.023,"burnt-orange-flat",timber,2.21)
    for side,sign in [("l",-1),("r",1)]:
        b="bench-"+side
        for j,(a,bx) in enumerate([(.460,.605),(.615,.760)]):
            f.slab(f"bench-plank-{side}-{j}",b,[(sign*a,.403),(sign*(a+.004),.400),(sign*(bx-.004),.400),(sign*bx,.404),(sign*bx,.437),(sign*(bx-.004),.440),(sign*(a+.004),.440),(sign*a,.437)],-.750,.750,"mustard-flat" if j==0 else "burnt-orange-flat",timber,2.40)
        for k,z in enumerate([-.694,0,.694]):
            f.slab(f"cross-batten-{side}-{k}",b,[(sign*.468,.355),(sign*.750,.355),(sign*.750,.400),(sign*.468,.400)],z-.024,z+.024,"teal-flat",timber,2.29)
        for k,z in enumerate([-.725,.725]):
            f.slab(f"hinge-cheek-{side}-{k}",b,[(sign*.431,.358),(sign*.454,.348),(sign*.524,.359),(sign*.537,.391),(sign*.517,.403),(sign*.461,.398),(sign*.431,.385)],z-.009,z+.009,"brown-black",steel,2.35)
    ch=decisions(("Pine picnic table with two folding plank benches.","Picknicktisch aus Kiefer mit zwei klappbaren Lattenbänken."),("Two teal A-frames, six top planks and paired seat boards keep their distinct outlines.","Zwei petrolfarbene A-Rahmen, sechs Tischbohlen und paarige Sitzbretter bleiben erkennbar."),(f"Grain accents on {len(grains)} top planks.",f"Maserungsakzente auf {len(grains)} Tischbohlen."),("Concealed screw threads are omitted.","Verdeckte Schraubengewinde entfallen."))
    f.write(ch,ch,{"en":"Painted pine picnic setting.","de":"Lackierte Picknickgarnitur aus Kiefer."} if s==50 else None)

if __name__=="__main__":
    picnic(50,True,True,[0,1,2,3,4,5])
    picnic(100,True,True,[0,2,4])
    picnic(200,True,False,[1,4])
    picnic(500,False,False,[])
