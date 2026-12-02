"""🪚 Slatted spruce crate of salvaged oak blocks with tarred backs and a separate herringbone sample."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-66-study"
def crate(s,levels,columns,staves,sampleRows,tar):
    f=Fig("reclaimed-parquet-crate","🧱️components/reclaimed-parquet-crate",s,pen={50:.0040,100:.0033,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    for i,z in enumerate([-.350,.350]):box("bearer-"+str(i),"bearers",.022,1.222,0,.100,z-.050,z+.050,"burnt-orange-flat","softwood-weathered",1.01)
    for i,z in enumerate([-.350,0,.350]):
        box("pallet-skid-"+str(i),"pallet",.022,1.222,.100,.122,z-.050,z+.050,"burnt-orange-flat","pallet-timber",1.03)
        for j,x in enumerate([.091,.622,1.153]):box("pallet-block-"+str(i)+str(j),"pallet",x-.069,x+.069,.122,.222,z-.050,z+.050,"mustard-flat","pallet-timber",1.04)
    for i,(lo,hi) in enumerate([(-.400,-.255),(-.199,-.103),(-.072,.072),(.103,.199),(.255,.400)]):box("deck-"+str(i),"pallet",.022,1.222,.222,.244,lo,hi,"mustard-flat","pallet-timber",1.05)
    for k,(y,h) in enumerate(levels):
        for i in range(columns):
            a=.0575+i*1.130/columns;b=.0575+(i+1)*1.130/columns-.003
            for j in range(staves):
                lo=-.359+j*.718/staves;hi=-.359+(j+1)*.718/staves-.002
                if k<len(levels)-1 and i not in (0,columns-1) and j not in (0,staves-1):continue
                box("oak-block-"+str(k)+"-"+str(i)+"-"+str(j),"stack",a,b,y+(0.002 if tar else 0),y+h,lo,hi,"burnt-orange-flat" if (k+i+j)%5==0 else "mustard-flat","oak-reclaimed",1.11+k*.001)
        if tar:box("bitumen-course-"+str(k),"stack",.0575,1.187,y,y+.0015,-.359,.359,"brown-black","bitumen",1.10)
    for j,y in enumerate([.244,.387,.530,.674]):
        for i,z in enumerate([-.400,.381]):box("side-slat-"+str(j)+str(i),"crate",.022,1.222,y,y+.100,z,z+.019,"cream","softwood-crate",1.18)
        for i,x in enumerate([.022,1.203]):box("end-slat-"+str(j)+str(i),"crate",x,x+.019,y,y+.100,-.381,.381,"mustard-flat","softwood-crate",1.19)
    for i,z in enumerate([-.422,.400]):
        for j,x in enumerate([.022,.588,1.152]):box("crate-batten-"+str(i)+str(j),"crate",x,x+.070,.244,.774,z,z+.022,"burnt-orange-flat","softwood-crate",1.20)
    rt=math.sqrt(.5)
    for j,(cx,cz,direction) in enumerate(sampleRows):
        dx=direction*rt;dz=rt;w=.034;h=.138
        profile=[(cx+dx*u-dz*v-.078,cz+dz*u+dx*v) for u,v in [(-h,-w),(h,-w),(h,w),(-h,w)]]
        f.board("parquet-sample-"+str(j),"field",profile,.0015,.0235,"mustard-flat" if j%3 else "burnt-orange-flat","oak-reclaimed",1.23)
    for j,z in enumerate([-.250,.150]):
        f.slab("fork-tine-"+str(j),"forks",[(1.372,.028),(2.522,0),(2.522,.462),(2.475,.462),(2.475,.059),(1.389,.062)],z,z+.100,"teal-flat","steel-fork",1.08)
    ch=decisions(("Salvaged oak parquet blocks in a slatted crate with a herringbone sample.","Geborgene Eichenparkettstäbe in einer Lattenkiste mit Fischgrätmuster."),("The bitumen-bed remnants, open timber crate and independent fork tines describe the stored lot.","Bitumenreste, offene Holzkiste und separate Gabelzinken kennzeichnen das Lagerlos."),(f"{len(levels)} stack levels and {len(sampleRows)} sample blocks.",f"{len(levels)} Stapellagen und {len(sampleRows)} Musterstäbe."),("Individual wood pores are omitted.","Einzelne Holzporen entfallen."))
    f.write(ch,ch,{"en":"Crate of reclaimed oak parquet.","de":"Kiste mit wiedergewonnenem Eichenparkett."} if s==50 else None)
if __name__=="__main__":
    sample=[(.202+i*.099,-.198,-1) for i in range(9)]+[(.2515+i*.099,0,1) for i in range(9)]+[(.202+i*.099,.198,-1) for i in range(9)]
    crate(50,[(.244+i*.0235,.0235) for i in range(18)],4,10,sample,True)
    crate(100,[(.244+i*.047,.047) for i in range(9)],4,6,[v for i,v in enumerate(sample) if i%4!=3],True)
    crate(200,[(.244+i*.0846,.0846) for i in range(5)],3,5,[v for i,v in enumerate(sample) if i%2==0],False)
    crate(500,[(.244,.141),(.385,.141),(.526,.141)],2,3,[v for i,v in enumerate(sample) if i%3==0],False)
