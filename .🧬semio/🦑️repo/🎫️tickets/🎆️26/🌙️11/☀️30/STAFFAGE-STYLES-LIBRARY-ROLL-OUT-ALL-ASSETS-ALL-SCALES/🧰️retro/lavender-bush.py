"""🪻 Narrow-leaved lavender cushions with stepped flowering spikelets."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-22-study"
SLUG="lavender-bush"
LOBES=[("front",.192,.18,.012,.201,.154),("back",-.196,.176,-.018,.199,.158),("left",-.016,.188,.186,.166,.193),("right",.014,.18,-.186,.163,.191),("centre",.006,.251,.008,.208,.204)]


def lavandin(s,stalks,whorls):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.014,100:.011,200:.008,500:.006}[s])
    f.stack("woody-foot","stem-centre" if s==500 else "root-crown",[(0,-.015,.082,.062,3),(.039,-.012,.067,.053,3),(.115,0,.043,.039,3)],"brown-black","lavender-bark",1)
    for i,(tag,x,y,z,rx,rz) in enumerate(LOBES):
        b="cushion-centre" if s==500 else "cushion-"+tag;sb="spikes-"+tag
        f.orb("silver-cushion-"+tag,b,(x,y,z),(rx,.109,rz),"teal-flat" if i%2==0 else "mustard-flat","lavender-leaf",2+i*.05,steps=12 if s<=100 else 8)
        f.path("cushion-stalk-"+tag,"stem-centre" if s>=200 else "stem-"+tag,[(0,.063,0,.017),(x*.59,.12,z*.59,.013),(x,y,z,.009)],"burnt-orange-flat","lavender-wood",1.3,slender=True)
        for j,(u,v,dh) in enumerate(stalks):
            px=x+u*rx;pz=z+v*rz;h=(.595 if tag=="centre" else .527)+dh
            f.path(f"spike-stalk-{i}-{j}",sb,[(x+.53*u*rx,y+.035,z+.53*v*rz,.0047),(px,h-.11,pz,.0042)],"mustard-flat","lavender-wood",2.4,slender=True)
            profile=[(h-.124,px,.005,.006,3),(h-.101,px,.014,.014,3)]
            for delta in whorls:
                profile.extend([(h+delta-.009,px,.016,.015,3),(h+delta,px,.011,.010,3)])
            profile.extend([(h-.017,px,.012,.011,3),(h,px+.002,.003,.003,2)])
            f.stack(f"flower-spike-{i}-{j}",sb,profile,"burnt-orange-flat" if j%2==0 else "cream","lavender-flower",2.51+j*.036,zc=pz)
    ch=decisions(("Five lavender cushions carry short stalked flower spikes.","Fünf Lavendelpolster tragen kurz gestielte Blütenähren."),("The central spikes rise above the four low banks.","Die mittleren Ähren ragen über die vier flachen Polster hinaus."),(f"{len(stalks)} stalks per cushion and {len(whorls)} visible whorl steps.",f"{len(stalks)} Stiele je Polster und {len(whorls)} sichtbare Wirtelstufen."),("Individual corollas are omitted.","Einzelne Blütenkronen entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Lavender with stepped rust and cream flower spikes.","de":"Lavendel mit gestuften rostfarbenen und cremefarbenen Blütenähren."} if s==50 else None)


if __name__=="__main__":
    lavandin(50,[(-.61,.14,-.045),(-.21,-.37,-.017),(.11,.48,.002),(.51,-.08,-.033)],[ -.080,-.057,-.034])
    lavandin(100,[(-.56,.14,-.032),(.06,-.31,.003),(.48,.30,-.024)],[-.075,-.042])
    lavandin(200,[(-.34,.12,-.029),(.28,-.17,.003)],[-.058])
    lavandin(500,[(.03,.02,.004)],[])
