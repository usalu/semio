"""🎶 Concert harp on a carpeted dolly, with a sweeping neck and detachable cloth cover."""
from math import sin,pi
from ra41_spun import pages,pool,board,sidewash
INK={"deck":("plywood-birch","yellow-ochre-pale",.80),"rubber":("rubber-black","sepia",.78),"red":("maple-lacquer","burnt-sienna-pale",.85),"gold":("gold-leaf-worn","yellow-ochre-pale",.88),"wood":("spruce-varnished","burnt-sienna-pale",.80),"wire":("gut-string","ultramarine-pale",.83),"warm":("wound-string","burnt-sienna",.76),"cloth":("padded-nylon","ultramarine-pale",.78),"patch":("padded-nylon","ultramarine",.73)}
def paint(p,n,patches,grooves):
    board(p,"padded-dolly","trolley","deck",1,-.08,.60,.067,.095,-.25,.25)
    for name,x in [("rear",-.01),("front",.53)]:
        for j,z in enumerate([-.19,.19]):p.dab(name+"-wheel"+str(j),"castors-"+name,"rubber",2,(x,.025,z),(.026,.025,.014))
    p.cloud("pedestal","harp","red",2.5,(.26,.105,0,.291,.212,5),(.26,.143,0,.291,.198,5),(.258,.220,0,.264,.181,5))
    p.cloud("gilt-column","column","gold",3,(.48,.219,0,.061,.061),(.48,.325,0,.038,.038),(.48,1.687,0,.037,.037),(.48,1.755,0,.057,.057),(.48,1.854,0,.075,.075),(.48,1.939,0,.029,.029))
    for j,z in enumerate(grooves):p.branch("flute"+str(j),"column","red",3.3,(.465,.347,z,.003),(.466,1.675,z,.003))
    sidewash(p,"swept-neck","neck","red",3.4,[(-.535,1.611),(-.509,1.688),(-.406,1.728),(-.268,1.713),(-.143,1.676),(.011,1.703),(.156,1.780),(.309,1.873),(.456,1.904),(.469,1.826),(.334,1.781),(.165,1.685),(.009,1.610),(-.15,1.568),(-.31,1.595),(-.448,1.634),(-.501,1.534)],-.025,.025)
    p.cloud("soundbox","soundbox","wood",3.3,(.168,.222,0,.173,.208,4),(.159,.355,0,.167,.224,4),(.013,.62,0,.147,.194,4),(-.165,.95,0,.126,.159,4),(-.344,1.31,0,.09,.107,4),(-.478,1.584,0,.048,.061,4))
    for j in range(n):
        t=j/(n-1);x=.30-.697*t
        p.branch("string"+str(j),"strings","warm" if j%5==0 else "wire",3.6,(x,.447+1.098*t,0,.002),(x,1.8-.18*sin(pi*t)-.174*t,0,.002))
    for tag,z in zip("dcbefga",[.14,.10,.06,-.06,-.10,-.14,-.18]):p.branch("toe-"+tag,"pedal-"+tag,"gold",3,(.20,.176,z,.008),(.004,.168,z,.009),(-.08,.194,z,.011))
    for j,z in enumerate([-.247,.247]):
        p.cloud("cover-cheek"+str(j),"cover","cloth",4.1,(.247,.291,z,.318,.007,12),(.152,.69,z,.409,.007,12),(.038,1.10,z,.521,.007,12),(.003,1.648,z,.556,.007,10),(-.019,1.712,z,.488,.007,10),(.253,1.794,z,.298,.007,8),(.397,1.882,z,.154,.007,8),(.496,1.956,z,.032,.006,8))
        if patches:p.cloud("cover-repair"+str(j),"cover","patch",4.4,(-.155,1.183,z,.047,.008,8),(-.16,1.238,z,.053,.008,8))
    pool(p,{"cover-repair0","cover-repair1",*["flute"+str(j) for j in range(len(grooves))]})
pages("🪑️objects/used-concert-harp","floor",INK,[["Honey and sienna concert harp on its wheeled dolly.","Honig- und siennafarbene Konzertharfe auf einem Rollbrett."],["Seven pedals sit below a gilded column and a long tapered soundbox.","Sieben Pedale liegen unter vergoldeter Säule und langem verjüngtem Resonanzkasten."]],[0.03,0,0.53,0.22,0],[
    (lambda p:paint(p,35,True,[-.025,0,.025]),0.025,["Thirty-five coloured string lines.","Fünfunddreißig farbige Saitenlinien."],["Small tuning pins disappear.","Kleine Stimmwirbel entfallen."]),
    (lambda p:paint(p,22,True,[-.02,.02]),0.048,["Twenty-two separate strings.","Zweiundzwanzig einzelne Saiten."],["Fine column fluting merges.","Feine Kanneluren gehen auf."]),
    (lambda p:paint(p,13,False,[0]),0.09,["Thirteen string strokes.","Dreizehn Saitenstriche."],["Cover patches disappear.","Hüllenflicken entfallen."]),
    (lambda p:paint(p,7,False,[]),0.165,["Seven strokes span the curved neck.","Sieben Striche überspannen den geschwungenen Hals."],["Separate column flutes disappear.","Einzelne Säulenkanneluren entfallen."]),
])
