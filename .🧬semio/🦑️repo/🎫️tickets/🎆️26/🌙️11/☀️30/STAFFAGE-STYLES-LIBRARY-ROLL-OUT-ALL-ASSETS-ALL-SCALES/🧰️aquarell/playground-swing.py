"""🛝 A pale zinc swing frame with dark blue chains and a flexible rubber seat."""
from ra33_joinery import pages,pool,board
INK={"frame":("steel-galvanised","ultramarine-pale",.85),"shade":("steel-galvanised","ultramarine",.74),"feet":("aluminium","yellow-ochre-pale",.82),"seat":("rubber","sepia",.82)}
def paint(p,r,links,nuts):
    for side,z in [("near",-.875),("far",.875)]:
        for name,x in [("left",0),("right",2)]:
            b="leg-"+name
            board(p,name+side+"-plate",b,"feet",2,x-.09,x+.09,0,.013,z-.05,z+.05)
            p.branch(name+side+"-rake",b,"shade" if x==2 else "frame",2.5,(x,.014,z,r),(x+( .245 if x==0 else -.245),.60,z,r),(1,2.397,z,r))
            if nuts:p.dab(name+side+"-anchor",b,"shade",2.8,(x+.051,.016,z),(.011,.005,.011))
        p.branch(side+"-brace","brace","frame",2.7,(.275,.60,z,.022),(1.725,.60,z,.022))
    p.branch("top-beam","beam","frame",3,(1,2.45,-.950,.051),(1,2.45,.950,.051))
    for name,z in [("left",.250),("right",-.250)]:
        b="chain-"+name
        p.branch(name+"-chain",b,"shade",3.3,(1,2.395,z,r*.32),(1,1.688,z*.966,r*.27),(1,.465,z*.83,r*.32))
        for j,y in enumerate(links):
            w=z*(.829+.171*(y-.463)/1.902)
            p.dab(name+"-link"+str(j),b,"feet",3.4,(1,y,w),(.011,.019,.008))
    board(p,"rubber-seat","seat","seat",4,.945,1.055,.416,.456,-.225,.225)
    pool(p,{n+"-link"+str(j) for n in ["left","right"] for j in range(len(links))})
pages("🪑️objects/playground-swing","ground",INK,[["Galvanised A-frame swing with blue chain drops.","Verzinkte A-Rahmen-Schaukel mit blauen Kettenzügen."],["Two chain ends share a narrow rubber seat between the high end frames.","Zwei Kettenenden tragen einen schmalen Gummisitz zwischen hohen Stirnrahmen."]],[1,0,0.94,0.8,0],[
    (lambda p:paint(p,.030,[.72,1.09,1.54,1.91],True),0.025,["Four link glints and four plate anchors.","Vier Kettenreflexe und vier Plattenanker."],["Individual links merge in the long chains.","Einzelglieder gehen in den Ketten auf."]),
    (lambda p:paint(p,.033,[.82,1.77],False),0.048,["Two light chain marks.","Zwei helle Kettenmarken."],["Footplate anchors disappear.","Plattenanker entfallen."]),
    (lambda p:paint(p,.039,[1.44],False),0.09,["A single chain glint per side.","Ein Kettenreflex je Seite."],["Small fittings disappear.","Kleine Beschläge entfallen."]),
    (lambda p:paint(p,.048,[],False),0.165,["Two dark hanging lines bracket the seat.","Zwei dunkle Hängelinien fassen den Sitz."],["Link glints disappear.","Kettenreflexe entfallen."]),
])
