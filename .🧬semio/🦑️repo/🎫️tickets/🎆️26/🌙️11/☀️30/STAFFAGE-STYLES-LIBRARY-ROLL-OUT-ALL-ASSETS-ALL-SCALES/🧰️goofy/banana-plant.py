"""🎨 A swollen banana stem carries a crown of folding paddles above two young suckers."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/banana-plant", scale, pen=None)
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    loft("stem-foot","root-plate","shade","banana-pseudostem",[(0,0,.203,.196),(.074,.006,.19,.188),(.265,.003,.149,.158)])
    loft("striped-stem","pstem-1","grass","banana-pseudostem",[(-.018,0,.155,.16),(.217,.007,.172,.181),(.771,.011,.197,.191),(1.36,-.008,.169,.177),(1.617,0,.151,.16)])
    loft("stem-neck","pstem-2","grass","banana-pseudostem",[(-.013,0,.154,.161),(.336,.004,.167,.16),(1.018,.006,.124,.129),(1.39,0,.098,.107)])
    b("crown-heart","crown","sunflower","banana-pseudostem",(.172,0,0),(.299,.157,.148))
    main=[("r1",1,1.45,.32),("r2",1,1.45,.31),("l1",1,1.45,.339),("r3",1,1.4,.285),("l2",1,1.4,.297),("r4",1,1.4,.279),("l3",.95,1.3,.267),("l4",.95,1.3,.253),("r5",.90,1.1,.195)]
    for i,(tag,base,tip,width) in enumerate(main):
        a,bone="lf-"+tag+"a","lf-"+tag+"b"
        tint="sky" if tag in ("r2","l2","l4") else "grass"
        breadth=width*pick(1,1.06,1.13,1.21)
        loft("leaf-base-"+tag,a,tint,"banana-leaf",[(-.025,0,.046,.048),(.19,.012,.043,breadth*.42),(.58,.027,.059,breadth*.86),(base+.012,.018,.048,breadth)])
        loft("overhang-"+tag,bone,tint,"banana-leaf",[(-.022,.017,.05,breadth),(tip*.28,.033,.061,breadth*1.04),(tip*.59,.025,.048,breadth*.82),(tip*.83,-.008,.037,breadth*.46),(tip,-.039,.012,.025)])
        if scale<=200:
            rod("midrib-"+tag,a,"sunflower","banana-leaf",(.078,.039,0),(base*.96,.072,0),.024)
        if scale<=100 and i<6:
            rod("tip-rib-"+tag,bone,"grass","banana-leaf",(.018,.069,0),(tip*.77,.043,0),.019)
        if scale==50 and i<5:
            rod("vein-"+tag,bone,"sky","banana-leaf",(tip*.3,.093,0),(tip*.43,.051,breadth*.78),.014)
    for tag in ("r1","l1"):
        h("dry-stalk-"+tag,"dl-"+tag+"a","shade","dead-banana-leaf",0,.55,.036)
        b("drooping-leaf-"+tag,"dl-"+tag+"b","sunflower","dead-banana-leaf",(.329,0,0),(.406,.046,.132))
    for tag,length,leaves in (("sk1",1.4,("sa-l1","sa-r1","sa-l2")),("sk2",.7,("sb-r1","sb-l1"))):
        h("sucker-"+tag,tag+"-stem","grass","banana-pseudostem",.074,length,.066)
        for part in leaves:
            short=tag=="sk2"
            b("sucker-blade-"+part,part+"a","grass","banana-leaf",(.17 if short else .269,0,0),(.213 if short else .313,.036,.105))
            if scale<=200:
                b("sucker-tip-"+part,part+"b","sky","banana-leaf",(.171 if short else .292,0,0),(.217 if short else .322,.034,.098))
    details=pick(text("Nine folding blades with ribs and veins, two dry leaves and suckers.","Neun gefaltete Spreiten mit Rippen und Adern, zwei Trockenblätter und Schösslinge."),text("Separate midribs and sucker blades.","Einzelne Mittelrippen und Schösslingblätter."),text("Wide paddle blades and upright inner spear.","Breite Spreiten und aufrechter Mittelspeer."),text("Nine folded paddles around the broad stem.","Neun gefaltete Spreiten um den breiten Stamm."))
    k.carried()
    k.finish()
    story = text("A swollen banana stem carries a crown of folding paddles above two young suckers.","Ein kräftiger Bananenscheinstamm trägt über zwei jungen Schösslingen eine Krone aus gefalteten Blattspreiten.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
