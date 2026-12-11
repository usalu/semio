"""🐍️ Independent oracle of the consent door: renders the expected fault of every case from the shared text catalog of the build library."""
import json,os,sys
here=os.path.dirname(os.path.abspath(__file__))
build=os.path.normpath(os.path.join(here,"..","..","..","📖️texts","🔣️.json"))
texts=json.load(open(build,encoding="utf8"))["messages"]
PROTECTED=("Documents","Desktop","Downloads")
def render(key,lang,values):
    out=texts["resident.consent-blocked-"+key][lang]
    for name,value in values.items():out=out.replace("{"+name+"}",str(value))
    return out
def folder_of(case):
    if case["platform"]!="darwin" or not case["root"].startswith("/"):return None
    home=case["home"].rstrip("/")+"/"
    if not case["root"].startswith(home):return None
    first=case["root"][len(home):].split("/")[0]
    return first if first in PROTECTED else None
def expect(case):
    folder=folder_of(case);probe=case["probe"]
    if folder is None or probe["outcome"]=="ok":return None
    cause=probe["outcome"];values={"binary":case["binary"],"folder":folder,"place":probe["place"],"root":case["root"],"door":case["door"],"seconds":3}
    part={lang:render("part-"+probe["step"],lang,{}) for lang in("en","de")}
    en=render(cause,"en",{**values,"step":part["en"]});de=render(cause,"de",{**values,"step":part["de"]})
    step={lang:render("step",lang,{"folder":folder,"binary":case["binary"]}) for lang in("en","de")}
    return {"version":1,"fault":"consent-blocked","door":case["door"],"cause":cause,"step":probe["step"],"folder":folder,"root":case["root"],"place":probe["place"],"binary":case["binary"],"identity":case["identity"],"atMs":case["atMs"],"exit":4,"en":en,"de":de,"userStep":step}
base={"platform":"darwin","home":"/Users/dev","door":"cli","binary":"repo","identity":"same","atMs":1780000000000}
def case(name,**kw):
    c={**base,"name":name,**kw}
    c["expect"]=expect(c);return c
cases=[
 case("a denied read below Documents is blocked",root="/Users/dev/Documents/semio",probe={"step":"read","outcome":"denied","place":"/Users/dev/Documents/semio"}),
 case("a timeout at the start of a Desktop checkout waits for a dialog",root="/Users/dev/Desktop/work/semio",door="sidecar",binary="bun",identity="unknown",probe={"step":"start","outcome":"timeout","place":"/Users/dev/Desktop/work/semio"}),
 case("a denied start below Downloads names a changed launcher",root="/Users/dev/Downloads/semio",door="worker-stage",identity="changed",probe={"step":"start","outcome":"denied","place":"/Users/dev/Downloads/semio"}),
 case("an answered probe passes the door",root="/Users/dev/Documents/semio",probe={"step":"read","outcome":"ok","place":"/Users/dev/Documents/semio"}),
 case("a checkout outside the protected folders needs no consent",root="/Users/dev/src/semio",probe={"step":"read","outcome":"denied","place":"/Users/dev/src/semio"}),
 case("the home folder itself needs no consent",root="/Users/dev",probe={"step":"read","outcome":"denied","place":"/Users/dev"}),
 case("another folder that only starts with Documents needs no consent",root="/Users/dev/DocumentsOld/semio",probe={"step":"read","outcome":"denied","place":"/Users/dev/DocumentsOld/semio"}),
 case("a checkout of another user needs no consent",root="/Users/other/Documents/semio",probe={"step":"read","outcome":"denied","place":"/Users/other/Documents/semio"}),
 case("linux has no consent",platform="linux",home="/home/dev",root="/home/dev/Documents/semio",probe={"step":"read","outcome":"denied","place":"/home/dev/Documents/semio"}),
 case("windows has no consent",platform="win32",home="C:/Users/dev",root="C:/Users/dev/Documents/semio",probe={"step":"read","outcome":"denied","place":"C:/Users/dev/Documents/semio"}),
 case("a relative root is no checkout of the home folder",root="Documents/semio",probe={"step":"read","outcome":"denied","place":"Documents/semio"}),
]
if __name__=="__main__":print(json.dumps(cases,ensure_ascii=False,indent=1))
