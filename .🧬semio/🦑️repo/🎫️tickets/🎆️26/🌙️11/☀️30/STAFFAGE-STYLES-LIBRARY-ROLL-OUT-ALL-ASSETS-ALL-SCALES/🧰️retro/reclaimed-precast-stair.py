"""🪜 Nine-riser salvaged flight stored on its flat waist, with worn terrazzo noses and cut steel."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-67-study"
def stair(s,chip,worn,studZ,fixings):
    f=Fig("reclaimed-precast-stair","🧱️components/reclaimed-precast-stair",s,pen={50:.0040,100:.0033,200:.0025,500:.0018}[s])
    for name,x in [("lower",.21864),("upper",2.47736)]:
        f.slab("bearer-"+name,"bearer-"+name,[(x-.060,0),(x+.060,0),(x+.060,.120),(x-.060,.120)],-.700,.700,"mustard-flat","softwood",1.08)
    peaks=[(-.128+.3302*i,.4025+.0001*i) for i in range(10)]
    profile=[(-.158,.315),(-.092,.236),(-.126,.180),(-.020,.120),(2.878,.120),(2.966,.190),(3.073,.250)]
    for i,(x,y) in reversed(list(enumerate(peaks))):
        profile.extend([(x+.228,y-.141),(x,y)])
    f.slab("stair-waist","flight",profile,-.550,.550,"cream","reinforced-concrete",1.15)
    for i,(x,y) in enumerate(peaks):
        for j,(zl,zr) in enumerate([(-.550,-.300),(-.300,.300),(.300,.550)]):
            peel=chip if i==3 and j==0 else .004
            dip=worn if j==1 else 0
            f.slab("terrazzo-"+str(i)+"-"+str(j),"flight",[(x,y),(x+.228,y-.141),(x+.245,y-.128),(x+.008+peel,y+.021-dip),(x-.002+peel,y+.021-dip)],zl,zr,"mustard-flat" if j!=1 else "cream","terrazzo",1.19+i*.0001)
    for k,z in enumerate(studZ):f.path("lower-bent-bar-"+str(k),"flight",[(-.119,.354,z,.005),(-.159,.363,z,.005),(-.203,.355,z,.005)],"brown-black","steel",1.19)
    for j,x in enumerate(fixings):
        for k,z in enumerate([-.350,.350]):f.orb("lifting-socket-"+str(j)+str(k),"flight",(x,.356,z),(.018,.007,.020),"teal-flat","steel",1.21)
    f.slab("lower-mortar","flight",[(-.111,.177),(-.081,.167),(-.046,.179),(-.040,.202),(-.084,.205)],-.338,.159,"burnt-orange-flat","cement-mortar",1.17)
    f.slab("upper-mortar","flight",[(2.957,.188),(2.985,.177),(3.026,.200),(3.031,.228),(2.980,.218)],-.380,.270,"burnt-orange-flat","cement-mortar",1.17)
    ch=decisions(("Salvaged terrazzo-faced concrete stair flight stored on its waist.","Geborgener Betonfertigtreppenlauf mit Terrazzobelag, auf der Laufplattenunterseite gelagert."),("Lower bar stubs and the spalled third nosing identify the dismantled flight.","Abgetrennte Bewehrungsstäbe und die abgeplatzte dritte Stufennase kennzeichnen den ausgebauten Lauf."),(f"{len(studZ)} bent bar stubs.",f"{len(studZ)} verbogene Stabenden."),("Individual terrazzo chips are omitted.","Einzelne Terrazzokörner entfallen."))
    f.write(ch,ch,{"en":"Reclaimed precast stair flight.","de":"Wiedergewonnener Fertigteiltreppenlauf."} if s==50 else None)
if __name__=="__main__":
    stair(50,.028,.007,[-.400,-.136,.136,.400],[.650,2.305])
    stair(100,.032,.006,[-.400,-.136,.136,.400],[.650,2.305])
    stair(200,.038,.004,[-.395,.395],[.652,2.302])
    stair(500,.045,.002,[-.392,.392],[])
