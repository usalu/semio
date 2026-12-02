"""🌿 A spray of rose canes opens into red rosettes with curled inner petals and paired green leaves."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/shrub-rose",scale,pen={500:.04}.get(scale))
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    def join(bone,end,r0,r1,mat):
        k.rope(bone+"-joint",bone,"shade",mat,k.frame(bone)[0],k.frame(end)[0],r0,r1)
    k.egg("stool","root-crown","shade","rose-wood","y",[(0,0,.135,.12),(.063,0,.11,.102),(.14,0,.074,.071)])
    for tag in ["c","1","3","5","7","9","2","4","6","8","10"][:pick(11,11,9,7)]:
        a="cane-"+tag+"-";f=a+"3"
        x,y,z=k.frame(a+"1")[0]
        k.rope(a+"base",a+"1","grass","rose-cane",(x,.034,z),k.frame(a+"2")[0],.024,.021)
        join(a+"2",f,.024,.021,"rose-cane")
        xx,yy,zz=k.frame(f)[0]
        xc=xx*1.36;zc=zz*1.34;yc=yy+(.265 if tag=="c" else .18)
        k.rope(a+"neck",f,"grass","rose-cane",(xx,yy,zz),(xc,yc,zc),.022,.018)
        k.bead(a+"leaf",f,"grass","rose-leaf",(xx,yy-.033,zz),(.237,.145,.20))
        k.bead(a+"rose",f,"cherry","rose-petal",(xc,yc,zc),(.16,.138,.152))
        for j,(dx,dy,dz) in enumerate([(.078,.062,.032),(-.06,.074,.046),(.019,.059,-.073),(-.049,.039,-.067)][:pick(4,3,2,1)]):
            k.bead(a+"petal-"+str(j),f,"cream" if j==3 else "cherry","rose-petal",(xc+dx,yc+dy,zc+dz),(.086,.080,.083))
        if scale<=100:
            k.bead(a+"leaflet",f,"grass","rose-leaf",(xx+.12,yy-.11,zz-.095),(.15,.093,.13))
    details=pick(text("Eleven flowers with curled inner petals and paired leaves.","Elf Blüten mit gerollten Innenblättern und Blattpaaren."),text("Triple petal curls over paired leaves.","Dreifache Blütenrollen über Blattpaaren."),text("Nine double-petalled flowers.","Neun Blüten mit doppelten Blütenblättern."),text("Seven simple red rosettes.","Sieben einfache rote Rosetten."))
    k.carried()
    k.finish()
    story = text("A spray of rose canes opens into red rosettes with curled inner petals and paired green leaves.","Ein Fächer aus Rosenruten öffnet sich in rote Rosetten mit gerollten Innenblättern und grünen Blattpaaren.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
