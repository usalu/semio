"""💡 Torchiere with a yellowed uplighter bowl, pole dimmer and a taped trailing flex."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-61-study"
def lamp(s,base,bowl,couplers,guards,card):
    f=Fig("used-floor-lamp","🔌️appliances/used-floor-lamp",s,pen={50:.0043,100:.0034,200:.0025,500:.0018}[s])
    f.board("packing-board","cardboard",card,0,.007,"mustard-flat","cardboard",1.01)
    f.turned("weighted-base","lamp",base,"brown-black","steel-black",1.10)
    f.turned("pole","lamp",[(.046,0),(.046,.0125),(1.629,.0125),(1.629,0)],"teal-flat","chrome-steel",1.11)
    for i,y in enumerate(couplers):f.turned("pole-sleeve-"+str(i),"lamp",[(y,0),(y,.015),(y+.018,.015),(y+.018,0)],"mustard-flat","abs-black",1.12)
    f.turned("dimmer-housing","lamp",[(.950,0),(.950,.018),(.958,.022),(1.027,.022),(1.036,.017),(1.036,0)],"burnt-orange-flat","abs-black",1.15)
    f.turned("dimmer-dial","knob",[(0,0),(0,.015),(.018,.015),(.0225,.012),(.0225,0)],"mustard-flat","abs-grey",1.16)
    f.path("dimmer-index","knob",[(.039,1.001,0,.0015),(.039,1.010,.002,.0015)],"brown-black","abs-white",1.17)
    f.turned("metal-reflector","head",[(0,.013),(.025,.018),(.081,.042),(.125,.075),(.138,.082),(.138,.078),(.126,.071),(.081,.039),(.025,.015)],"teal-flat","chrome-steel",1.20)
    f.turned("opal-bowl","bowl",bowl,"cream","glass-yellowed",1.23)
    f.path("halogen-tube","head",[(0,1.719,-.059,.004),(0,1.719,.059,.004)],"mustard-flat","quartz",1.27)
    for i,z in enumerate([-.060,.060]):f.orb("ceramic-holder-"+str(i),"head",(0,1.718,z),(.009,.009,.009),"burnt-orange-flat","steatite",1.26)
    for i,x in enumerate(guards):f.path("wire-guard-"+str(i),"head",[(x,1.734,-.064,.002),(x,1.752,0,.002),(x,1.734,.064,.002)],"teal-flat","chrome-steel",1.28)
    f.path("base-flex","cable",[(-.137,.012,0,.003),(-.352,.009,0,.003),(-.645,.003,0,.003)],"brown-black","pvc-cable",1.06)
    f.path("extension","riser",[(-.645,.003,0,.003),(-.945,.003,0,.003)],"brown-black","pvc-cable",1.06)
    f.path("taped-repair","cable",[(-.335,.009,0,.005),(-.395,.009,0,.005)],"burnt-orange-flat","pvc-tape",1.08)
    f.run("plug-body","plug",[(-.990,.010,.009,.016,5),(-.962,.010,.010,.018,5),(-.946,.007,.006,.007,4)],"teal-flat","pp-white",1.09)
    for view in ["elevation","front"]:
        for shape in f.views[view]:
            if shape["id"]=="opal-bowl":shape["z"]=1.32
    ch=decisions(("Second-hand uplighter on packing card with repaired flex.","Gebrauchter Deckenfluter auf Karton mit repariertem Kabel."),("A shallow opal bowl and conical reflector perch on a three-piece metal pole.","Eine flache Opalschale und ein konischer Reflektor sitzen auf einem dreiteiligen Metallrohr."),(f"{len(guards)} guard wires.",f"{len(guards)} Schutzdrähte."),("Fine glass speckles are omitted.","Feine Glassprenkel entfallen."))
    f.write(ch,ch,{"en":"Used dimmable halogen floor lamp.","de":"Gebrauchter dimmbarer Halogen-Deckenfluter."} if s==50 else None)
if __name__=="__main__":
    lamp(50,[(0,0),(0,.137),(.004,.145),(.019,.142),(.033,.115),(.043,.070),(.048,.025),(.048,0)],[(0,.048),(.013,.072),(.035,.104),(.064,.145),(.087,.172),(.096,.180),(.100,.179),(.098,.175),(.086,.168),(.063,.141),(.034,.100),(.014,.067),(.004,.048)],[.534,1.076],[-.031,0,.031],[(0,-.225),(.438,-.225),(.450,-.216),(.450,.225),(.009,.225),(0,.218)])
    lamp(100,[(0,0),(0,.139),(.005,.145),(.021,.140),(.037,.101),(.048,.026),(.048,0)],[(0,.048),(.018,.080),(.055,.133),(.088,.172),(.097,.180),(.100,.178),(.087,.168),(.054,.128),(.019,.075),(.004,.048)],[.534,1.076],[-.026,.026],[(0,-.225),(.436,-.225),(.450,-.214),(.450,.225),(0,.225)])
    lamp(200,[(0,0),(0,.140),(.009,.145),(.029,.125),(.048,.027),(.048,0)],[(0,.049),(.030,.096),(.071,.151),(.097,.180),(.100,.177),(.069,.145),(.031,.091),(.004,.049)],[.534,1.076],[0],[(0,-.225),(.434,-.225),(.450,-.212),(.450,.225),(0,.225)])
    lamp(500,[(0,0),(0,.141),(.015,.145),(.047,.031),(.047,0)],[(0,.050),(.043,.115),(.097,.180),(.100,.176),(.041,.107),(.005,.050)],[1.076],[],[(0,-.225),(.450,-.225),(.450,.225),(0,.225)])
