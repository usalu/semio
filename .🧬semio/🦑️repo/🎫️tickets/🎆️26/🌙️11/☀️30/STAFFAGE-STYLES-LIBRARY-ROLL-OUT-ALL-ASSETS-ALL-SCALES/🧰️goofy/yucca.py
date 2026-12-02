"""🌿 Four forked heads burst into stiff green spear rosettes."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/yucca",scale,pen={50:.095,100:.07,200:.045,500:.032}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def join(src,end,r,t,sw,mat):
        k.rope(src+"-joint",src,sw,mat,k.frame(src)[0],k.frame(end)[0],r,t)
    from math import cos,sin,tau
    k.egg("stump","foot","shade","yucca-stem","y",[(0,0,.19,.17),(.11,0,.154,.14),(.50,0,.106,.10),(.62,0,.098,.092)])
    join("trunk","stem-a",.105,.09,"shade","yucca-stem")
    for idx,tag in enumerate("abcd"):
        f="head-"+tag;join("stem-"+tag,f,.081,.060,"shade","yucca-stem")
        x,y,z=k.frame(f)[0];n=pick(13,10,7,5)
        for j in range(n):
            angle=tau*j/n+idx*.76;dx,dz=cos(angle),sin(angle)
            fld=f"leaf-{tag}-{j+1:02d}";lift=[.26,.43,.69,.34,.78][j%5];reach=[.68,.64,.41,.69,.26][j%5]
            k.rope(fld,fld,"grass","yucca-leaf",(x,y,z),(x+dx*reach,y+lift,z+dz*reach),pick(.062,.066,.076,.084),.009)
        k.bead(f+"-heart",f,"sunflower","yucca-leaf",(x,y+.10,z),(.105,.18,.098))
    k.carried()
    k.finish()
    story=text("Four forked heads burst into stiff green spear rosettes.","Vier verzweigte Köpfe tragen steife grüne Speerrosetten.")
    details=pick(text("Thirteen narrow spears per rosette.","Dreizehn schmale Speere pro Rosette."),text("Ten spears per head.","Zehn Speere pro Kopf."),text("Seven broad spears.","Sieben breite Speere."),text("Five dominant spears.","Fünf kräftige Speere."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
