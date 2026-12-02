"""🪜 Light aluminium stepladder with dark foot caps, four treads and an articulated platform."""
from ra33_joinery import pages,pool,board
INK={"alu":("alu-mill","ultramarine-pale",.87),"pool":("alu-mill","ultramarine",.74),"foot":("rubber-black","sepia",.82),"steel":("steel-zinc","yellow-ochre-pale",.82)}
def paint(p,r,grooves,caps):
    for side,i in [("near",-1),("far",1)]:
        p.branch(side+"-front","front-frame","alu",2.4,(.46,.022,i*.216,r),(.25,.538,i*.2,r),(.027,1.052,i*.181,r),(-.231,1.664,i*.163,r))
        p.branch(side+"-rear","rear-frame","pool",2,(-.468,.023,i*.199,r),(-.315,.535,i*.189,r),(-.089,1.332,i*.153,r))
        for b,x,z in [("front-frame",.457,.216),("rear-frame",-.46,.197)]:board(p,b+side+"-pad",b,"foot",3,x-.05,x+.05,0,.05,i*z-.019,i*z+.019)
        for tag,b,lo,hi,z in [("front","spreader-front",-.048,.255,.184),("rear","spreader-rear",-.329,-.024,.193)]:board(p,side+tag+"-brace",b,"steel",2.6,lo,hi,.520,.540,i*z-.005,i*z+.005)
        if caps:p.dab(side+"-tip","front-frame","foot",3,(-.231,1.664,i*.163),(.019,.016,.018))
    p.branch("handhold","front-frame","alu",2.8,(-.205,1.616,-.159,.016),(-.205,1.616,.159,.016))
    for j,(x,y,w) in enumerate([(.389,.188,.201),(.302,.398,.194),(.214,.611,.187),(.126,.823,.18)]):
        board(p,"tread"+str(j),"front-frame","alu",3,x-.04,x+.04,y,y+.025,-w,w)
        for k,t in enumerate(grooves):p.branch("treadmark"+str(j)+"-"+str(k),"front-frame","pool",3.3,(x+t,y+.025,-w+.012,.002),(x+t,y+.025,w-.012,.002))
    board(p,"platform","platform","pool",3.4,-.186,.064,1.034,1.06,-.145,.145)
    pool(p,{"treadmark"+str(j)+"-"+str(k) for j in range(4) for k in range(len(grooves))})
pages("🪑️objects/stepladder","front-frame",INK,[["Pale aluminium steps and a dark hinged platform.","Helle Aluminiumstufen und eine dunkle Klappplattform."],["Four narrow treads rise between converging uprights.","Vier schmale Stufen steigen zwischen zusammenlaufenden Holmen."]],[0,0,0.47,0.21,0],[
    (lambda p:paint(p,.017,[-.021,0,.021],True),0.025,["Three grip grooves per tread.","Drei Griffrillen je Stufe."],["Small hinge bolts disappear.","Kleine Gelenkbolzen entfallen."]),
    (lambda p:paint(p,.019,[-.018,.018],True),0.048,["Two grooves per tread.","Zwei Rillen je Stufe."],["Minute scratches disappear.","Kleinste Kratzer entfallen."]),
    (lambda p:paint(p,.023,[0],False),0.09,["A single tread mark remains.","Eine Stufenmarke bleibt."],["Top caps disappear.","Holmkappen entfallen."]),
    (lambda p:paint(p,.027,[],False),0.165,["Four light treads and one dark platform.","Vier helle Stufen und eine dunkle Plattform."],["Tread grooves disappear.","Stufenrillen entfallen."]),
])
