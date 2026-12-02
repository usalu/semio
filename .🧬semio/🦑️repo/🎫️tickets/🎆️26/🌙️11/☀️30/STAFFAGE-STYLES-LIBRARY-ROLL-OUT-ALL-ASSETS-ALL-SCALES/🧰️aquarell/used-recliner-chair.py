"""🛋️ Worn tobacco-coloured recliner on a blue removal blanket."""
from ra33_joinery import pages,pool,board
INK={"hide":("pvc-faux-leather","burnt-sienna-pale",.89),"pool":("pvc-faux-leather","burnt-sienna",.80),"light":("pvc-faux-leather","yellow-ochre-pale",.85),"steel":("steel-black","sepia",.82),"felt":("moving-blanket","ultramarine-pale",.70)}
def paint(p,tufts,arms,handle):
    board(p,"removal-pad","blanket","felt",1,-.04,.96,0,.020,-.45,.45)
    board(p,"underslung-frame","frame","steel",2,.17,.80,.08,.381,-.26,.26)
    for name,z in [("near",-.345),("far",.345)]:
        board(p,name+"-flank","frame","hide",2.5,.025,.914,.050,.54,z-.085,z+.085)
        p.cloud(name+"-rolled-arm","frame","pool" if z<0 else "hide",3,(.470,.492,z,.418,.072,7),(.47,.559,z,.449,.087,7),(.466,.632,z,.413,.066,5))
        if arms:p.branch(name+"-light","frame","light",3.3,(.184,.626,z,.008),(.441,.633,z-.008,.011),(.723,.626,z,.006))
    p.cloud("seat-cushion","seat","light",4,(.615,.380,0,.26,.23,5),(.616,.42,0,.287,.262,6),(.614,.485,0,.267,.249,5))
    p.cloud("back-cushion","back","hide",3.7,(.216,.401,0,.071,.241,6),(.219,.527,0,.107,.253,6),(.129,.815,0,.096,.254,6),(.091,1.005,0,.081,.235,5),(.098,1.029,0,.050,.206,4))
    for j,z in enumerate(tufts):p.dab("back-tuft"+str(j),"back","pool",4.4,(.215,.758,z),(.011,.019,.016))
    board(p,"footrest-panel","footrest","hide",3,.798,.856,.076,.353,-.244,.244)
    p.branch("extension-link","link","steel",2.7,(.777,.145,0,.012),(.825,.32,0,.016))
    if handle:p.branch("release-lever","lever","steel",4.4,(.604,.385,-.428,.012),(.727,.458,-.431,.016))
    pool(p,{"near-light","far-light",*["back-tuft"+str(j) for j in range(len(tufts))]})
pages("used-recliner-chair","ground",INK,[["Tobacco-coloured reclining armchair on a pale blue blanket.","Tabakfarbener Ruhesessel auf hellblauer Decke."],["A padded back and separate footrest pivot inside broad rolled arms.","Polsterlehne und einzelne Fußstütze schwenken zwischen breiten gerollten Armlehnen."]],[0.46,0,0.45,0.39,0],[
    (lambda p:paint(p,[-.13,0,.13],True,True),0.025,["Three back tufts and light on both arm rolls.","Drei Heftungen und Licht auf beiden Armrollen."],["Fine checks disappear.","Feine Risse entfallen."]),
    (lambda p:paint(p,[-.10,.10],False,True),0.048,["Two tufts remain.","Zwei Heftungen bleiben."],["Arm highlights disappear.","Armlichter entfallen."]),
    (lambda p:paint(p,[0],False,True),0.09,["A single tuft marks the back.","Eine Heftung zeichnet die Lehne."],["The seam rows disappear.","Nahtreihen entfallen."]),
    (lambda p:paint(p,[],False,False),0.165,["One dark arm outlines the pale cushion.","Ein dunkler Arm zeichnet das helle Kissen."],["Release lever and tufts disappear.","Hebel und Heftungen entfallen."]),
])
