"""🚲 Galvanised bicycle hoop with indigo pools under its curved shoulders."""
from ra33_joinery import pages,pool
INK={"zinc":("galv-steel","ultramarine-pale",.85),"pool":("galv-steel","ultramarine",.74),"light":("galv-steel","paper",.95)}
def paint(p,width,r,bands):
    for name,i in [("left",-1),("right",1)]:
        x=i*.351;b="leg-"+name
        p.cloud(name+"-post",b,"zinc",2,(x,0,0,.024,width),(x,.597,0,.024,width))
        p.branch(name+"-bend","bend-"+name,"zinc",3,(x,.596,0,r),(i*.341,.657,0,r),(i*.309,.710,0,r),(i*.251,.757,0,r),(i*.172,.776,0,r))
        for j,(lo,hi) in enumerate(bands):p.cloud(name+"-band"+str(j),b,"light",3.3,(x,lo,0,.0241,width+.0001),(x,hi,0,.0241,width+.0001))
    p.branch("crown","top-rail","zinc",3,(-.172,.776,0,r),(.175,.776,0,r))
    p.branch("locking-rail","crossbar","pool",2.5,(-.350,.400,0,r),(.350,.400,0,r))
    pool(p,{n+"-band"+str(j) for n in ["left","right"] for j in range(len(bands))})
pages("🪑️objects/bicycle-stand","stand",INK,[["Pale galvanised parking hoop with a blue cross rail.","Heller verzinkter Fahrradbügel mit blauem Querholm."],["Two uprights sweep into a short level crown.","Zwei Ständer schwingen in einen kurzen waagerechten Scheitel."]],[0,0,0.345,0.024,0],[
    (lambda p:paint(p,.024,.024,[(.47,.509),(.532,.55)]),0.025,["Two pale bands per upright.","Zwei helle Bänder je Ständer."],["Fine zinc crystals disappear.","Feine Zinkkristalle entfallen."]),
    (lambda p:paint(p,.024,.024,[(.473,.530)]),0.048,["One broad white band.","Ein breites weißes Band."],["Separate reflections merge.","Einzelne Reflexe gehen auf."]),
    (lambda p:paint(p,.024,.024,[]),0.09,["Two bent shoulders and a pooled rail.","Zwei gebogene Schultern und ein dunkler Holm."],["The bands disappear.","Die Bänder entfallen."]),
    (lambda p:paint(p,.031,.024,[]),0.165,["Wider feet retain the slender hoop.","Breitere Füße tragen den schlanken Bügel."],["Weld detail disappears.","Schweißdetails entfallen."]),
])
