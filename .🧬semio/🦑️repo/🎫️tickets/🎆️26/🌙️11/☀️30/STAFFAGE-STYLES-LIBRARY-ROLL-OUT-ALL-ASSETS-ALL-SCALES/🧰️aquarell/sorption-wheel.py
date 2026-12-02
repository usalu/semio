"""🎨 Rotary sorption wheel with a sector divider."""
from garden import draw

PALETTE = {
    "rim": ("galvanised-steel", "neutral-tint-pale", .8),
    "matrix": ("silica-gel", "yellow-ochre-pale", .8),
    "band": ("painted-steel", "shadow-blue", .8),
}


def scale50(p):
    p.branch("rim", "casing", "rim", 3, (0, 0.31, -0.11, 0.31), (0, 0.31, 0.11, 0.31))
    p.branch("matrix", "rotor", "matrix", 4, (0, 0.31, -0.112, 0.284), (0, 0.31, 0.112, 0.284))
    p.branch("hub", "rotor", "band", 6, (0, 0.31, -0.115, 0.037), (0, 0.31, 0.115, 0.037))
    p.branch("spoke-minus-0p1140", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (0.28, 0.31, -0.114, 0.004))
    p.branch("spoke-minus-0p1141", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (0.24249, 0.45, -0.114, 0.004))
    p.branch("spoke-minus-0p1142", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (0.14, 0.55249, -0.114, 0.004))
    p.branch("spoke-minus-0p1143", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (0, 0.59, -0.114, 0.004))
    p.branch("spoke-minus-0p1144", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (-0.14, 0.55249, -0.114, 0.004))
    p.branch("spoke-minus-0p1145", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (-0.24249, 0.45, -0.114, 0.004))
    p.branch("spoke-minus-0p1146", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (-0.28, 0.31, -0.114, 0.004))
    p.branch("spoke-minus-0p1147", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (-0.24249, 0.17, -0.114, 0.004))
    p.branch("spoke-minus-0p1148", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (-0.14, 0.06751, -0.114, 0.004))
    p.branch("spoke-minus-0p1149", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (0, 0.03, -0.114, 0.004))
    p.branch("spoke-minus-0p11410", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (0.14, 0.06751, -0.114, 0.004))
    p.branch("spoke-minus-0p11411", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (0.24249, 0.17, -0.114, 0.004))
    p.branch("spoke-0p1140", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (0.28, 0.31, 0.114, 0.004))
    p.branch("spoke-0p1141", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (0.24249, 0.45, 0.114, 0.004))
    p.branch("spoke-0p1142", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (0.14, 0.55249, 0.114, 0.004))
    p.branch("spoke-0p1143", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (0, 0.59, 0.114, 0.004))
    p.branch("spoke-0p1144", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (-0.14, 0.55249, 0.114, 0.004))
    p.branch("spoke-0p1145", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (-0.24249, 0.45, 0.114, 0.004))
    p.branch("spoke-0p1146", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (-0.28, 0.31, 0.114, 0.004))
    p.branch("spoke-0p1147", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (-0.24249, 0.17, 0.114, 0.004))
    p.branch("spoke-0p1148", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (-0.14, 0.06751, 0.114, 0.004))
    p.branch("spoke-0p1149", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (0, 0.03, 0.114, 0.004))
    p.branch("spoke-0p11410", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (0.14, 0.06751, 0.114, 0.004))
    p.branch("spoke-0p11411", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (0.24249, 0.17, 0.114, 0.004))
    p.branch("sector-0p102", "seal", "band", 7, (0.022, 0.31, -0.115, 0.008), (0.207, 0.102, -0.115, 0.008))
    p.branch("sector-0p518", "seal", "band", 7, (0.022, 0.31, -0.115, 0.008), (0.207, 0.518, -0.115, 0.008))


