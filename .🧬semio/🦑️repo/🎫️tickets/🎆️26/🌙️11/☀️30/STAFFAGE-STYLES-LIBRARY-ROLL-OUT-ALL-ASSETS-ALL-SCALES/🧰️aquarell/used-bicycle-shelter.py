"""🚲 Four polycarbonate roof sheets over cantilevered cycle stands and a parked bicycle."""
from math import cos,sin,pi
from ra41_spun import pages,pool,board,panel
INK={"post":("galv-weathered","ultramarine-pale",.82),"steel":("steel-rusted","burnt-sienna-pale",.77),"sheet":("pc-yellowed","yellow-ochre-pale",.72),"clear":("pc-clear","paper",.86),"moss":("moss-litter","sap-green-pale",.78),"gutter":("galv-sheet","ultramarine",.72),"rail":("galv-worn","ultramarine-pale",.84),"bike":("bike-steel","burnt-sienna",.82),"rubber":("rubber-weathered","sepia",.82)}
def paint(p,n,patches,spokes):
    for tag,z in [("a",-2.4),("b",0),("c",2.4)]:
        post="post-"+tag
        board(p,tag+"-foot",post,"steel",2,-.915,-.685,0,.020,z-.115,z+.115)
        board(p,tag+"-column",post,"post",2.4,-.851,-.749,.018,2.32,z-.051,z+.051)
        p.branch(tag+"-beam","beam-"+tag,"post",3,(-1.05,2.28,z,.055),(1.05,2.463,z,.053))
        p.branch(tag+"-diagonal","brace-"+tag,"steel",2.7,(-.78,1.675,z,.032),(.24,2.363,z,.032))
    for j,z in enumerate([-1.875,-.625,.625,1.875],1):
        b="panel-"+str(j)
        panel(p,b+"-canopy",b,"clear" if j==3 else "sheet",4,[(-.028,-.618),(2.138,-.618),(2.138,.618),(-.028,.618)],0,.016)
        if j in patches:panel(p,b+"-moss",b,"moss",4.4,[(-.022,-.32),(.146,-.28),(.071,-.18),(-.022,-.119)],.016,.021)
    for j,z in enumerate([-2.50,-1.25,0,1.25,2.50]):p.branch("roof-bar"+str(j),"panel-"+str(min(j+1,4)),"post",4.2,(-1.075,2.41,z,.024),(1.053,2.59,z,.025))
    p.branch("gutter-trough","gutter","gutter",3.9,(-1.151,2.31,-2.52,.029),(-1.151,2.31,2.52,.029))
    p.branch("downpipe","downpipe","post",2.8,(-1.116,.034,2.4,.039),(-1.116,2.27,2.4,.039))
    for j,z in enumerate([-1.8,-.6,.6,1.8],1):
        b="stand-"+str(j)
        p.branch(b+"-loop",b,"rail",3,*[(x,y,z,.025) for x,y in [(-.301,0),(-.301,.59),(-.274,.69),(-.192,.765),(-.131,.778),(.239,.778),(.346,.735),(.4,.627),(.4,0)]])
        p.branch(b+"-crossbar",b,"rail",3.1,(-.301,.36,z,.018),(.4,.36,z,.018))
    for j,x in enumerate([-.55,.55]):
        for k in range(4):
            p.branch("wheel"+str(j)+"-"+str(k),"bike","rubber",3.3,*[(x+.335*cos(t),.351+.335*sin(t),-.38,.016) for t in [(k+i/n)*pi/2 for i in range(n+1)]])
        for k in range(spokes):
            t=pi*k/spokes;dx=.318*cos(t);dy=.318*sin(t)
            p.branch("spoke"+str(j)+"-"+str(k),"bike","rail",3.2,(x-dx,.351-dy,-.38,.004),(x+dx,.351+dy,-.38,.004))
    for j,path in enumerate([[(-.55,.351),(-.31,.865),(.208,.815),(-.089,.311),(-.55,.351)],[(-.089,.311),(-.34,.944)],[(.208,.815),(.55,.351)],[(.208,.815),(.239,.991)]]):p.branch("cycle-frame"+str(j),"bike","bike",3.6,*[(x,y,-.38,.018) for x,y in path])
    p.dab("saddle","bike","rubber",3.8,(-.34,.946,-.38),(.096,.028,.064))
    p.branch("handlebar","bike","rubber",3.8,(.221,.992,-.60,.013),(.244,1.009,-.52,.014),(.244,1.009,-.24,.014),(.221,.993,-.16,.013))
    pool(p,{"panel-"+str(j)+"-moss" for j in patches})
pages("🪑️objects/used-bicycle-shelter","ground",INK,[["Pale shelter roof over four cycle hoops and a parked bicycle.","Helles Schutzdach über vier Fahrradbügeln und einem abgestellten Rad."],["Three cantilevers carry four sheets above an open-sided parking bay.","Drei Ausleger tragen vier Platten über einem offenen Stellplatz."]],[0,0,1.01,2.35,0],[
    (lambda p:paint(p,7,[1,2,4],7),0.025,["Three moss pools and seven spokes per wheel.","Drei Moosflecken und sieben Speichen je Rad."],["Fine glazing ribs disappear.","Feine Verglasungsrippen entfallen."]),
    (lambda p:paint(p,5,[1,4],5),0.048,["Two patches and five spokes per wheel.","Zwei Flecken und fünf Speichen je Rad."],["Minor weather streaks merge.","Kleine Witterungsstreifen gehen auf."]),
    (lambda p:paint(p,4,[1],3),0.09,["One moss pool and three spokes.","Ein Moosfleck und drei Speichen."],["Narrow glazing grooves disappear.","Schmale Glasrillen entfallen."]),
    (lambda p:paint(p,3,[],2),0.165,["Four roof washes above four open hoops.","Vier Dachlasuren über vier offenen Bügeln."],["Moss spots disappear.","Moosflecken entfallen."]),
])
