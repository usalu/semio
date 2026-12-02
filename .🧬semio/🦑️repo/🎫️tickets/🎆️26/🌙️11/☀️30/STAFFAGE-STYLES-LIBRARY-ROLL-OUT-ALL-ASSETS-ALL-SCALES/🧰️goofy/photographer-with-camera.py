"""🎨 A red-capped press photographer sights through a chunky blue-glass zoom."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/photographer-with-camera", scale, pen=.04 if scale == 500 else None)
    index = (50, 100, 200, 500).index(scale)
    def pick(*values):
        return values[index]
    bead, ring, local, hose = k.bead, k.egg, k.own_bead, k.noodle
    for side,sign in (("l",1),("r",-1)):
        hose("thigh-"+side,"thigh-"+side,"ink","cotton-clothing",0,.411,pick(.035,.037,.043,.051))
        hose("calf-"+side,"shank-"+side,"ink","cotton-clothing",0,.43,pick(.03,.033,.039,.045))
        hose("arm-"+side,"upper-arm-"+side,"ink","softshell",0,.325,pick(.03,.033,.039,.046))
        hose("forearm-"+side,"forearm-"+side,"ink","softshell",0,.254,pick(.026,.029,.035,.041))
        local("boot-"+side,"foot-"+side,"shade","leather-shoe",(.004,-.012,0),(.108,.071,.074))
        local("toe-"+side,"toe-"+side,"shade","leather-shoe",(.024,.052,0),(.103,.052,.082))
        local("palm-"+side,"hand-"+side,"cream","skin",(.062,.001,0),(.078,.055,.047))
        if scale<=100:
            k.own_rope("thumb-"+side,"hand-"+side,"cream","skin",(.028,.039,0),(.069,.089,0),.026)
            local("cuff-"+side,"forearm-"+side,"grass","softshell",(.228,0,0),(.035,.046,.048))
        if scale==50:
            for digit,zp in (("index",.035),("middle",0),("little",-.035)):
                k.own_rope(digit+"-"+side,"hand-"+side,"cream","skin",(.086,-.005,zp),(.147,.016,zp),.02)
        if scale<=200:
            local("eye-"+side,"head","ink","skin",(.052,-.15,.067*sign),(.031,.018,.024))
    local("slacks","pelvis","sky","cotton-clothing",(-.041,.013,0),(.169,.146,.174))
    local("jacket","torso","grass","softshell",(.209,.005,0),(.26,.153,.178))
    local("face","head","cream","skin",(.026,.004,0),(.195,.17,.184))
    local("nose","head","cherry","skin",(.008,-.166,0),(.046,.051,.056))
    local("cap","head","cherry","cap-fabric",(.171,.014,0),(.085,.163,.189))
    local("backward-bill","head","cherry","cap-fabric",(.143,.132,0),(.026,.13,.14))
    camera="camera"
    rows=pick([(-.047,.001,.039,.062),(-.039,0,.056,.082),(-.021,-.002,.063,.091),(.015,-.004,.063,.09),(.042,-.002,.056,.08),(.049,0,.043,.065)],[(-.048,0,.043,.064),(-.031,0,.06,.085),(.023,-.003,.062,.088),(.051,0,.044,.067)],[(-.052,0,.046,.071),(-.025,0,.068,.093),(.039,0,.066,.089),(.055,0,.048,.069)],[(-.055,0,.05,.077),(-.013,0,.074,.099),(.055,0,.055,.077)])
    k.own("camera-body",camera,"shade","camera-body",rows,exponent=2.8)
    local("zoom",camera,"ink","camera-body",(.088,.001,0),(.087,.054,.058))
    local("glass",camera,"sky","camera-body",(.166,.001,0),(.019,.044,.047))
    local("viewfinder",camera,"shade","camera-body",(-.019,.063,-.012),(.048,.033,.047))
    if scale<=200:
        local("press-pass","torso","cream","softshell",(.193,-.144,.032),(.061,.019,.043))
    if scale<=100:
        for i,zp in enumerate((-.07,.087)):
            k.own_rope("lanyard-"+str(i),"torso","shade","softshell",(.415,-.086,zp),(.243,-.14,.033),.012)
        local("zoom-ring",camera,"shade","camera-body",(.117,0,0),(.023,.059,.063))
        local("trigger",camera,"cherry","camera-body",(.009,.058,-.064),(.019,.018,.018))
    if scale==50:
        local("hot-shoe",camera,"cream","camera-body",(-.016,.087,-.012),(.021,.014,.026))
        local("pass-photo","torso","sky","softshell",(.206,-.162,.032),(.022,.008,.021))
    k.carried()
    k.finish()
    story = text("A red-capped press photographer sights through a chunky blue-glass zoom.","Ein Pressefotograf mit roter Mütze blickt durch ein kräftiges Zoomobjektiv mit blauem Glas.")
    decisions = dict(essence=story, proportions=text("The backward cap bill balances the forward camera barrel.","Der nach hinten gedrehte Mützenschirm balanciert das vorgestreckte Objektiv."), simplified=pick(text("Press pass, shutter button, zoom ring, hot shoe and gloved fingers.","Presseausweis, Auslöser, Zoomring, Blitzschuh und behandschuhte Finger."),text("Separate zoom ring and red shutter button.","Getrennter Zoomring und roter Auslöser."),text("Pass, eye marks and blue lens glass.","Ausweis, Augenpunkte und blaues Objektivglas."),text("Backwards bill, camera lump and bright lens.","Rückwärtiger Schirm, Kamerakörper und helle Linse.")), omitted=text("Fabric grain and stitching.", "Gewebestruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