def scale100(p):
    p.branch("rim", "casing", "rim", 3, (0, 0.31, -0.11, 0.31), (0, 0.31, 0.11, 0.31))
    p.branch("matrix", "rotor", "matrix", 4, (0, 0.31, -0.112, 0.284), (0, 0.31, 0.112, 0.284))
    p.branch("hub", "rotor", "band", 6, (0, 0.31, -0.115, 0.037), (0, 0.31, 0.115, 0.037))
    p.branch("spoke-minus-0p1140", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (0.28, 0.31, -0.114, 0.004))
    p.branch("spoke-minus-0p1141", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (0.22652, 0.47458, -0.114, 0.004))
    p.branch("spoke-minus-0p1142", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (0.08652, 0.5763, -0.114, 0.004))
    p.branch("spoke-minus-0p1143", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (-0.08652, 0.5763, -0.114, 0.004))
    p.branch("spoke-minus-0p1144", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (-0.22652, 0.47458, -0.114, 0.004))
    p.branch("spoke-minus-0p1145", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (-0.28, 0.31, -0.114, 0.004))
    p.branch("spoke-minus-0p1146", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (-0.22652, 0.14542, -0.114, 0.004))
    p.branch("spoke-minus-0p1147", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (-0.08652, 0.0437, -0.114, 0.004))
    p.branch("spoke-minus-0p1148", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (0.08652, 0.0437, -0.114, 0.004))
    p.branch("spoke-minus-0p1149", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (0.22652, 0.14542, -0.114, 0.004))
    p.branch("spoke-0p1140", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (0.28, 0.31, 0.114, 0.004))
    p.branch("spoke-0p1141", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (0.22652, 0.47458, 0.114, 0.004))
    p.branch("spoke-0p1142", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (0.08652, 0.5763, 0.114, 0.004))
    p.branch("spoke-0p1143", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (-0.08652, 0.5763, 0.114, 0.004))
    p.branch("spoke-0p1144", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (-0.22652, 0.47458, 0.114, 0.004))
    p.branch("spoke-0p1145", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (-0.28, 0.31, 0.114, 0.004))
    p.branch("spoke-0p1146", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (-0.22652, 0.14542, 0.114, 0.004))
    p.branch("spoke-0p1147", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (-0.08652, 0.0437, 0.114, 0.004))
    p.branch("spoke-0p1148", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (0.08652, 0.0437, 0.114, 0.004))
    p.branch("spoke-0p1149", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (0.22652, 0.14542, 0.114, 0.004))
    p.branch("sector-0p102", "seal", "band", 7, (0.022, 0.31, -0.115, 0.008), (0.207, 0.102, -0.115, 0.008))
    p.branch("sector-0p518", "seal", "band", 7, (0.022, 0.31, -0.115, 0.008), (0.207, 0.518, -0.115, 0.008))


def scale200(p):
    p.branch("rim", "casing", "rim", 3, (0, 0.31, -0.11, 0.31), (0, 0.31, 0.11, 0.31))
    p.branch("matrix", "rotor", "matrix", 4, (0, 0.31, -0.112, 0.284), (0, 0.31, 0.112, 0.284))
    p.branch("hub", "rotor", "band", 6, (0, 0.31, -0.115, 0.037), (0, 0.31, 0.115, 0.037))
    p.branch("spoke-minus-0p1140", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (0.28, 0.31, -0.114, 0.004))
    p.branch("spoke-minus-0p1141", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (0.19799, 0.50799, -0.114, 0.004))
    p.branch("spoke-minus-0p1142", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (0, 0.59, -0.114, 0.004))
    p.branch("spoke-minus-0p1143", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (-0.19799, 0.50799, -0.114, 0.004))
    p.branch("spoke-minus-0p1144", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (-0.28, 0.31, -0.114, 0.004))
    p.branch("spoke-minus-0p1145", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (-0.19799, 0.11201, -0.114, 0.004))
    p.branch("spoke-minus-0p1146", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (0, 0.03, -0.114, 0.004))
    p.branch("spoke-minus-0p1147", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (0.19799, 0.11201, -0.114, 0.004))
    p.branch("spoke-0p1140", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (0.28, 0.31, 0.114, 0.004))
    p.branch("spoke-0p1141", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (0.19799, 0.50799, 0.114, 0.004))
    p.branch("spoke-0p1142", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (0, 0.59, 0.114, 0.004))
    p.branch("spoke-0p1143", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (-0.19799, 0.50799, 0.114, 0.004))
    p.branch("spoke-0p1144", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (-0.28, 0.31, 0.114, 0.004))
    p.branch("spoke-0p1145", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (-0.19799, 0.11201, 0.114, 0.004))
    p.branch("spoke-0p1146", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (0, 0.03, 0.114, 0.004))
    p.branch("spoke-0p1147", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (0.19799, 0.11201, 0.114, 0.004))
    p.branch("sector-0p102", "seal", "band", 7, (0.022, 0.31, -0.115, 0.008), (0.207, 0.102, -0.115, 0.008))
    p.branch("sector-0p518", "seal", "band", 7, (0.022, 0.31, -0.115, 0.008), (0.207, 0.518, -0.115, 0.008))


