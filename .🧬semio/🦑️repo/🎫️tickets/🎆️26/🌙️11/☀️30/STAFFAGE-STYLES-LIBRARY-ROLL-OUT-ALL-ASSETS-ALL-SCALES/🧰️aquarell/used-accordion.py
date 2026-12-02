"""🪗 A red accordion in an open, blue-lined travelling case with working bellows."""
from ra33_joinery import pages,pool,board
INK={"case":("case-tolex","ultramarine-pale",.85),"plush":("case-plush","ultramarine",.74),"red":("celluloid","burnt-sienna-pale",.87),"fold":("bellows-card","burnt-sienna",.79),"edge":("bellows-card","yellow-ochre-pale",.85),"keys":("key-plastic","paper",.95),"black":("key-plastic","sepia",.83),"grip":("leather","sepia",.77)}
def paint(p,folds,nkeys,buttons):
    for name,y0,y1 in [("floor",0,.010),("roof",.5,.51)]:board(p,"case-"+name,"case","case",2,-.25,.25,y0,y1,-.110,.135)
    board(p,"plush-back","case","plush",2,-.249,.249,.010,.5,.119,.135)
    for j,x in enumerate([-.244,.244]):board(p,"case-side"+str(j),"case","case",2.5,x-.006,x+.006,.009,.503,-.11,.135)
    board(p,"open-lid","lid","case",2,-.25,.25,.002,.024,-.62,-.11)
    board(p,"lid-lining","lid","plush",2.4,-.23,.23,.023,.027,-.60,-.129)
    p.branch("leather-carry-handle","handle","grip",3,(-.059,.509,.013,.008),(-.055,.536,.013,.009),(.055,.536,.013,.009),(.059,.509,.013,.008))
    board(p,"treble-case","treble","red",3.3,-.18,-.074,.03,.484,-.095,.095)
    board(p,"bass-case","bass","red",3.4,.046,.186,.03,.484,-.095,.095)
    for j,x in enumerate([-.074,-.044,-.014,.016],1):
        b="bellows-"+str(j)
        board(p,b+"-block",b,"fold",3,x,x+.110,.045,.468,-.082,.082)
        for k,t in enumerate(folds):board(p,b+"-ridge"+str(k),b,"edge",3.4,x+t-.003,x+t+.003,.038,.473,-.09,.09)
    board(p,"ivory-keybed","treble","keys",3.8,-.199,-.179,.043,.468,-.088,.004)
    for j in range(nkeys):
        y=.055+j*.392/max(1,nkeys-1)
        board(p,"dark-key"+str(j),"treble","black",4,-.214,-.199,y,y+.009,-.038,.004)
    for j,y in enumerate(buttons):p.dab("bass-key"+str(j),"bass","keys",4,(.19,y,0),(.006,.007,.007))
    p.branch("hand-strap","bass","grip",4,(.188,.07,.058,.007),(.210,.141,.058,.009),(.211,.36,.058,.009),(.188,.430,.058,.007))
pages("🪑️objects/used-accordion","case",INK,[["Warm red accordion and an open blue-lined case.","Warmes rotes Akkordeon und ein offener blau gefütterter Koffer."],["Four bellows sections expand between the keyboard and bass ends.","Vier Balgsegmente öffnen sich zwischen Diskant und Bass."]],[0,-0.22,0.23,0.35,0],[
    (lambda p:paint(p,[.014,.038,.065,.09],17,[.10,.145,.19,.235,.28,.325,.37,.415]),0.025,["Four folds per section and seventeen dark keys.","Vier Falten je Segment und siebzehn dunkle Tasten."],["Individual reed slots disappear.","Einzelne Registerschlitze entfallen."]),
    (lambda p:paint(p,[.021,.052,.082],10,[.11,.18,.25,.32,.39]),0.048,["Three folds and ten keys.","Drei Falten und zehn Tasten."],["Fine grille perforations merge.","Feine Gitterlöcher gehen auf."]),
    (lambda p:paint(p,[.031,.076],6,[.14,.26,.38]),0.09,["Two broad folds and six key marks.","Zwei breite Falten und sechs Tastenmarken."],["Secondary button rows disappear.","Nebenknopfreihen entfallen."]),
    (lambda p:paint(p,[.052],3,[.19,.33]),0.165,["One dark fold per moving section.","Eine dunkle Falte je beweglichem Segment."],["Fine keys merge into three touches.","Feine Tasten gehen in drei Tupfern auf."]),
])
