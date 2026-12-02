"""🎨 A yellow cot has blue rails, a sagging red mattress and one dark replacement wheel."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🛋️furniture/used-baby-cot",scale,pen={50:.10,100:.075,200:.045,500:.028}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    for i,(tag,x,z) in enumerate([("hl",.021,.318),("hr",.021,-.318),("fl",1.269,.318),("fr",1.269,-.318)]):
        f="wheel-"+tag
        k.bead(f,f,"ink" if tag=="fr" else "sky","castor-polyamide-black" if tag=="fr" else "castor-polyamide",(x,.027,z),(.028,.027,.020))
        box("post-"+tag,"frame","sunflower","beech-lacquered-aged",x,.466,z,.023,.414,.023)
    for tag,z in [("left",.318),("right",-.318)]:
        f="bars-"+tag
        for rail,y in [("top",.845),("low",.211)]:box(tag+"-"+rail,f,"sky","beech-lacquered-aged",.645,y,z,.607,.026,.023)
        n=pick(13,11,9,7)
        for j in range(n):
            x=.092+j*1.109/(n-1)
            if tag=="right" and .47<x<.81:continue
            k.rope(tag+"-bar-"+str(j),f,"sunflower","beech-slat",(x,.226,z),(x,.832,z),pick(.013,.015,.017,.021))
    for f,x in [("bars-head",.022),("bars-foot",1.268)]:
        box(f+"-rail",f,"sky","beech-lacquered-aged",x,.845,0,.022,.026,.310)
        for j,z in enumerate([-.23,-.115,0,.115,.23]):
            k.rope(f+"-"+str(j),f,"sunflower","beech-slat",(x,.183,z),(x,.830,z),.015,.014)
    for j,x in enumerate([.560,.645,.730]):
        k.rope("slip-"+str(j),"slip-bars","sunflower","beech-slat",(x,.203,-.318),(x,.822,-.318),.014,.014)
    box("deck","base","shade","beech-slat",.645,.436,0,.596,.030,.291)
    box("mattress","mattress","cherry","mattress-cover",.645,.497,0,.592,.048,.285)
    if scale<=100:box("replacement","base","cream","pine-slat-replacement",.36,.448,0,.033,.016,.287)
    if scale<=200:
        k.carried()
        k.finish()
    story=text("A yellow cot has blue rails, a sagging red mattress and one dark replacement wheel.","Ein gelbes Kinderbett trägt blaue Holme, eine durchgelegene rote Matratze und eine dunkle Ersatzrolle.")
    details=pick(text("Thirteen bar positions and a pale replacement slat.","Dreizehn Stabpositionen und eine helle Ersatzlatte."),text("Eleven bar positions.","Elf Stabpositionen."),text("Nine broad bar positions.","Neun breite Stabpositionen."),text("Seven rounded bar positions.","Sieben gerundete Stabpositionen."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
