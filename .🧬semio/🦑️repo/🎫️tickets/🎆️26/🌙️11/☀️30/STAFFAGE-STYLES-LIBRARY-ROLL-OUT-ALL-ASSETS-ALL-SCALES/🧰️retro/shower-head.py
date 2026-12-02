"""🚿 Hand shower on a chrome riser with an adjustable cradle and low hanging hose bight."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-58-study"
def handset(s,hose,nozzles,head):
    f=Fig("shower-head","🔌️appliances/shower-head",s,pen={50:.004,100:.003,200:.002,500:.0015}[s])
    f.path("riser","rail",[(.060,.110,0,.011),(.060,.780,0,.011)],"mustard-flat","chrome",1.08)
    for k,y in [("low",.102),("high",.788)]:
        f.run("wall-disc-"+k,"rail",[(0,y,.022,.022,2),(.010,y,.022,.022,2)],"cream","chrome",1.10)
        f.path("rail-standoff-"+k,"rail",[(.008,y,0,.009),(.060,y,0,.009)],"mustard-flat","chrome",1.09)
        f.orb("rail-cap-"+k,"rail",(.060,y,0),(.014,.019,.014),"teal-flat","abs-chrome",1.12)
    f.run("wall-elbow","elbow",[(0,.040,.026,.026,2),(.013,.040,.024,.024,2),(.046,.040,.016,.018,2)],"mustard-flat","chrome",1.13,zc=-.10)
    f.run("mixer-lever","lever",[(.041,.040,.007,.004,5),(.089,.040,.007,.004,5)],"teal-flat","abs-chrome",1.16,zc=-.132)
    f.path("feed-hose","elbow",hose,"brown-black","epdm-hose",1.05)
    f.path("rising-hose","hose",[(.080,-.217,-.018,.0065),(.084,-.110,-.010,.0065),(.088,.084,-.005,.0065),(.091,.339,-.002,.0065),(.094,.585,0,.0065)],"brown-black","epdm-hose",1.05)
    f.path("cradle","holder",[(.056,.620,0,.018),(.081,.620,0,.014),(.109,.620,0,.018)],"burnt-orange-flat","abs-chrome",1.17)
    f.orb("thumbwheel","holder",(.060,.620,.025),(.013,.013,.009),"teal-flat","abs-chrome",1.19)
    f.path("shower-grip","shower",[(.094,.585,0,.008),(.102,.609,0,.012),(.119,.649,0,.0145),(.144,.730,0,.014),(.156,.752,0,.011)],"mustard-flat","abs-chrome",1.20)
    f.path("crook","shower",[(.149,.734,0,.012),(.155,.761,0,.014),(.166,.779,0,.016),(.184,.791,0,.019)],"mustard-flat","abs-chrome",1.21)
    f.limb("spray-head","head",head,"teal-flat","abs-chrome",1.23)
    f.limb("spray-face","head",[(.009,0,.045,.045,2),(.013,0,.044,.044,2)],"cream","rubber-nozzle",1.25)
    for j in range(nozzles):
        a=math.tau*j/nozzles;v=.031*math.cos(a);w=.031*math.sin(a)
        f.limb("jet-"+str(j),"head",[(.013,v,.0022,.0022,2,w),(.014,v,.0022,.0022,2,w)],"brown-black","rubber-nozzle",1.27)
    ch=decisions(("Hand shower on a riser rail with a flexible hanging hose.","Handbrause an einer Steigschiene mit frei hängendem Schlauch."),("The turquoise handset face turns with its head above the orange sliding cradle.","Der türkise Brausenkopf dreht sich über dem orangen Schieber."),(f"{nozzles} nozzle marks.",f"{nozzles} Düsenmarken."),("The hose braid is omitted.","Das Schlauchgeflecht entfällt."))
    f.write(ch if s!=500 else None,ch,{"en":"Hand shower and riser rail.","de":"Handbrause mit Steigschiene."} if s==50 else None)
if __name__=="__main__":
    handset(50,[(.040,.021,-.100,.0065),(.040,-.060,-.100,.0065),(.042,-.169,-.095,.0065),(.049,-.250,-.080,.0065),(.060,-.281,-.059,.0065),(.067,-.290,-.044,.0065),(.075,-.271,-.029,.0065),(.080,-.217,-.018,.0065)],12,[(-.013,0,.016,.016,2),(-.009,0,.038,.038,2),(.001,0,.055,.055,2),(.009,0,.049,.049,2)])
    handset(100,[(.040,.021,-.100,.0065),(.041,-.115,-.098,.0065),(.046,-.216,-.089,.0065),(.056,-.275,-.066,.0065),(.067,-.290,-.044,.0065),(.077,-.257,-.025,.0065),(.080,-.217,-.018,.0065)],8,[(-.013,0,.016,.016,2),(-.008,0,.041,.041,2),(.001,0,.055,.055,2),(.009,0,.049,.049,2)])
    handset(200,[(.040,.021,-.100,.0065),(.042,-.142,-.096,.0065),(.048,-.238,-.084,.0065),(.066,-.290,-.046,.0065),(.077,-.256,-.026,.0065),(.080,-.217,-.018,.0065)],5,[(-.013,0,.017,.017,2),(.001,0,.055,.055,2),(.009,0,.049,.049,2)])
    handset(500,[(.040,.021,-.100,.0065),(.043,-.169,-.094,.0065),(.050,-.249,-.078,.0065),(.066,-.290,-.046,.0065),(.080,-.217,-.018,.0065)],0,[(-.013,0,.018,.018,2),(.001,0,.055,.055,2),(.009,0,.049,.049,2)])
