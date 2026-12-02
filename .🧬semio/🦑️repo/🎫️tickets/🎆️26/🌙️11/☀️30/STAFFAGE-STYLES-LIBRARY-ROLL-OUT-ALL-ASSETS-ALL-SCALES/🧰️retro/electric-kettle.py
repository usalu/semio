"""🫖 Brushed steel jug kettle with a corded base, triangular pouring lip and loop handle."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-56-study"
def jug(s,shell,handle,levels):
    f=Fig("electric-kettle","🔌️appliances/electric-kettle",s,pen={50:.0025,100:.0017,200:.0012,500:.0009}[s])
    f.stack("power-base","base",[(0,0,.080,.080,2),(.003,0,.090,.0895,2),(.021,0,.089,.088,2),(.030,0,.078,.077,2)],"brown-black","pp-plastic",1.01)
    f.path("base-flex","base",[(.079,.016,0,.004),(.098,.014,0,.004),(.108,.004,0,.0036),(.121 if s==500 else .1305,.004,0,.0036)],"brown-black","pp-plastic",1.02)
    f.stack("skirt","body",[(.029,0,.065,.064,2),(.033,0,.073,.072,2),(.044,0,.074,.073,2)],"burnt-orange-flat","pp-plastic",1.07)
    f.stack("steel-jug","body",shell,"mustard-flat","stainless",1.09)
    f.run("pouring-lip","body",[(-.109 if s==500 else -.0968,.208 if s==500 else .205,.002,.025,4),(-.088,.198,.007,.034,4),(-.067,.181,.019,.032,4),(-.042,.173,.020,.023,4)],"mustard-flat","stainless",1.11)
    f.path("insulated-handle","handle",handle,"teal-flat","pp-plastic",1.13)
    for side,sg in [("near",-1),("far",1)]:
        f.orb("gauge-"+side,"body",(.002,.124,sg*.069),(.011,.051,.003),"teal-flat","pp-plastic",1.14)
        for i,y in enumerate(levels):
            f.path("level-"+side+str(i),"body",[(-.003,y,sg*.072,.0009),(.006,y,sg*.072,.0009)],"cream","pp-plastic",1.16)
    f.stack("lid","lid",[(.197,0,.066,.065,2),(.207,0,.064,.063,2),(.215,0,.045,.045,2),(.219,0,.016,.016,2)],"burnt-orange-flat","pp-plastic",1.14)
    f.orb("release","handle",(.076,.223 if s==500 else .215,0),(.013,.008,.010),"mustard-flat","pp-plastic",1.19)
    if s!=500:f.path("rocker","switch",[(.124,.097,0,.006),(.127,.079,0,.006)],"burnt-orange-flat","pp-plastic",1.21)
    f.stack("water-fill","water",[(.042,0,.059,.059,2),(.066,0,.067,.067,2),(.0995,0,.071,.071,2)],"teal-flat","water",1.06)
    ch=decisions(("Steel jug kettle with a black power base and a triangular pouring lip.","Stahl-Wasserkocher mit schwarzem Sockel und dreieckigem Ausguss."),("The teal loop handle stands clear of the body and carries the rocker near its heel.","Der türkise Bügelgriff steht frei neben dem Kessel und trägt unten die Schaltwippe."),(f"{len(levels)} gauge graduations.",f"{len(levels)} Skalenstriche je Füllstandsanzeige."),("Fine brushing on the stainless shell is omitted.","Feine Bürstspuren der Stahlwand entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Stainless jug kettle.","de":"Wasserkocher aus Edelstahl."} if s==50 else None)
if __name__=="__main__":
    jug(50,[(.0385,0,.068,.067,2),(.050,0,.073,.072,2),(.090,0,.0747,.073,2),(.154,0,.0735,.072,2),(.189,0,.069,.067,2),(.205,0,.064,.063,2)],[(.071,.048,0,.009),(.094,.054,0,.010),(.118,.086,0,.012),(.119,.163,0,.012),(.109,.192,0,.013),(.087,.209,0,.011),(.071,.207,0,.010)],[.087,.105,.123,.141,.159])
    jug(100,[(.0385,0,.068,.067,2),(.057,0,.074,.072,2),(.112,0,.0747,.073,2),(.174,0,.071,.070,2),(.205,0,.064,.063,2)],[(.071,.048,0,.010),(.098,.059,0,.010),(.118,.089,0,.012),(.119,.163,0,.012),(.106,.195,0,.013),(.082,.209,0,.010),(.071,.207,0,.010)],[.094,.122,.151])
    jug(200,[(.0385,0,.068,.067,2),(.069,0,.0747,.073,2),(.155,0,.073,.072,2),(.205,0,.064,.063,2)],[(.071,.048,0,.010),(.101,.064,0,.011),(.119,.103,0,.012),(.118,.166,0,.012),(.103,.198,0,.012),(.073,.209,0,.010)],[.11,.145])
    jug(500,[(.0385,0,.068,.067,2),(.086,0,.0747,.073,2),(.155,0,.073,.072,2),(.205,0,.064,.063,2)],[(.071,.049,0,.010),(.105,.068,0,.011),(.110,.112,0,.012),(.109,.169,0,.012),(.101,.198,0,.012),(.073,.209,0,.010)],[])
