"""🎻 Honey-coloured cello with separate bow and fitted upright case."""
from ra41_spun import pages,pool,board,panel
INK={"back":("abs-eps","ultramarine-pale",.82),"lid":("abs-eps","ultramarine",.74),"wood":("spruce-varnish","yellow-ochre-pale",.89),"rib":("maple-varnish","burnt-sienna-pale",.84),"black":("ebony","sepia",.83),"wire":("steel-string","ultramarine-pale",.78),"bow":("pernambuco","burnt-sienna",.77),"hair":("horsehair","paper",.94),"stop":("rubber-bumper","sepia",.78)}
def paint(p,strings,clasps,bowmarks):
    outer=[(.007,.093),(.063,.19),(.188,.231),(.287,.235),(.453,.211),(.525,.193),(.642,.202),(.735,.181),(.857,.09),(.99,.059),(1.295,.055),(1.361,.027)]
    belly=[(.072,.066),(.121,.174),(.219,.215),(.282,.221),(.371,.191),(.447,.139),(.518,.136),(.573,.18),(.659,.176),(.746,.125),(.827,.026)]
    def cut(b,name,ink,z,edge,x0,x1):
        ox,oy,oz=p.s.bones[b]["frame"]["o"]
        path=[(y-oy,-w-oz) for y,w in edge]+[(y-oy,w-oz) for y,w in reversed(edge)]
        panel(p,name,b,ink,z,path,ox-x1,ox-x0)
    cut("case","fitted-back","back",2,outer,-.145,-.125)
    cut("case-lid","fitted-lid","lid",4.6,outer,.128,.145)
    for i in [-1,1]:
        path=[(-.092,y,i*w,.011) for y,w in outer]
        p.branch("case-edge"+str(i),"case","back",2.4,*path)
        p.dab("wheel"+str(i),"case-wheels","stop",2.5,(-.112,.032,i*.101),(.032,.032,.012))
    p.branch("side-handle","case","stop",4.8,(-.048,.543,-.222,.012),(-.048,.562,-.235,.012),(-.048,.678,-.235,.012),(-.048,.698,-.221,.012))
    for j,y in enumerate(clasps):p.dab("catch"+str(j),"case-lid","wire",4.8,(-.043,y,.235 if j==0 else .197),(.016,.020,.010))
    cut("cello","maple-body","rib",3,belly,-.131,.03)
    cut("cello","spruce-belly","wood",3.3,belly,.03,.037)
    cut("cello","neck","rib",3.4,[(.75,.044),(.86,.031),(1.115,.022),(1.22,.029),(1.272,.017)],-.097,-.039)
    cut("cello","fingerboard","black",3.6,[(.481,.036),(1.116,.019)],.038,.052)
    p.dab("scroll","cello","rib",3.5,(-.061,1.267,0),(.035,.035,.026))
    p.branch("bridge","cello","rib",3.8,(.055,.365,-.062,.009),(.061,.365,.061,.009))
    for j,z in enumerate(strings):p.branch("string"+str(j),"cello","wire",4,(.046,.156,z*.72,.002),(.064,.366,z,.002),(.052,1.112,z*.50,.002))
    p.branch("endpin","endpin","wire",3,(-.05,.029,0,.005),(-.05,.342,0,.006))
    p.dab("rubber-cup","stopper","stop",3,(-.05,.016,0),(.020,.013,.020))
    p.branch("bow-stick","bow","bow",4,(.078,.289,.091,.005),(.081,.596,.091,.005),(.078,1.017,.091,.004))
    if bowmarks:p.branch("bow-hair","bow","hair",4.2,(.088,.298,.092,.003),(.091,1.010,.092,.003))
pages("🪑️objects/used-cello","case",INK,[["Honey-coloured cello and bow in a fitted upright case.","Honigfarbenes Cello mit Bogen im aufrechten Formkoffer."],["The narrow waist sits between broad bouts below a long ebony fingerboard.","Eine schmale Taille liegt zwischen den breiten Zargen unter dem langen Ebenholzgriffbrett."]],[0,0,0.14,0.22,0],[
    (lambda p:paint(p,[-.028,-.010,.010,.028],[.23,.64],True),0.025,["Four strings and two clasps.","Vier Saiten und zwei Verschlüsse."],["Fine varnish marks disappear.","Feine Lackspuren entfallen."]),
    (lambda p:paint(p,[-.025,-.008,.008,.025],[.23],True),0.048,["Four strings and one clasp.","Vier Saiten und ein Verschluss."],["Small clasps merge.","Kleine Verschlüsse gehen auf."]),
    (lambda p:paint(p,[-.022,0,.022],[],True),0.09,["Three string strokes.","Drei Saitenstriche."],["Case clasps disappear.","Kofferverschlüsse entfallen."]),
    (lambda p:paint(p,[-.016,.016],[],False),0.165,["Two string strokes and a separate bow.","Zwei Saitenstriche und eigener Bogen."],["The bow hair merges into its stick.","Das Bogenhaar geht im Stab auf."]),
])
