"""🌿 Low sweeping branches rise through a red oak canopy of broad red pads and golden leaf tips."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/red-oak",scale,pen=None)
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    def join(bone,end,r0,r1,mat):
        k.rope(bone+"-joint",bone,"shade",mat,k.frame(bone)[0],k.frame(end)[0],r0,r1)
    k.egg("flare","root-plate","shade","red-oak-bark","y",[(0,0,.81,.76),(.16,.02,.68,.65),(.53,0,.55,.49)])
    for name,length,base,end in [("trunk",2.9,.56,.47),("ld1",5,.48,.37),("ld2",4.6,.38,.26),("ld3",4,.27,.12)]:
        loft(name,name,"shade","red-oak-bark",[(0,0,base,base),(.6*length,.025,base*.86,base*.88),(length+.03,0,end,end)])
    for i,r in enumerate([3.11,3.04,3.24,2.95,3.01,2.93,2.87,2.75,2.61,2.50,2.45,2.23,1.98,1.78],1):
        a="l"+str(i);f="fol-"+a
        join(a+"-a",a+"-b",.238,.177,"red-oak-bark-young")
        join(a+"-b",f,.182,.101,"red-oak-bark-young")
        x,y,z=k.frame(f)[0]
        k.bead(f,f,"cherry","red-oak-leaf-sun",(x,y+.41,z),(r,.70*r,r*.98))
        for j,(dx,dy,dz) in enumerate([(.54,.18,.18),(-.42,.25,.37),(.11,.18,-.56),(-.24,-.07,-.46)][:pick(4,3,2,1)]):
            k.bead(f+"-lobe-"+str(j),f,"sunflower" if j==2 else "cherry","red-oak-leaf-sun",(x+dx*r,y+dy*r,z+dz*r),(.62*r,.48*r,.59*r))
    b("terminal-leaves","fol-top","cherry","red-oak-leaf-sun",(2.09,0,0),(1.96,2.02,1.89))
    details=pick(text("Red lobes with occasional golden tips.","Rote Lappen mit einzelnen goldenen Spitzen."),text("Triple autumn lobes over broad branches.","Dreifache Herbstlappen über breiten Ästen."),text("Two side lobes around each core.","Zwei Seitenlappen um jeden Kern."),text("Double red masses on heavy elbows.","Doppelte rote Massen auf schweren Astknien."))
    k.carried()
    k.finish()
    story = text("Low sweeping branches rise through a red oak canopy of broad red pads and golden leaf tips.","Niedrige ausladende Äste tragen eine Roteichenkrone aus breiten roten Polstern mit goldenen Spitzen.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
