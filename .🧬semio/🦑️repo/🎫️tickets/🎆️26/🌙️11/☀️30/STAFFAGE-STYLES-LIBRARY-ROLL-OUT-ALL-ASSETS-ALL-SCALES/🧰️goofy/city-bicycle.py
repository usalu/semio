"""🎨 A red step-through city bicycle has swept handlebars, pale spokes and a rear parcel rack."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🚜️vehicles/city-bicycle",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for s,x,h in [("r",-.58,.345),("f",.56,.345)]:
        wheel="wheel-"+s
        count=pick(20,16,12,10);radius=pick(.021,.024,.027,.031)
        for j in range(count):
            a=2*pi*j/count-pi/2;b=a+2*pi/count
            bar("tyre-"+s+str(j),wheel,"ink","rubber",(x+(.345-radius)*cos(a),h+(.345-radius)*sin(a),0),(x+(.345-radius)*cos(b),h+(.345-radius)*sin(b),0),radius)
        for j in range(pick(10,8,6,4)):
            a=2*pi*j/pick(10,8,6,4)+.17
            bar("spoke-"+s+str(j),wheel,"cream","alloy",(x,h,0),(x+.315*cos(a),h+.315*sin(a),0),pick(.006,.008,.010,.015))
        bead("hub-"+s,wheel,"shade","chrome",(x,h,0),(.049,.05,.07))
    for j,(p,q) in enumerate([((-.58,.345,0),(-.1,.30,0)),((-.58,.345,0),(-.24,.806,0)),((-.24,.806,0),(-.1,.30,0)),((-.10,.30,0),(.068,.342,0)),((.068,.342,0),(.344,.82,0)),((-.207,.675,0),(.025,.457,0)),((.025,.457,0),(.316,.804,0))]):
        bar("tube-"+str(j),"frame","cherry","paint",p,q,pick(.021,.024,.027,.033))
    for side in (-1,1):
        bar("tine-"+("right" if side<0 else "left"),"steer","cherry","paint",(.336,.822,.035*side),(.56,.345,.051*side),.019,.016)
        bar("rack-stay-"+("right" if side<0 else "left"),"frame","shade","alloy",(-.58,.346,.058*side),(-.72,.714,.076*side),.012)
    box("rack","frame","shade","alloy",-.685,.721,0,.248,.021,.085)
    bar("seatpost","frame","cream","chrome",(-.235,.791,0),(-.274,.927,0),.02)
    bead("saddle","frame","shade","saddle-skin",(-.273,.937,0),(.13,.04,.084))
    bar("head-tube","frame","cherry","paint",(.346,.809,0),(.302,.932,0),pick(.029,.031,.034,.038))
    bar("stem","steer","cream","chrome",(.306,.923,0),(.34,1.043,0),.023)
    for s in (-1,1):
        bar("sweep-"+("right" if s<0 else "left"),"steer","cream","chrome",(.34,1.043,0),(.303,1.071,s*.23),.019)
        bar("grip-"+("right" if s<0 else "left"),"steer","ink","rubber",(.303,1.071,s*.23),(.22,1.073,s*.291),.021)
    bead("ring","crank","shade","alloy",(-.1,.30,-.037),(.095,.095,.026))
    for s,x,z in [("n",.07,-.10),("f",-.27,.10)]:
        bar("crank-"+s,"crank","cream","alloy",(-.1,.30,z*.66),(x,.30,z),.015)
        box("pedal-"+s,"pedal-"+s,"ink","plastic",x,.302,z,.052,.016,.051)
    bar("stand","stand","shade","alloy",(-.215,.205,-.025),(-.313,.019,-.213),.014)
    k.publish("A red step-through city bicycle has swept handlebars, pale spokes and a rear parcel rack.","Ein rotes Stadtrad mit tiefem Einstieg trägt geschwungene Lenkerenden, helle Speichen und einen Gepäckträger.",[["Ten crossed spokes per wheel.","Zehn gekreuzte Speichen je Rad."],["Eight spokes.","Acht Speichen."],["Six grouped spokes.","Sechs gruppierte Speichen."],["Four thick spokes and a low entry.","Vier kräftige Speichen und tiefer Einstieg."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
