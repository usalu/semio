"""🧊 Twin plate radiator with a projecting control"""
from plant_studio import Plant
s=Plant("panel-radiator","painted-steel","brass","🧱️components")
s.cut("""
crystal radiator rear-panel D|.019 .053 .108 .710 -.498 .501 .013 .15|.019 .053 .108 .710 -.498 .501 .017 .15|.019 .053 .108 .710 -.498 .501 .021 .15|.019 .053 .108 .710 -.498 .501 .025 .15
crystal radiator emitter H|.074 .137 .113 .70 -.501 .501 .016 .17|.074 .137 .113 .70 -.501 .501 .021 .17|.074 .137 .113 .70 -.501 .501 .025 .17|.074 .137 .113 .70 -.501 .501 .03 .17
crystal radiator header L|.028 .128 .658 .709 -.48 .507 .012 .16|.028 .128 .658 .709 -.48 .501 .012 .16|.028 .128 .658 .709 -.48 .501 .012 .16|.028 .128 .658 .709 -.48 .501 .012 .16
crystal radiator lower-feed D|0 .077 0 .139 -.433 -.388 .011 .18|0 .077 0 .139 -.433 -.388 .011 .18|0 .077 0 .139 -.433 -.388 .011 .18|0 .077 0 .139 -.433 -.388 .011 .18
crystal radiator return D|0 .077 0 .135 .386 .435 .011 .18|0 .077 0 .135 .386 .435 .011 .18|0 .077 0 .135 .386 .435 .011 .18|0 .077 0 .135 .386 .435 .011 .18
crystal valve-head control C|.059 .111 .634 .686 -.595 -.497 .011 .18|.059 .111 .634 .686 -.595 -.497 .011 .18|.059 .111 .634 .686 -.595 -.497 .011 .18|.059 .111 .634 .686 -.595 -.497 .011 .18
""")
s.finish(["Twin plate radiator with a projecting control","Zweiplattenheizkörper mit vorstehendem Regler","Two broad panels span above short floor connections","Zwei breite Platten über kurzen Bodenanschlüssen"],[["Separate panels","Getrennte Platten","Fin grooves","Rippennuten"],["Visible upper header","Sichtbarer oberer Sammler","Valve thread","Ventilgewinde"],["Wider panel edges","Breitere Plattenkanten","Bleed screw","Entlüftungsschraube"],["Heavy end cap","Kräftige Endkappe","Stamped marks","Prägemarken"]])
