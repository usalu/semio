"""🟢 Clipped box globe with a low crescent shadow and paired foliage stamps."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-17-study"
SLUG="boxwood-ball"
STAMPS=[(-.25,.57,-.225),(-.13,.661,-.208),(.03,.708,-.188),(.16,.625,-.245),(.28,.533,-.225),
        (-.215,.692,.087),(-.057,.758,.095),(.13,.73,.079),(.241,.642,.128),(.011,.651,.248)]


def clip(s,latitudes,marks,twigs):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.065}[s])
    if s!=500:
        f.stack("mulch","root-plate",[(0,0,.276,.261,3),(.019,.004,.258,.244,3)],"burnt-orange-flat","bark-mulch",1)
    f.stack("stool","stem",[(0,0,.065,.061,3),(.047,.003,.05,.043,3),(.129,.007,.031,.028,3)],"brown-black","box-bark",1.3)
    for i,(x,z) in enumerate(twigs):
        f.path("clipping-stem-"+str(i),"stem",[(.006,.049,0,.016),(x*.55,.107,z*.55,.013),(x,.181,z,.009)],"burnt-orange-flat","box-wood",1.4,slender=True)
    f.stack("sheared-globe","crown",[(y,.002,r,.991*r,2) for y,r in latitudes],"teal-flat","box-leaf",2)
    if s<=200:
        f.stack("sunward-cap","crown",[(.501,-.088,.243,.249,2),(.611,-.075,.239,.237,2),(.705,-.06,.185,.19,2),(.766,-.031,.109,.115,2),(.79,-.014,.042,.054,2)],"mustard-flat","box-leaf",2.2,zc=.095)
    for i in marks:
        x,y,z=STAMPS[i]
        f.orb("leaf-a-"+str(i),"crown",(x,y,z),(.032,.023,.026),"mustard-flat","box-leaf",2.4,steps=6)
        f.orb("leaf-b-"+str(i),"crown",(x+.035,y+.018,z+.008),(.023,.018,.021),"mustard-flat","box-leaf",2.4,steps=6)
    ch=decisions(("Clipped globe of boxwood on a short, dark woody stool.","Geschnittene Buchskugel über einem kurzen dunklen Stammfuss."),("The flat lower clipping and generous equator retain a garden topiary profile.","Flacher Unterschnitt und breiter Äquator bewahren das Formschnittprofil."),(f"{len(latitudes)} silhouette levels and {len(marks)} pairs of leaves remain.",f"{len(latitudes)} Umrissebenen und {len(marks)} Blattpaare bleiben sichtbar."),("Individual clipping scars and fine twigs are omitted.","Einzelne Schnittstellen und feine Zweige entfallen."))
    f.write(ch,ch,{"en":"Two-colour topiary globe with paired leaf prints.","de":"Zweifarbige Formschnittkugel mit paarigen Blattdrucken."} if s==50 else None)


if __name__=="__main__":
    clip(50,[(.079,.104),(.11,.191),(.18,.281),(.285,.361),(.392,.397),(.47,.401),(.565,.38),(.658,.324),(.736,.235),(.788,.117),(.801,.039)],list(range(10)),[(-.12,.06),(.11,.07),(.06,-.12),(-.08,-.09)])
    clip(100,[(.08,.108),(.132,.223),(.237,.337),(.363,.392),(.464,.402),(.587,.372),(.683,.303),(.763,.196),(.802,.042)],[0,2,4,5,7,9],[(-.12,.06),(.11,.07),(.06,-.12)])
    clip(200,[(.081,.11),(.173,.281),(.313,.378),(.461,.402),(.598,.369),(.741,.226),(.802,.043)],[2,5,8],[(-.09,.06)])
    clip(500,[(.081,.111),(.183,.29),(.407,.404),(.585,.375),(.722,.254),(.802,.047)],[],[])
