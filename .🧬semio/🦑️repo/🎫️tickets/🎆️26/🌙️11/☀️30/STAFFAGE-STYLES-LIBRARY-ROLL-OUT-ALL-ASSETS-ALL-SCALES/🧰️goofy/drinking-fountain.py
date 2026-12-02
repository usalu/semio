"""🎨 A green cast pedestal holds a blue basin and a gold button beneath the arching water jet."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/drinking-fountain",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    k.egg("pedestal","pedestal","grass","cast-iron","y",[(0,0,.151,.151),(.039,0,.153,.153),(.075,0,.119,.119),(.122,0,.109,.109),(.531,0,.081,.081),(.679,0,.075,.075),(.727,0,.104,.104),(.762,0,.095,.095),(.786,0,.116,.116)])
    k.egg("basin","basin","sky","stainless-basin","y",[(.760,0,.082,.082),(.778,0,.126,.126),(.811,0,.176,.176),(.833,0,.199,.199),(.843,0,.196,.196)])
    k.bead("bowl-inside","basin","cream","stainless-basin",(0,.842,0),(.173,.006,.173))
    k.bead("waste","basin","shade","stainless-basin",(.058,.848,0),(.029,.002,.029))
    k.bead("button","button","sunflower","chrome-brass",(.099,.736,0),(.018,.021,.022))
    for j,(p,q) in enumerate([((-.102,.819,0),(-.109,.913,0)),((-.109,.913,0),(-.092,.958,0)),((-.092,.958,0),(-.047,.968,0)),((-.047,.968,0),(-.008,.952,0))]):
        k.rope("spout-"+str(j),"bubbler","cream","chrome-brass",p,q,.016,.014)
    n=pick(12,9,6,4)
    for j in range(n):
        def jet(t):return (-.003+.131*t,.956+.207*t-.312*t*t,0)
        k.rope("jet-"+str(j),"jet","sky","water",jet(j/n),jet((j+1)/n),.005,.004)
    box("door","pedestal","shade","cast-iron",.096,.226,0,.011,.078,.050)
    if scale<=100:
        for j,y in enumerate([.174,.271]):k.bead("screw-"+str(j),"pedestal","sunflower","cast-iron",(.109,y,0),(.004,.006,.006))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A green cast pedestal holds a blue basin and a gold button beneath the arching water jet.","Ein grüner Gusssockel trägt ein blaues Becken und einen goldenen Knopf unter dem Wasserbogen.")
    details=pick(text("Twelve water segments and two screws.","Zwölf Wassersegmente und zwei Schrauben."),text("Nine water segments.","Neun Wassersegmente."),text("Six water segments.","Sechs Wassersegmente."),text("Four water segments.","Vier Wassersegmente."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
