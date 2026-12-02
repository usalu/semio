"""🌲 Dawn redwood with a fluted copper bole and ten feathery branch whorls."""
from math import cos,sin,pi
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-18-study"
SLUG="dawn-redwood"
WHORLS=[(1,2.2,4.40,.07,2.12),(2,4.75,4.10,.77,2.01),(3,7.3,3.83,.08,1.96),(4,9.85,3.49,.73,1.87),
        (5,12.4,3.13,.14,1.83),(6,14.95,2.82,.67,1.71),(7,17.5,2.39,.12,1.70),(8,20.05,2.01,.76,1.58),
        (9,22.6,1.54,.06,1.49),(10,25.15,1.15,.74,1.48)]


def spire(s,bark,feathers):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.18,100:.14,200:.1,500:.065}[s])
    f.stack("fluted-root","root-plate" if s<500 else "trunk-1",[(0,0,.79,.69,3),(.25,.02,.69,.63,3),(.88,.02,.49,.45,3)],"burnt-orange-flat","metasequoia-bark",1)
    for k,y0,y1,r0,r1 in [(1,.48,7.06,.53,.382),(2,6.94,13.07,.385,.289),(3,12.93,19.06,.29,.198),(4,18.95,25.09,.20,.10)]:
        f.stack("bole-"+str(k),"trunk-"+str(k),[(y0,.014,r0,r0*.91,3),(y1,.012,r1,r1*.92,3)],"burnt-orange-flat","metasequoia-bark",1.3)
    for i,angle in enumerate(bark):
        dx=cos(angle);dz=sin(angle)
        f.path("bark-flute-"+str(i),"trunk-1",[(dx*.63,.085,dz*.59,.087),(dx*.46,.91,dz*.43,.065),(dx*.37,3.6,dz*.34,.043),(dx*.35,5.75,dz*.32,.019)],"brown-black","metasequoia-bark",1.4,slender=True)
    for tier,y,radius,phase,rise in WHORLS:
        if s==500:
            trunk="trunk-"+str(1 if tier<3 else 2 if tier<6 else 3 if tier<8 else 4)
            f.stack("feather-tier-"+str(tier),trunk,[(y+.09,.12,radius*.79,radius*.82,3),(y+.52,.16,radius,radius*.995,3),(y+rise,.08,radius*.58,radius*.57,3),(y+rise+.64,.04,radius*.24,radius*.23,2)],"mustard-flat" if tier%3==0 else "teal-flat","metasequoia-foliage-shade",2+tier*.08)
            continue
        for arm in range(4):
            a=phase+arm*pi/2;dx=cos(a);dz=sin(a);bone=f"branch-{tier}-{arm+1}"
            endx=.13+dx*radius*.78;endz=dz*radius*.78
            f.path(f"twig-{tier}-{arm}",bone,[(0,y,0,.13),(endx*.55,y+.31,endz*.55,.08),(endx,y+.69,endz,.033)],"brown-black","metasequoia-wood",1.5,slender=True)
            x=.15+dx*radius*.50;z=dz*radius*.50
            f.stack(f"needle-spray-{tier}-{arm}",bone,[(y+.06,x,radius*.28,radius*.29,2),(y+.57,x,radius*.51,radius*.51,3),(y+rise*.66,x-dx*.12*radius,radius*.47,radius*.46,3),(y+rise+.45,x-dx*.25*radius,radius*.17,radius*.19,2)],"teal-flat" if (tier+arm)%4 else "mustard-flat","metasequoia-foliage-shade",2+tier*.08,zc=z)
            if tier in feathers and arm%2==0:
                f.orb(f"needle-light-{tier}-{arm}",bone,(x-dx*.09*radius,y+rise*.7,z+dz*.07*radius),(radius*.33,rise*.52,radius*.32),"mustard-flat","metasequoia-foliage-sun",2.05+tier*.08,steps=8)
    f.stack("apical-spray","trunk-4" if s==500 else "top-spray",[(25.99,.01,.98,.91,3),(26.87,.01,.92,.84,3),(28.13,.03,.62,.56,3),(29.3,.01,.29,.26,2),(30,0,.036,.033,2)],"teal-flat","metasequoia-foliage-sun",3.1)
    ch=decisions(("Dawn redwood with a copper-fluted bole and feathery tapering spire.","Urweltmammutbaum mit kupferfarben geripptem Stamm und fein zulaufender Krone."),("Ten branch whorls step up the straight trunk below the fine leader.","Zehn Astquirle steigen am geraden Stamm bis zur feinen Spitze auf."),(f"{len(bark)} bark flutes and {len(feathers)} highlighted whorls remain.",f"{len(bark)} Stammrippen und {len(feathers)} belichtete Quirle bleiben sichtbar."),("Separate needles and pollen cones are omitted.","Einzelne Nadeln und Pollenzapfen entfallen."))
    f.write(ch,ch,{"en":"Metasequoia as a copper stem beneath a tiered petrol spire.","de":"Metasequoia mit Kupferstamm unter einer gestuften petrolfarbenen Spitze."} if s==50 else None)


if __name__=="__main__":
    spire(50,[.17,1.12,2.18,3.23,4.24,5.42],list(range(1,11)))
    spire(100,[.24,1.89,3.32,5.02],[1,2,4,6,8,10])
    spire(200,[.68,3.75],[2,5,8])
    spire(500,[],[])