def scale500(p):
    p.branch("rim", "casing", "rim", 3, (0, 0.31, -0.11, 0.31), (0, 0.31, 0.11, 0.31))
    p.branch("matrix", "rotor", "matrix", 4, (0, 0.31, -0.112, 0.284), (0, 0.31, 0.112, 0.284))
    p.branch("hub", "rotor", "band", 6, (0, 0.31, -0.115, 0.037), (0, 0.31, 0.115, 0.037))
    p.branch("spoke-minus-0p1140", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (0.28, 0.31, -0.114, 0.004))
    p.branch("spoke-minus-0p1141", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (0.14, 0.55249, -0.114, 0.004))
    p.branch("spoke-minus-0p1142", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (-0.14, 0.55249, -0.114, 0.004))
    p.branch("spoke-minus-0p1143", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (-0.28, 0.31, -0.114, 0.004))
    p.branch("spoke-minus-0p1144", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (-0.14, 0.06751, -0.114, 0.004))
    p.branch("spoke-minus-0p1145", "rotor", "rim", 5, (0, 0.31, -0.114, 0.004), (0.14, 0.06751, -0.114, 0.004))
    p.branch("spoke-0p1140", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (0.28, 0.31, 0.114, 0.004))
    p.branch("spoke-0p1141", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (0.14, 0.55249, 0.114, 0.004))
    p.branch("spoke-0p1142", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (-0.14, 0.55249, 0.114, 0.004))
    p.branch("spoke-0p1143", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (-0.28, 0.31, 0.114, 0.004))
    p.branch("spoke-0p1144", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (-0.14, 0.06751, 0.114, 0.004))
    p.branch("spoke-0p1145", "rotor", "rim", 5, (0, 0.31, 0.114, 0.004), (0.14, 0.06751, 0.114, 0.004))
    p.branch("sector-0p102", "seal", "band", 7, (0.022, 0.31, -0.115, 0.008), (0.207, 0.102, -0.115, 0.008))
    p.branch("sector-0p518", "seal", "band", 7, (0.022, 0.31, -0.115, 0.008), (0.207, 0.518, -0.115, 0.008))


draw("🏗️machinery/sorption-wheel", "casing", PALETTE, [["Rotary sorption wheel with a sector divider","Sorptionsrad mit Sektortrennung"],["Circular honeycomb rotor inside a thin steel band","Runder Wabenrotor in dünnem Stahlring"]], [
    (50, scale50, [0,0,0.31,0.11,0.004], ["Hub, spokes and sector seal","Nabe, Speichen und Sektordichtung"], ["Fine honeycomb channels","Feine Wabenkanäle"]),
    (100, scale100, [0,0,0.31,0.11,0.004], ["Pale matrix behind radial bars","Helle Matrix hinter Radialstäben"], ["Fine honeycomb channels","Feine Wabenkanäle"]),
    (200, scale200, [0,0,0.31,0.11,0.004], ["Round rotor with offset sector","Runder Rotor mit seitlichem Sektor"], ["Fine honeycomb channels","Feine Wabenkanäle"]),
    (500, scale500, [0,0,0.31,0.11,0.004], ["Upright wheel","Stehendes Rad"], ["Fine honeycomb channels","Feine Wabenkanäle"]),
])
