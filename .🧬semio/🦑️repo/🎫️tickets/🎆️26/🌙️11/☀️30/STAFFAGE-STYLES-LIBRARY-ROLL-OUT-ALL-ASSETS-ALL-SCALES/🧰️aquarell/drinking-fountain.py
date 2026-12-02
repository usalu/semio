"""⛲ Cast green iron drinking fountain with a cool steel basin and a clear arc of water."""
from math import cos,sin,pi
from ra41_spun import pages,pool,spin
INK={"iron":("cast-iron","sap-green-pale",.86),"pool":("cast-iron","sap-green",.78),"steel":("stainless-basin","ultramarine-pale",.86),"dark":("stainless-basin","ultramarine",.74),"chrome":("chrome-brass","ultramarine-pale",.87),"water":("water","ultramarine",.60)}
def paint(p,n,drips,cap):
    spin(p,"cast-pedestal","pedestal","iron",2,[(0,0),(0,.184),(.013,.199),(.035,.197),(.064,.155),(.102,.132),(.149,.118),(.302,.112),(.345,.117),(.391,.096),(.439,.083),(.649,.084),(.701,.098),(.749,.096),(.797,.120),(.810,.12),(.810,0)])
    for j in range(n):
        t=2*pi*j/n
        p.branch("cast-flute"+str(j),"pedestal","pool",2.4,(.083*cos(t),.424,.083*sin(t),.004),(.082*cos(t),.498,.082*sin(t),.007),(.083*cos(t),.648,.083*sin(t),.004))
    spin(p,"spun-basin","basin","steel",3,[(.792,0),(.792,.032),(.803,.074),(.829,.126),(.861,.169),(.891,.196),(.899,.199),(.899,.186),(.870,.165),(.841,.121),(.816,.066),(.809,0)])
    p.dab("drain","basin","dark",3.3,(0,.811,0),(.028,.004,.027))
    p.branch("bubbler-arm","bubbler","chrome",4,(-.102,.839,0,.014),(-.102,.916,0,.014),(-.089,.960,0,.014),(-.067,.984,0,.016),(-.043,.983,0,.015),(-.012,.956,0,.014))
    p.branch("jet","jet","water",4.4,(-.003,.953,0,.004),(.019,.928,0,.005),(.038,.886,0,.005),(.056,.809,0,.003))
    p.dab("button","button","dark",3.2,(.107,.735,0),(.015,.020,.019))
    for j,(x,z) in enumerate(drips):p.dab("droplet"+str(j),"jet","water",4.5,(x,.813,z),(.004,.006,.004))
    if cap:spin(p,"wet-capital","pedestal","pool",2.7,[(.689,.095),(.701,.102),(.709,.102),(.717,.091)])
    pool(p,{"wet-capital",*["cast-flute"+str(j) for j in range(n)]})
pages("🪑️objects/drinking-fountain","pedestal",INK,[["Green cast-iron pedestal with an open blue-grey drinking bowl.","Grüne Gusssäule mit offener blaugrauer Trinkschale."],["A curved bubbler directs a thin stream toward the drain.","Ein gebogener Auslauf richtet einen dünnen Strahl auf den Ablauf."]],[0,0,0.18,0.16,0],[
    (lambda p:paint(p,7,[(.049,.011),(.063,-.008)],True),0.025,["Seven flute strokes and two water drops.","Sieben Kannelurstriche und zwei Tropfen."],["Cast pores disappear.","Gussporen entfallen."]),
    (lambda p:paint(p,4,[(.054,.008)],True),0.048,["Four flutes and one droplet.","Vier Kanneluren und ein Tropfen."],["Fine rim scratches disappear.","Feine Randkratzer entfallen."]),
    (lambda p:paint(p,2,[],False),0.09,["Two wet flutes model the shaft.","Zwei feuchte Kanneluren zeichnen den Schaft."],["Small droplets disappear.","Kleine Tropfen entfallen."]),
    (lambda p:paint(p,1,[],False),0.165,["One shadow stroke under the open bowl.","Ein Schattenstrich unter der offenen Schale."],["Separate cast rings merge.","Einzelne Gussringe gehen auf."]),
])
