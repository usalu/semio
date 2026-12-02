"""🎨 Two blue mattresses, a red ladder and a gold replacement guard pack into a strapped beech bunk."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🛋️furniture/used-bunk-bed",scale,pen={50:.09,100:.066,200:.040,500:.025}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("blanket-head","blanket","shade","felt-blanket",.487,.004,0,.575,.004,.600)
    box("blanket-foot","blanket-fold","shade","felt-blanket",1.637,.004,0,.575,.004,.600)
    for tag,y in [("low",.223),("up",1.143)]:
        f="mattress-"+tag
        box(f,f,"sky","mattress-cover",1.062,y+.049,0,1.00,.049,.448)
        f="slats-"+tag;n=pick(9,7,5,4)
        for j in range(n):box(f+"-"+str(j),f,"cream","beech-raw",.125+1.85*j/(n-1),y-.012,0,.036,.009,.451)
        for side,z in [("l",.484),("r",-.484)]:
            f="rail-"+side+"-"+tag
            box(f,f,"cherry","beech-lacquered",1.061,y-.040,z,1.003,.061,.018)
    for tag,x in [("head",.029),("foot",2.095)]:
        f=tag+"-frame"
        for i,z in enumerate([-.50,.50]):box(tag+"-post-"+str(i),f,"shade","beech-lacquered",x,.800,z,.029,.800,.029)
        for j,y in enumerate([.183,.623,1.105,1.503]):box(tag+"-cross-"+str(j),f,"sunflower","beech-lacquered",x,y,0,.020,.034,.479)
    for side,z in [("l",.489),("r",-.489)]:
        f="guard-"+side
        for j,y in enumerate([1.252,1.429]):box(f+"-"+str(j),f,"sunflower" if j==1 else "cherry","spruce-raw" if j==1 else "beech-lacquered",1.05,y,z,.99,.043,.018)
    for j,x in enumerate([1.651,1.988]):box("stile-"+str(j),"ladder","cherry","beech-lacquered",x,.59,-.552,.023,.59,.024)
    for j,y in enumerate([.224,.461,.698,.935]):box("rung-"+str(j),"ladder","sunflower","beech-raw",1.820,y,-.553,.164,.022,.024)
    for f,x in [("strap-a",.532),("strap-b",1.552)]:
        for j,z in enumerate([-.505,.505]):box(f+"-web-"+str(j),f,"ink","pes-webbing",x,.503,z,.031,.253,.010)
        for j,y in enumerate([.251,.755]):box(f+"-across-"+str(j),f,"ink","pp-webbing",x,y,0,.031,.008,.512)
        if scale<=100:box(f+"-ratchet",f,"cream","steel-zinc",x,.650,.516,.039,.037,.014)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("Two blue mattresses, a red ladder and a gold replacement guard pack into a strapped beech bunk.","Zwei blaue Matratzen, eine rote Leiter und ein goldenes Ersatzbrett bilden ein verschnürtes Buchenbett.")
    details=pick(text("Nine slats and two bright buckles.","Neun Latten und zwei helle Schnallen."),text("Seven slats and buckles.","Sieben Latten und Schnallen."),text("Five broad slats.","Fünf breite Latten."),text("Four slats and broad straps.","Vier Latten und breite Gurte."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
