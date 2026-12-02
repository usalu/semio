"""🚧 Telescoping street bollard with an amber head and buried hydraulic chamber."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-42-study"

def post(s,studs,rings,access):
    f=Fig("retractable-bollard","🪑️objects/retractable-bollard",s,pen={50:.026,100:.019,200:.014,500:.010}[s])
    f.turned("buried-sleeve","sleeve",[(0,0),(0,.148),(.009,.150),(1.239,.150),(1.240,.139),(.014,.139),(.014,0)],"teal-flat","steel-sleeve",2.01)
    f.turned("lower-cylinder","hydraulic",[(.018,0),(.018,.035),(.030,.042),(.050,.035),(.931,.035),(.951,.042),(.957,0)],"burnt-orange-flat","steel-hyd",2.04)
    f.turned("piston-rod","hydraulic",[(.254,0),(.254,.018),(1.020,.018),(1.025,.014),(1.025,0)],"cream","steel-hyd",2.08)
    f.turned("moving-steel-post","shaft",[(0,0),(0,.110),(.013,.109),(.014,.100),(1.015,.100),(1.025,.095),(1.025,.089),(.022,.089),(.022,0)],"mustard-flat","steel-grey",2.11)
    f.turned("reflective-band","shaft",[(.910,.098),(.910,.1005),(1.020,.1005),(1.020,.098)],"cream","retro-film",2.16)
    f.turned("amber-lens","shaft",[(1.020,0),(1.020,.099),(1.024,.100),(1.079,.100),(1.081,.095),(1.081,0)],"burnt-orange-flat","pc-amber",2.18)
    f.turned("head-crown","shaft",[(1.080,0),(1.080,.100),(1.141,.100),(1.150,.092),(1.150,0)],"mustard-flat","steel-grey",2.19)
    for k,y in enumerate(rings):
        f.turned("lens-rib-"+str(k),"shaft",[(y,.099),(y,.1005),(y+.004,.1005),(y+.004,.099)],"mustard-flat","pc-amber",2.21)
    f.turned("street-collar","sleeve",[(1.233,.102),(1.233,.186),(1.242,.199),(1.251,.200),(1.258,.190),(1.258,.105),(1.250,.102)],"brown-black","cast-iron-frame",2.22)
    for i,(x,z) in enumerate(studs):
        f.stack("street-bolt-"+str(i),"sleeve",[(.008,x,.008,.008,3),(.019,x,.009,.009,3),(.023,x,.006,.006,3)],"cream","steel-grey",2.25,zc=z)
    f.slab("service-pump-unit","sleeve",[(.180,-.945),(.186,-.950),(.344,-.950),(.350,-.940),(.350,-.565),(.180,-.565)],.022,.190,"burnt-orange-flat","steel-hyd",2.06)
    f.slab("pump-unit-lid","sleeve",[(.170,-.565),(.360,-.565),(.360,-.553),(.356,-.550),(.174,-.550),(.170,-.553)],.012,.200,"mustard-flat","steel-hyd",2.13)
    f.path("pressure-hose","sleeve",[(.041,-1.212,0,.008),(.111,-1.210,.034,.008),(.203,-1.155,.079,.008),(.264,-1.063,.104,.008),(.265,-.948,.107,.008)],"brown-black","steel-hyd",2.12,slender=True)
    if access:
        f.path("feed-cable","sleeve",[(.300,-.551,.106,.006),(.300,-.492,.106,.006),(.285,-.459,.106,.006),(.242,-.441,.106,.006)],"teal-flat","steel-sleeve",2.13,slender=True)
    ch=decisions(("Retractable street bollard with a reflective band and amber head.","Versenkbarer Straßenpoller mit Reflexband und bernsteinfarbenem Kopf."),("The moving post rises inside its fixed street collar; the pump unit sits to one side below ground.","Der bewegliche Pfosten steigt im festen Straßenkragen; die Pumpe sitzt seitlich unter der Erde."),(f"{len(studs)} visible collar bolts.",f"{len(studs)} sichtbare Kragenschrauben."),("Fine machining grooves are omitted.","Feine Bearbeitungsrillen entfallen."))
    f.write(ch,ch,{"en":"Retractable bollard with an amber lens and underground pump.","de":"Versenkbarer Poller mit bernsteinfarbener Linse und Unterflurpumpe."} if s==50 else None)

if __name__=="__main__":
    post(50,[(.165,0),(-.165,0),(0,.165),(0,-.165)],[1.032,1.052,1.069],True)
    post(100,[(.165,0),(-.165,0),(0,.165),(0,-.165)],[1.041,1.065],True)
    post(200,[(.165,0),(-.165,0)],[1.048],False)
    post(500,[],[],False)
