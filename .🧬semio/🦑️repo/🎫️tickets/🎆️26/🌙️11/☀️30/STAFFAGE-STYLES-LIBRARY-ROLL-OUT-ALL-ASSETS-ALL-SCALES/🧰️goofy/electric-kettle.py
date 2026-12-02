"""🎨 A blue kettle sits on a dark power base with a forward lip, a cherry switch and a curved handle."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/electric-kettle",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    k.egg("power-base","base","shade","pp-plastic","y",[(0,0,.080,.083),(.009,0,.086,.089),(.029,0,.081,.084)])
    k.egg("jug","body","sky","stainless","y",[(.030,0,.074,.077),(.046,0,.086,.089),(.128,-.003,.083,.087),(.180,-.007,.071,.074),(.205,-.002,.067,.067)])
    k.egg("lip","body","cream","stainless","y",[(.171,-.052,.024,.044),(.191,-.066,.028,.042),(.21,-.073,.024,.036)])
    for j,(p,q) in enumerate([((.061,.188,0),(.106,.182,0)),((.106,.182,0),(.12,.153,0)),((.12,.153,0),(.115,.093,0)),((.115,.093,0),(.065,.067,0))]):bar("handle-"+str(j),"handle","shade","pp-plastic",p,q,pick(.011,.013,.014,.015))
    bead("switch","switch","cherry","pp-plastic",(.119,.098,0),(.014,.007,.012))
    k.egg("lid","lid","cream","pp-plastic","y",[(.205,-.001,.067,.065),(.214,-.001,.060,.060),(.219,.002,.035,.038)])
    bead("button","lid","shade","pp-plastic",(.019,.219,0),(.012,.004,.014))
    bead("sight-glass","body","cream","pp-plastic",(.008,.123,-.083),(.014,pick(.043,.04,.039,.037),.005))
    bead("level","water","sky","water",(.008,.107,-.087),(.010,.022,.003))
    k.publish("A blue kettle sits on a dark power base with a forward lip, a cherry switch and a curved handle.","Ein blauer Wasserkocher sitzt auf dunklem Sockel mit Ausgießer, rotem Schalter und gebogenem Griff.",[["Narrow sight glass and measured water.","Schmales Sichtfenster mit Wasserstand."],["A shorter water window.","Ein kürzeres Wasserfenster."],["A thicker grip.","Ein kräftiger Griff."],["Broad handle and short sight glass.","Breiter Griff und kurzes Sichtfenster."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
