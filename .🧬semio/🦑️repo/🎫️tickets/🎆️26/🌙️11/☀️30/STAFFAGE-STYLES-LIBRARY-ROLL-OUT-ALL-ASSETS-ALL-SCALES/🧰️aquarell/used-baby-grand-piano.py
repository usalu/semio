"""🎹 Indigo baby grand strapped on edge to a moving skid with the legs and lyre packed beside it."""
from ra41_spun import panel as plate
from ra33_joinery import pages,pool,board
INK={"case":("case-lacquer","ultramarine-pale",.87),"lid":("lid-lacquer","ultramarine",.74),"key":("key-ivorine","paper",.96),"black":("key-ebonite","sepia",.82),"wood":("spruce","yellow-ochre-pale",.84),"gold":("brass","yellow-ochre-pale",.88),"web":("webbing","burnt-sienna",.76),"felt":("carpet","burnt-sienna-pale",.75)}
def piano_key(p,name,b,ink,z,u0,u1,w0,w1,lo,hi):plate(p,name,b,ink,z,[(u0,w0),(u1,w0),(u1,w1),(u0,w1)],lo,hi)
def paint(p,curve,keys,strings,buckles):
    board(p,"carpet-skid","skid","felt",1,-.20,.20,0,.056,-.85,.85)
    outline=[(0,-.55),(1.45,-.55),*curve,(0,.63)]
    plate(p,"soundboard","case","wood",2.4,outline,0,.023)
    for j,((u,w),(v,t)) in enumerate(zip(outline,outline[1:]+outline[:1])):
        length=((v-u)**2+(t-w)**2)**.5;dx=(t-w)*.019/length;dz=(u-v)*.019/length
        plate(p,"rim"+str(j),"case","case",3,[(u,w),(v,t),(v-dx,t-dz),(u-dx,w-dz)],.001,.302)
    plate(p,"wing-lid","lid","lid",4,[(0,-.36),(1.45,-.36),*curve,(0,.63)],-.021,0)
    piano_key(p,"front-flap","lid-flap","lid",4.1,0,1.45,-.24,0,-.02,0)
    piano_key(p,"key-bed","case","black",3.3,0,1.45,-.75,-.32,-.03,.005)
    piano_key(p,"naturals","case","key",3.7,.111,1.338,-.737,-.57,.045,.067)
    for j in range(keys):
        u=.132+1.175*j/max(1,keys-1)
        piano_key(p,"accidental"+str(j),"case","black",3.9,u,u+.012,-.667,-.57,.067,.08)
    for j in range(strings):
        u=.093+j*1.225/max(1,strings-1)
        piano_key(p,"string"+str(j),"case","gold",3.3,u,u+.003,-.31,.623-.9*u/1.39,.054,.057)
    piano_key(p,"fallboard","fallboard","case",3.8,0,1.225,-.15,0,-.007,.007)
    piano_key(p,"music-rest","desk","case",3.6,0,.64,0,.27,-.007,.007)
    for b,x,y,z,i in [("leg-bass",-.20,.05,-.62,-1),("leg-treble",-.20,.15,-.62,-1),("leg-tail",.20,.05,.55,1)]:
        p.soft(b+"-leg",b,[(0,0,0,.047,.045,5),(.55,0,0,.023,.024,5)],"ultramarine-pale","case-lacquer",.86,3.8,cap=(.001,.001),flow=0)
        p.dab(b+"-caster",b,"gold",4,(x+.60*i,y,z),(.025,.018,.024))
    board(p,"pedal-block","lyre","case",3,.213,.433,0,.075,-.52,-.42)
    for j,x in enumerate([.250,.396]):p.branch("lyre-stile"+str(j),"lyre","case",3,(x,.074,-.47,.012),(x,.595,-.47,.012))
    for b,x in [("pedal-soft",.26),("pedal-sostenuto",.32),("pedal-sustain",.38)]:p.branch(b+"-arm",b,"gold",4,(x,.04,-.47,.01),(x,.04,-.63,.012))
    for tag,z in [("a",-.15),("b",.30)]:
        for suff,x,t in [("up",-.201,-.16),("down",.204,.164)]:p.branch(tag+suff,"strap-"+tag+"-"+suff,"web",4.3,(x,.01,z,.015),(t,1.507,z,.015))
        board(p,tag+"-cross","strap-"+tag+"-top","web",4.4,-.161,.164,1.505,1.509,z-.025,z+.025)
        if buckles:board(p,tag+"-buckle","strap-"+tag+"-top","gold",4.6,-.041,.02,1.508,1.536,z-.018,z+.018)
pages("🪑️objects/used-baby-grand-piano","floor",INK,[["Indigo baby grand strapped on its side for removal.","Indigofarbener Stutzflügel auf der Seite zum Transport gegurtet."],["A curved hinged lid and contrasting keyboard sit above the skid and three loose brass casters.","Geschwungener Deckel und helle Klaviatur liegen über Schlitten und drei losen Messingrollen."]],[0,0,0.72,0.74,0],[
    (lambda p:paint(p,[(1.45,-.34),(1.41,-.22),(1.31,-.13),(1.13,-.055),(.98,.082),(.76,.27),(.51,.49),(.28,.70),(.15,.75),(.055,.736)],24,14,True),0.025,["Twenty-four black key marks and fourteen string lines.","Vierundzwanzig schwarze Tastenmarken und vierzehn Saitenlinien."],["Individual action levers disappear.","Einzelne Mechanikhebel entfallen."]),
    (lambda p:paint(p,[(1.45,-.34),(1.40,-.20),(1.22,-.09),(.99,.08),(.68,.35),(.28,.70),(.14,.75),(.046,.73)],16,9,True),0.048,["Sixteen key marks over nine strings.","Sechzehn Tastenmarken über neun Saiten."],["Fine rim scuffs disappear.","Feine Gehäusekratzer entfallen."]),
    (lambda p:paint(p,[(1.45,-.34),(1.37,-.18),(1.06,0),(.62,.40),(.26,.72),(.13,.75),(.04,.72)],10,5,False),0.09,["Ten key marks and five strings.","Zehn Tastenmarken und fünf Saiten."],["Strap buckles disappear.","Gurtschnallen entfallen."]),
    (lambda p:paint(p,[(1.45,-.34),(1.36,-.17),(.93,.12),(.25,.72),(.12,.75),(.04,.715)],5,3,False),0.165,["Five dark key groups mark the paper keyboard.","Fünf dunkle Tastengruppen gliedern die helle Klaviatur."],["Individual sharps merge.","Einzelne Obertasten gehen auf."]),
])
