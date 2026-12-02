"""🪑 Author the moving 1:50 Goofy city car lids and café chair plan."""
import json
from pathlib import Path
from board import bulb,dump

catalog=Path("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog")

def shape(name,bone,swatch,sections,role="body"):
    return dict(id=name,bone=bone,role=role,z=0,filled=True,tone={"cherry":.45,"sky":.7,"sunflower":.85,"shade":.4}[swatch],swatch=swatch,kind="loft",sections=sections)

def numbered(shapes):
    for i,part in enumerate(shapes,1):
        part["z"]=i
    return shapes

path=catalog/"🚜️vehicles/city-car/🎭️styles/goofy/🔣️.json"
document=json.loads(path.read_text())
geometry=document["rendition"]["representations"]["50"]["geometry"]
hood=shape("bonnet","bonnet","cherry",bulb([(.002,-.005,.008,.047),(.044,-.005,.038,.292),(.137,-.005,.062,.481),(.289,-.005,.079,.634),(.46,-.005,.085,.679),(.631,-.005,.079,.632),(.784,-.005,.062,.481),(.877,-.005,.038,.292),(.918,-.005,.008,.046)]))
hatch=shape("hatch","hatch","cherry",bulb([(.002,.08,.008,.042),(.038,.08,.035,.231),(.122,.08,.062,.401),(.248,.08,.079,.520),(.40,.08,.085,.56),(.552,.08,.079,.519),(.677,.08,.062,.403),(.762,.08,.035,.233),(.798,.08,.008,.041)]))
window=shape("hatch-window","hatch","sky",bulb([(.154,.05,.014,.068),(.189,.05,.052,.273),(.243,.05,.074,.389),(.30,.05,.080,.420),(.358,.05,.074,.388),(.412,.05,.052,.273),(.447,.05,.014,.068)]),"glazing")
for view,parts in geometry.items():
    out=[]
    for part in parts:
        name=part["id"]
        if name=="hatch-window" or view=="front" and name=="hatch":continue
        if view=="front" and name=="body":out.extend([dict(hatch),dict(window)])
        if name=="bonnet":out.append(dict(hood))
        elif name=="hatch":out.extend([dict(hatch),dict(window)])
        else:out.append(part)
    geometry[view]=numbered(out)
path.write_text(dump(document))
path=catalog/"🛋️furniture/cafe-chair/🎭️styles/goofy/🔣️.json"
document=json.loads(path.read_text())
geometry=document["rendition"]["representations"]["50"]["geometry"]
legs=[]
for side,sign in [("l",1),("r",-1)]:
    for name,bone,swatch,rows in [
        ("leg-rear","leg-rear","sunflower",[(.001,-.002,.007,.159),(.029,-.002,.028,.160),(.22,-.001,.031,.166),(.444,-.001,.040,.172),(.481,-.001,.009,.173)]),
        ("leg-front","leg-front","sunflower",[(.001,.004,.007,.168),(.029,.004,.028,.168),(.217,.003,.031,.172),(.441,.003,.040,.178),(.479,.003,.008,.179)]),
        ("brace","stretcher","shade",[(-.015,.010,.008,.164),(.010,.010,.024,.164),(.424,.010,.024,.171),(.445,.010,.008,.171)]),
        ("post","back","sunflower",[(-.015,-.002,.009,.172),(.015,-.002,.034,.172),(.318,-.006,.028,.158),(.343,-.006,.007,.157)])]:
        sections=[]
        for along,v,r,w in rows:sections+=bulb([(along,v,r,r)],w=sign*w)
        legs.append(shape(name+"-"+side,bone,swatch,sections))
pad=shape("pad","back","cherry",bulb([(.119,.002,.006,.029),(.133,.002,.019,.087),(.168,.002,.034,.153),(.219,.002,.043,.195),(.28,.002,.046,.212),(.341,.002,.043,.195),(.392,.002,.034,.153),(.427,.002,.019,.087),(.441,.002,.006,.029)]))
existing={p["id"]:p for p in geometry["plan"]}
geometry["plan"]=numbered(legs+[existing["cushion"],existing["tuft"],pad])
path.write_text(dump(document))
