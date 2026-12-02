"""🚲 Retro cyclist: every number set by hand, one function per scale (world rest metres: x ahead, y up, z left; rear axle at x 0, front axle at x 1.05).

Run: python3 cyclist.py [50 100 200 500]
"""
import sys

from retro_c_kit import Fig, arc, bez, decisions, taper, turn

SLUG, FOLDER = "cyclist", "👤️humans/cyclist"
E, F, P = "elevation", "front", "plan"
NOTES = {"en": "Drawn as a mid-century cycling poster: a burnt-orange step-through frame with mustard mudguards and whitewall tyres, a leaning teal jacket wedge over tapered mustard trousers, dark gloves and pointed shoes, a pebble head under a burnt-orange helmet dome with a dark peak.", "de": "Als Radfahrplakat der Jahrhundertmitte gezeichnet: gebranntoranger Tiefeinsteigerrahmen mit senfgelben Schutzblechen und Weisswandreifen, ein geneigter petrolfarbener Jackenkeil über konischer senfgelber Hose, dunkle Handschuhe und spitze Schuhe, Kieselkopf unter einer gebranntorangen Helmkuppel mit dunklem Schirm."}
TILT = turn("z", -12)


def band(cx, cy, r0, r1, a0, a1, n):
    """🌈 A mudguard: the band between two radii about an axle from a0 to a1 degrees."""
    return arc(cx, cy, r1, r1, a0, a1, n) + list(reversed(arc(cx, cy, r0, r0, a0, a1, n)))


def rider(f, n, steps, flat, face):
    """🚴 Limbs, hips and jacket of one scale; `flat` picks the solid inks, `face` the 1:50 and 1:100 details."""
    teal, mustard = ("teal-flat", "mustard-flat") if flat else ("teal", "mustard")
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        f.turned(f"thigh-{side}", f"thigh-{side}", taper(0.404, 0.081, 0.056 + 0.002 * (4 - n), n=n), "mustard-flat" if flat or n < 4 else "mustard", "stretch-trouser", 1 + d)
        f.turned(f"sleeve-{side}", f"arm-{side}", taper(0.319, 0.05, 0.039 + 0.002 * (4 - n), n=n), "teal-flat" if n < 4 else "teal", "softshell", (0.45 if s > 0 else 6, 5, 5), role="detail")
    f.limb("hips", "pelvis", [(-0.106, 0, 0.097, 0.162, 4), (0.0, 0, 0.101, 0.164, 4), (0.087, 0, 0.095, 0.145, 4)][:: 1 if steps > 2 else 2], mustard, "stretch-trouser", 3)


def s50():
    f = Fig(SLUG, FOLDER, 50)
    for wheel, zf in (("rear-wheel", 0.1), ("front-wheel", 8)):
        w = wheel.split("-")[0]
        f.wheel(f"{w}-tyre", wheel, 0.34, 0.3, -0.02, 0.02, "brown-black", "rubber", (0.5, zf, 0.2), n=36)
        f.wheel(f"{w}-whitewall", wheel, 0.3, 0.272, -0.016, 0.016, "cream", "rubber", (0.51, zf + 0.01, 0.21), role="detail", n=36)
        f.slab(f"{w}-spoke-a", wheel, [(-0.275, -0.007), (0.275, -0.007), (0.275, 0.007), (-0.275, 0.007)], -0.006, 0.006, "brown-black", "steel", (0.52, zf - 0.02, 0.19), role="texture", world=False)
        f.slab(f"{w}-spoke-b", wheel, [(-0.007, -0.275), (0.007, -0.275), (0.007, 0.275), (-0.007, 0.275)], -0.006, 0.006, "brown-black", "steel", (0.52, zf - 0.02, 0.19), role="texture", world=False)
        f.wheel(f"{w}-hub", wheel, 0.036, 0, -0.055, 0.055, "mustard-flat", "steel", (0.53, zf + 0.02, 0.22), n=12)
    f.slab("rear-fender", "frame", band(0.0, 0.34, 0.35, 0.374, 17, 225, 22), -0.03, 0.03, "mustard", "steel", (0.55, 0.15, 0.25))
    f.slab("front-fender", "frame", band(1.05, 0.34, 0.35, 0.374, -38, 168, 22), -0.03, 0.03, "mustard", "steel", (0.55, 8.1, 0.25))
    f.path("tube-down", "frame", [(0.89, 0.76, 0, 0.022), (0.72, 0.5, 0, 0.022), (0.58, 0.37, 0, 0.022), (0.45, 0.305, 0, 0.022)], "burnt-orange-flat", "steel", (0.6, 0.6, 0.3))
    f.path("tube-seat", "frame", [(0.455, 0.3, 0, 0.019), (0.262, 0.9, 0, 0.016)], "burnt-orange-flat", "steel", (0.61, 0.61, 0.31))
    f.path("fork", "frame", [(1.05, 0.34, 0, 0.016), (0.96, 0.52, 0, 0.019), (0.885, 0.7, 0, 0.023), (0.84, 0.93, 0, 0.02), (0.868, 1.0, 0, 0.018)], "burnt-orange-flat", "steel", (0.62, 8.2, 0.32))
    for side, s in (("l", 1), ("r", -1)):
        f.path(f"chainstay-{side}", "frame", [(0.45, 0.3, s * 0.03, 0.013), (0.0, 0.34, s * 0.07, 0.013)], "burnt-orange-flat", "steel", (0.58, 0.58, 0.28), slender=True)
        f.path(f"seatstay-{side}", "frame", [(0.0, 0.34, s * 0.07, 0.011), (0.315, 0.74, s * 0.022, 0.011)], "burnt-orange-flat", "steel", (0.58, 0.58, 0.28), slender=True)
        f.path(f"carrier-leg-{side}", "frame", [(-0.01, 0.36, s * 0.076, 0.007), (-0.07, 0.73, s * 0.066, 0.007)], "brown-black", "steel", (0.57, 0.57, 0.27), slender=True)
        f.path(f"grip-{side}", "frame", [(0.762, 0.984, s * 0.312, 0.021), (0.782, 0.988, s * 0.235, 0.021)], "mustard-flat", "rubber", (5.6, 8.45, 4.95))
    f.slab("carrier", "frame", [(-0.118, 0.727), (0.218, 0.727), (0.218, 0.745), (-0.118, 0.745)], -0.072, 0.072, "brown-black", "steel", (0.59, 0.59, 0.35))
    f.run("saddle", "frame", [(0.16, 0.895, 0.03, 0.095, 3), (0.28, 0.895, 0.03, 0.085, 3), (0.4, 0.89, 0.022, 0.035, 2.5), (0.428, 0.888, 0.012, 0.015, 2)], "brown-black", "leather-saddle", (2.95, 0.7, 2.9))
    f.path("handlebar", "frame", [(0.77, 0.985, 0.3, 0.015), (0.8, 0.992, 0.2, 0.015), (0.868, 1.0, 0.06, 0.015), (0.868, 1.0, -0.06, 0.015), (0.8, 0.992, -0.2, 0.015), (0.77, 0.985, -0.3, 0.015)], "brown-black", "steel", (5.5, 8.4, 4.9))
    f.orb("headlamp", "frame", (0.925, 0.715, 0.0), (0.036, 0.027, 0.027), "mustard-flat", "steel", (0.63, 8.3, 0.33), steps=5)
    f.wheel("chainring", "crank-r", 0.1, 0, -0.075, -0.05, "mustard-flat", "steel", (1.9, 0.62, 0.4), n=20)
    for side, s, z0, z1, p0, p1 in (("l", 1, 0.063, 0.093, 0.085, 0.176), ("r", -1, -0.093, -0.063, -0.176, -0.085)):
        f.slab(f"crank-arm-{side}", f"crank-{side}", [(-0.015, -0.012), (0.18, -0.01), (0.18, 0.01), (-0.015, 0.012)], z0, z1, "brown-black", "steel", (0.3 if s > 0 else 1.95, 0.63, 0.41), world=False)
        f.slab(f"pedal-{side}", f"pedal-{side}", [(-0.05, -0.014), (0.05, -0.014), (0.05, 0.014), (-0.05, 0.014)], p0, p1, "brown-black", "steel", (0.31 if s > 0 else 1.96, 2.4, 0.45), world=False)
    rider(f, 4, 3, False, True)
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.088
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.348, 0.056, 0.036), "mustard", "stretch-trouser", 1.1 + d)
        f.turned(f"sock-{side}", f"shank-{side}", [(0.338, 0), (0.338, 0.027), (0.423, 0.027), (0.423, 0)], "cream", "sock", 1.05 + d, role="detail")
        f.run(f"shoe-{side}", f"foot-{side}", [(0.192, 0.118, 0.04, 0.026, 3), (0.212, 0.122, 0.045, 0.036, 4), (0.255, 0.123, 0.046, 0.043, 4), (0.305, 0.115, 0.038, 0.043, 4), (0.355, 0.103, 0.027, 0.042, 4), (0.384, 0.096, 0.02, 0.041, 4)], "brown-black", "canvas-sneaker", (1.2 + d, 2.5, 0.9), zc=zc)
        f.run(f"shoe-tip-{side}", f"toe-{side}", [(0.38, 0.096, 0.02, 0.041, 4), (0.43, 0.088, 0.012, 0.021, 3), (0.46, 0.081, 0.005, 0.006, 2)], "brown-black", "canvas-sneaker", (1.21 + d, 2.6, 0.91), zc=zc)
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.251, 0.039, 0.03), "teal", "softshell", (0.46 if s > 0 else 6.1, 5.1, 5.1), role="detail")
        f.turned(f"glove-{side}", f"hand-{side}", [(-0.021, 0), (-0.021, 0.029), (0.0, 0.033), (0.048, 0.039), (0.087, 0.031), (0.101, 0.0)], "brown-black", "leather-glove", (0.47 if s > 0 else 6.2, 8.5, 5.2), flat=0.7)
        f.flat(F, f"eye-{side}", "head", arc(s * 0.029, 1.642, 0.009, 0.012, n=10), "brown-black", 6.2)
        f.ball(f"eye-{side}", "head", (0.612, 1.642, s * 0.029), (0.006, 0.012, 0.009), "brown-black", "hair")
    f.limb("jacket", "torso", [(-0.058, 0, 0.092, 0.126, 3.5), (0.145, -0.005, 0.106, 0.155, 3.5), (0.32, -0.01, 0.124, 0.184, 3.5), (0.385, -0.012, 0.116, 0.188, 3.5), (0.43, -0.014, 0.087, 0.164, 3.5), (0.458, -0.014, 0.043, 0.072, 3)], "teal", "softshell", 4)
    f.turned("neck", "neck", [(-0.02, 0), (-0.02, 0.038), (0.115, 0.036), (0.115, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
    f.turned("collar", "neck", [(-0.02, 0.038), (-0.02, 0.078), (0.02, 0.062), (0.038, 0.044), (0.038, 0.038)], "cream", "softshell", (4.4, 4.05, 4.6), role="detail")
    f.orb("head", "head", (0.533, 1.627, 0.0), (0.092, 0.105, 0.073), "cream", "skin", (5, 6, 7), role="detail", rotation=TILT, steps=9)
    f.slab("nose", "head", [(0.618, 1.652), (0.648, 1.612), (0.615, 1.6)], -0.012, 0.012, "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
    f.flat(F, "nose", "head", [(0.0, 1.638), (0.012, 1.6), (-0.008, 1.6)], "cream", 6.15)
    f.orb("hair-tail", "head", (0.42, 1.59, 0.0), (0.038, 0.072, 0.028), "brown-black", "hair", (4.9, 5.8, 6.9), role="detail", rotation=turn("z", 20), steps=5)
    f.limb("helmet", "head", [(0.062, 0.012, 0.126, 0.1, 2.5), (0.097, 0.012, 0.128, 0.102, 2.5), (0.145, 0.012, 0.106, 0.086, 2), (0.172, 0.012, 0.066, 0.055, 2), (0.187, 0.012, 0.024, 0.02, 2)], "burnt-orange", "eps-helmet", (5.2, 6.3, 7.3))
    f.slab("helmet-peak", "head", [(0.625, 1.672), (0.7, 1.652), (0.625, 1.65)], -0.055, 0.055, "brown-black", "eps-helmet", (5.25, 6.35, 7.25))
    f.flat(E, "eye", "head", arc(0.602, 1.642, 0.009, 0.012, n=10), "brown-black", 5.1)
    f.flat(E, "mouth", "head", [(0.59, 1.574), (0.615, 1.58)], "brown-black", 5.1, closed=False, pen=0.13)
    f.flat(F, "mouth", "head", bez((-0.022, 1.574), (-0.01, 1.562), (0.01, 1.562), (0.022, 1.574), 5, last=True), "brown-black", 6.2, closed=False, pen=0.13)
    f.rod("mouth", "head", (0.607, 1.574, -0.018), (0.607, 1.574, 0.018), 0.005, 0.005, "brown-black", "skin")
    f.write(
        decisions(
            ("Mid-century cycling poster: a leaning wedge jacket on tapered legs, a helmet dome with a peak, a step-through frame of round tubes, whitewall tyres with a spoke cross, mudguard bands, a kidney saddle.", "Radfahrplakat der Jahrhundertmitte: geneigter Keil als Jacke auf konischen Beinen, Helmkuppel mit Schirm, Tiefeinsteigerrahmen aus Rundrohren, Weisswandreifen mit Speichenkreuz, Schutzblechbänder, Nierensattel."),
            ("Rider and bicycle as measured: wheelbase 1.05 m, wheels 0.68 m, bar 0.63 m wide at 1.0 m, saddle at 0.92 m; shoulders 0.38 m, waist 0.25 m; limbs taper by a third; tubes 32 to 44 mm, whitewall 28 mm.", "Person und Rad wie gemessen: Radstand 1,05 m, Räder 0,68 m, Lenker 0,63 m breit auf 1,0 m, Sattel auf 0,92 m; Schultern 0,38 m, Taille 0,25 m; die Glieder verjüngen sich um ein Drittel; Rohre 32 bis 44 mm, Weisswand 28 mm."),
            ("Every part is one body that reads the same in all three views and every pose: turned limbs, lofts along pelvis and torso, a helmet dome, round bars for tubes, bar and stays, plates for mudguards, carrier, cranks and pedals, rings and discs for the wheels; each wheel shows its roll by a cross of two spokes.", "Jeder Teil ist ein Körper, der in allen drei Ansichten und jeder Pose gleich gelesen wird: gedrechselte Glieder, Lofts entlang Becken und Oberkörper, Helmkuppel, Rundstäbe für Rohre, Lenker und Streben, Platten für Schutzbleche, Gepäckträger, Kurbeln und Pedale, Ringe und Scheiben für die Räder; jedes Rad zeigt sein Rollen durch ein Kreuz aus zwei Speichen."),
            ("Fingers, ears, helmet vents and straps, chain, brakes, levers, bell, mudguard stays, side stand, tail lamp and all but two spokes per wheel.", "Finger, Ohren, Helmschlitze und Riemen, Kette, Bremsen, Hebel, Klingel, Schutzblechstreben, Seitenständer, Rücklicht und alle bis auf zwei Speichen je Rad."),
        ),
        decisions(
            ("The poster in the round: orange round-tube frame with fork, stays and seat tube, mustard mudguard bands, tyre rings with cream whitewalls, a spoke cross and proud mustard hubs, dark carrier, kidney saddle, bar with mustard grips, lamp bead, chainring disc, cranks and pedals; the rider a leaning teal jacket loft, mustard hips and legs, fist gloves, pointed shoes, pebble head, ponytail, helmet dome with peak.", "Das Plakat als Körper: oranger Rundrohrrahmen mit Gabel, Streben und Sitzrohr, senfgelbe Schutzblechbänder, Reifenringe mit cremefarbener Weisswand, Speichenkreuz und vorstehenden senfgelben Naben, dunkler Gepäckträger, Nierensattel, Lenker mit senfgelben Griffen, Lampenperle, Kettenblattscheibe, Kurbeln und Pedale; die Person ein geneigter petrolfarbener Jacken-Loft, senfgelbe Hüfte und Beine, Fausthandschuhe, spitze Schuhe, Kieselkopf, Pferdeschwanz, Helmkuppel mit Schirm."),
            ("The bodies of the drawing, number for number.", "Die Körper der Zeichnung, Zahl für Zahl."),
            ("Eyes and mouth are beads and a rod; the mudguards are flat bands 60 mm wide; the collar is a turned cone ring.", "Augen und Mund sind Perlen und ein Stab; die Schutzbleche sind flache Bänder von 60 mm Breite; der Kragen ist ein gedrechselter Kegelring."),
            ("Fingers, ears and the chain.", "Finger, Ohren und die Kette."),
        ),
        NOTES,
    )


def s100():
    f = Fig(SLUG, FOLDER, 100)
    for wheel, zf in (("rear-wheel", 0.1), ("front-wheel", 8)):
        w = wheel.split("-")[0]
        f.wheel(f"{w}-tyre", wheel, 0.34, 0.298, -0.02, 0.02, "brown-black", "rubber", (0.5, zf, 0.2), n=24)
        f.wheel(f"{w}-whitewall", wheel, 0.298, 0.266, -0.016, 0.016, "cream", "rubber", (0.51, zf + 0.01, 0.21), role="detail", n=24)
        f.slab(f"{w}-spoke-a", wheel, [(-0.27, -0.01), (0.27, -0.01), (0.27, 0.01), (-0.27, 0.01)], -0.01, 0.01, "brown-black", "steel", (0.52, zf - 0.02, 0.19), role="texture", world=False)
        f.slab(f"{w}-spoke-b", wheel, [(-0.01, -0.27), (0.01, -0.27), (0.01, 0.27), (-0.01, 0.27)], -0.01, 0.01, "brown-black", "steel", (0.52, zf - 0.02, 0.19), role="texture", world=False)
        f.wheel(f"{w}-hub", wheel, 0.038, 0, -0.055, 0.055, "mustard-flat", "steel", (0.53, zf + 0.02, 0.22), n=8)
    f.slab("rear-fender", "frame", band(0.0, 0.34, 0.35, 0.376, 17, 225, 14), -0.03, 0.03, "mustard-flat", "steel", (0.55, 0.15, 0.25))
    f.slab("front-fender", "frame", band(1.05, 0.34, 0.35, 0.376, -38, 168, 14), -0.03, 0.03, "mustard-flat", "steel", (0.55, 8.1, 0.25))
    f.path("tube-down", "frame", [(0.89, 0.76, 0, 0.022), (0.72, 0.5, 0, 0.022), (0.45, 0.305, 0, 0.022)], "burnt-orange-flat", "steel", (0.6, 0.6, 0.3))
    f.path("tube-seat", "frame", [(0.455, 0.3, 0, 0.019), (0.262, 0.9, 0, 0.017)], "burnt-orange-flat", "steel", (0.61, 0.61, 0.31))
    f.path("fork", "frame", [(1.05, 0.34, 0, 0.017), (0.885, 0.7, 0, 0.023), (0.84, 0.93, 0, 0.02), (0.868, 1.0, 0, 0.018)], "burnt-orange-flat", "steel", (0.62, 8.2, 0.32))
    for side, s in (("l", 1), ("r", -1)):
        f.path(f"chainstay-{side}", "frame", [(0.45, 0.3, s * 0.03, 0.013), (0.0, 0.34, s * 0.07, 0.013)], "burnt-orange-flat", "steel", (0.58, 0.58, 0.28), slender=True)
        f.path(f"seatstay-{side}", "frame", [(0.0, 0.34, s * 0.07, 0.012), (0.315, 0.74, s * 0.022, 0.012)], "burnt-orange-flat", "steel", (0.58, 0.58, 0.28), slender=True)
    f.slab("carrier", "frame", [(-0.118, 0.725), (0.218, 0.725), (0.218, 0.747), (-0.118, 0.747)], -0.072, 0.072, "brown-black", "steel", (0.59, 0.59, 0.35))
    f.run("saddle", "frame", [(0.16, 0.895, 0.03, 0.095, 3), (0.28, 0.895, 0.03, 0.085, 3), (0.428, 0.888, 0.016, 0.02, 2)], "brown-black", "leather-saddle", (2.95, 0.7, 2.9))
    f.path("handlebar", "frame", [(0.77, 0.985, 0.31, 0.016), (0.8, 0.992, 0.2, 0.016), (0.868, 1.0, 0.0, 0.016), (0.8, 0.992, -0.2, 0.016), (0.77, 0.985, -0.31, 0.016)], "brown-black", "steel", (5.5, 8.4, 4.9))
    f.orb("headlamp", "frame", (0.925, 0.715, 0.0), (0.036, 0.028, 0.028), "mustard-flat", "steel", (0.63, 8.3, 0.33), steps=3)
    f.wheel("chainring", "crank-r", 0.1, 0, -0.075, -0.05, "mustard-flat", "steel", (1.9, 0.62, 0.4), n=12)
    for side, s, z0, z1, p0, p1 in (("l", 1, 0.063, 0.093, 0.085, 0.176), ("r", -1, -0.093, -0.063, -0.176, -0.085)):
        f.slab(f"crank-arm-{side}", f"crank-{side}", [(-0.015, -0.012), (0.18, -0.011), (0.18, 0.011), (-0.015, 0.012)], z0, z1, "brown-black", "steel", (0.3 if s > 0 else 1.95, 0.63, 0.41), world=False)
        f.slab(f"pedal-{side}", f"pedal-{side}", [(-0.05, -0.015), (0.05, -0.015), (0.05, 0.015), (-0.05, 0.015)], p0, p1, "brown-black", "steel", (0.31 if s > 0 else 1.96, 2.4, 0.45), world=False)
    rider(f, 3, 3, True, True)
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.088
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.348, 0.056, 0.037, n=3), "mustard-flat", "stretch-trouser", 1.1 + d)
        f.turned(f"sock-{side}", f"shank-{side}", [(0.335, 0), (0.335, 0.029), (0.423, 0.029), (0.423, 0)], "cream", "sock", 1.05 + d, role="detail")
        f.run(f"shoe-{side}", f"foot-{side}", [(0.192, 0.12, 0.042, 0.03, 3), (0.255, 0.123, 0.046, 0.043, 4), (0.32, 0.112, 0.035, 0.043, 4), (0.384, 0.098, 0.022, 0.041, 4)], "brown-black", "canvas-sneaker", (1.2 + d, 2.5, 0.9), zc=zc)
        f.run(f"shoe-tip-{side}", f"toe-{side}", [(0.38, 0.098, 0.022, 0.041, 4), (0.46, 0.084, 0.008, 0.012, 2)], "brown-black", "canvas-sneaker", (1.21 + d, 2.6, 0.91), zc=zc)
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.251, 0.041, 0.032, n=3), "teal-flat", "softshell", (0.46 if s > 0 else 6.1, 5.1, 5.1), role="detail")
        f.turned(f"glove-{side}", f"hand-{side}", [(-0.021, 0), (-0.021, 0.031), (0.048, 0.039), (0.101, 0.0)], "brown-black", "leather-glove", (0.47 if s > 0 else 6.2, 8.5, 5.2), flat=0.7)
        f.flat(F, f"eye-{side}", "head", arc(s * 0.029, 1.642, 0.011, 0.013, n=8), "brown-black", 6.2)
        f.ball(f"eye-{side}", "head", (0.61, 1.642, s * 0.029), (0.007, 0.013, 0.011), "brown-black", "hair")
    f.limb("jacket", "torso", [(-0.058, 0, 0.092, 0.126, 3.5), (0.32, -0.01, 0.124, 0.184, 3.5), (0.395, -0.012, 0.114, 0.187, 3.5), (0.458, -0.014, 0.048, 0.082, 3)], "teal", "softshell", 4)
    f.turned("neck", "neck", [(-0.02, 0), (-0.02, 0.038), (0.115, 0.036), (0.115, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
    f.orb("head", "head", (0.533, 1.627, 0.0), (0.092, 0.105, 0.073), "cream", "skin", (5, 6, 7), role="detail", rotation=TILT, steps=7)
    f.slab("nose", "head", [(0.616, 1.655), (0.65, 1.612), (0.613, 1.598)], -0.015, 0.015, "cream", "skin", (5.05, 6.15, 7.05), role="detail", views=(E, P))
    f.orb("hair-tail", "head", (0.42, 1.59, 0.0), (0.038, 0.072, 0.028), "brown-black", "hair", (4.9, 5.8, 6.9), role="detail", rotation=turn("z", 20), steps=3)
    f.limb("helmet", "head", [(0.062, 0.012, 0.126, 0.1, 2.5), (0.097, 0.012, 0.128, 0.102, 2.5), (0.155, 0.012, 0.096, 0.08, 2), (0.187, 0.012, 0.03, 0.025, 2)], "burnt-orange-flat", "eps-helmet", (5.2, 6.3, 7.3))
    f.slab("helmet-peak", "head", [(0.625, 1.676), (0.7, 1.654), (0.625, 1.646)], -0.055, 0.055, "brown-black", "eps-helmet", (5.25, 6.35, 7.25))
    f.flat(E, "eye", "head", arc(0.602, 1.642, 0.011, 0.013, n=8), "brown-black", 5.1)
    f.write(
        decisions(
            ("The cycling poster at half size: leaning wedge jacket, tapered legs, helmet dome with peak, round-tube frame, whitewall tyres with a spoke cross, mudguard bands, kidney saddle.", "Das Radfahrplakat in halber Grösse: geneigter Jackenkeil, konische Beine, Helmkuppel mit Schirm, Rundrohrrahmen, Weisswandreifen mit Speichenkreuz, Schutzblechbänder, Nierensattel."),
            ("Rider and bicycle as measured; spokes drawn 20 mm, stays 24 to 26 mm, whitewall 32 mm and eyes 24 mm so they print.", "Person und Rad wie gemessen; Speichen 20 mm, Streben 24 bis 26 mm, Weisswand 32 mm und Augen 24 mm gezeichnet, damit sie drucken."),
            ("Against 1:50 the grips are merged into the bar, the carrier legs into the carrier, the collar into the jacket; limbs, hips, mudguards and helmet are printed solid without halftone.", "Gegenüber 1:50 sind die Griffe in den Lenker, die Trägerstützen in den Gepäckträger, der Kragen in die Jacke eingerechnet; Glieder, Hüfte, Schutzbleche und Helm sind im Vollton ohne Raster gedruckt."),
            ("Mouth, grips, carrier legs and collar.", "Mund, Griffe, Trägerstützen und Kragen."),
        ),
        decisions(
            ("The half-size poster in the round: round-tube frame, mudguard bands, tyre rings with whitewalls, spoke cross and hubs, carrier plate, saddle, bar, lamp bead, chainring, cranks and pedals; jacket and hip lofts, turned limbs, fist gloves, pointed shoes, head, ponytail, helmet dome with peak.", "Das Plakat halber Grösse als Körper: Rundrohrrahmen, Schutzblechbänder, Reifenringe mit Weisswand, Speichenkreuz und Naben, Trägerplatte, Sattel, Lenker, Lampenperle, Kettenblatt, Kurbeln und Pedale; Jacken- und Hüft-Loft, gedrechselte Glieder, Fausthandschuhe, spitze Schuhe, Kopf, Pferdeschwanz, Helmkuppel mit Schirm."),
            ("The bodies of the 1:100 drawing, number for number.", "Die Körper der Zeichnung 1:100, Zahl für Zahl."),
            ("Fewer stations per tube and loft, three points per ball end; eyes are beads.", "Weniger Stationen je Rohr und Loft, drei Punkte je Kugelende; die Augen sind Perlen."),
            ("Mouth, grips, carrier legs and collar.", "Mund, Griffe, Trägerstützen und Kragen."),
        ),
    )


def s200():
    f = Fig(SLUG, FOLDER, 200)
    for wheel, zf in (("rear-wheel", 0.1), ("front-wheel", 8)):
        w = wheel.split("-")[0]
        f.wheel(f"{w}-tyre", wheel, 0.34, 0.29, -0.02, 0.02, "brown-black", "rubber", (0.5, zf, 0.2), n=16)
        f.wheel(f"{w}-hub", wheel, 0.04, 0, -0.055, 0.055, "mustard-flat", "steel", (0.53, zf + 0.02, 0.22), n=8)
    f.slab("rear-fender", "frame", band(0.0, 0.34, 0.346, 0.384, 17, 225, 8), -0.03, 0.03, "mustard-flat", "steel", (0.55, 0.15, 0.25))
    f.slab("front-fender", "frame", band(1.05, 0.34, 0.346, 0.384, -38, 168, 8), -0.03, 0.03, "mustard-flat", "steel", (0.55, 8.1, 0.25))
    f.path("tube-down", "frame", [(0.89, 0.76, 0, 0.022), (0.72, 0.5, 0, 0.022), (0.45, 0.305, 0, 0.022)], "burnt-orange-flat", "steel", (0.6, 0.6, 0.3))
    f.path("tube-seat", "frame", [(0.455, 0.3, 0, 0.02), (0.262, 0.9, 0, 0.018)], "burnt-orange-flat", "steel", (0.61, 0.61, 0.31))
    f.path("fork", "frame", [(1.05, 0.34, 0, 0.018), (0.885, 0.7, 0, 0.023), (0.84, 0.93, 0, 0.02), (0.868, 1.0, 0, 0.018)], "burnt-orange-flat", "steel", (0.62, 8.2, 0.32))
    f.path("stays", "frame", [(0.45, 0.3, 0, 0.018), (0.0, 0.34, 0, 0.018), (0.315, 0.74, 0, 0.018)], "burnt-orange-flat", "steel", (0.58, 0.58, 0.28))
    f.slab("carrier", "frame", [(-0.118, 0.718), (0.218, 0.718), (0.218, 0.754), (-0.118, 0.754)], -0.072, 0.072, "brown-black", "steel", (0.59, 0.59, 0.35))
    f.run("saddle", "frame", [(0.16, 0.895, 0.03, 0.095, 3), (0.428, 0.888, 0.02, 0.03, 2)], "brown-black", "leather-saddle", (2.95, 0.7, 2.9))
    f.path("handlebar", "frame", [(0.77, 0.985, 0.31, 0.018), (0.868, 1.0, 0.0, 0.018), (0.77, 0.985, -0.31, 0.018)], "brown-black", "steel", (5.5, 8.4, 4.9))
    f.wheel("chainring", "crank-r", 0.1, 0, -0.08, -0.044, "mustard-flat", "steel", (1.9, 0.62, 0.4), n=8)
    for side, s, z0, z1, p0, p1 in (("l", 1, 0.06, 0.096, 0.085, 0.176), ("r", -1, -0.096, -0.06, -0.176, -0.085)):
        f.slab(f"crank-arm-{side}", f"crank-{side}", [(-0.018, -0.018), (0.18, -0.018), (0.18, 0.018), (-0.018, 0.018)], z0, z1, "brown-black", "steel", (0.3 if s > 0 else 1.95, 0.63, 0.41), world=False)
        f.slab(f"pedal-{side}", f"pedal-{side}", [(-0.05, -0.018), (0.05, -0.018), (0.05, 0.018), (-0.05, 0.018)], p0, p1, "brown-black", "steel", (0.31 if s > 0 else 1.96, 2.4, 0.45), world=False)
    rider(f, 2, 2, True, False)
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.088
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.423, 0.058, 0.04, n=2), "mustard-flat", "stretch-trouser", 1.1 + d)
        f.run(f"shoe-{side}", f"foot-{side}", [(0.192, 0.122, 0.044, 0.036, 3), (0.384, 0.102, 0.026, 0.042, 4)], "brown-black", "canvas-sneaker", (1.2 + d, 2.5, 0.9), zc=zc)
        f.run(f"shoe-tip-{side}", f"toe-{side}", [(0.38, 0.102, 0.026, 0.042, 4), (0.46, 0.09, 0.014, 0.02, 2)], "brown-black", "canvas-sneaker", (1.21 + d, 2.6, 0.91), zc=zc)
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.251, 0.043, 0.036, n=2), "teal-flat", "softshell", (0.46 if s > 0 else 6.1, 5.1, 5.1), role="detail")
        f.turned(f"glove-{side}", f"hand-{side}", [(-0.02, 0), (-0.02, 0.038), (0.06, 0.04), (0.101, 0.0)], "brown-black", "leather-glove", (0.47 if s > 0 else 6.2, 8.5, 5.2))
    f.limb("jacket", "torso", [(-0.058, 0, 0.092, 0.126, 3.5), (0.37, -0.01, 0.122, 0.187, 3.5), (0.458, -0.014, 0.048, 0.082, 3)], "teal-flat", "softshell", 4)
    f.turned("neck", "neck", [(-0.02, 0), (-0.02, 0.042), (0.115, 0.04), (0.115, 0)], "cream", "skin", (3.5, 3.5, 4.5), role="detail")
    f.orb("head", "head", (0.533, 1.627, 0.0), (0.092, 0.105, 0.073), "cream", "skin", (5, 6, 7), role="detail", rotation=TILT, steps=5)
    f.limb("helmet", "head", [(0.062, 0.012, 0.126, 0.1, 2.5), (0.115, 0.012, 0.124, 0.1, 2.5), (0.187, 0.012, 0.04, 0.032, 2)], "burnt-orange-flat", "eps-helmet", (5.2, 6.3, 7.3))
    f.write(
        decisions(
            ("Stencil 9 mm tall: teal leaning wedge, mustard legs, dark gloves and shoes, orange helmet; orange tube frame, dark tyre rings with mustard hubs, mustard mudguards, dark saddle, bar and carrier.", "Schablone von 9 mm Höhe: petrolfarbener geneigter Keil, senfgelbe Beine, dunkle Handschuhe und Schuhe, oranger Helm; oranger Rohrrahmen, dunkle Reifenringe mit senfgelben Naben, senfgelbe Schutzbleche, dunkler Sattel, Lenker und Gepäckträger."),
            ("Rider and bicycle as measured; tubes, stays, bar, cranks, pedals, carrier and mudguards at least 36 mm thick, tyre 50 mm, so they print.", "Person und Rad wie gemessen; Rohre, Streben, Lenker, Kurbeln, Pedale, Gepäckträger und Schutzbleche mindestens 36 mm dick, Reifen 50 mm, damit sie drucken."),
            ("Against 1:100 the whitewall is merged into the tyre, the two pairs of stays into one bent bar on the centre plane, the sock into the shank, the peak into the helmet, the ponytail into the head, the lamp into the fork; the glove is a round fist; every ink is solid.", "Gegenüber 1:100 ist die Weisswand in den Reifen, die beiden Strebenpaare in einen geknickten Stab in der Mittelebene, die Socke in den Unterschenkel, der Schirm in den Helm, der Pferdeschwanz in den Kopf, die Lampe in die Gabel eingerechnet; der Handschuh ist eine runde Faust; alle Farben im Vollton."),
            ("Spokes, whitewalls, eyes, nose, sock, peak, ponytail and lamp.", "Speichen, Weisswand, Augen, Nase, Socke, Schirm, Pferdeschwanz und Lampe."),
        ),
        decisions(
            ("The stencil in the round: three frame bars and one stay bar, mudguard bands, tyre rings with hubs, carrier plate, saddle wedge, bar, chainring, cranks and pedals; hip and jacket lofts, one taper per limb bone, fist gloves, shoe and toe wedges, head ellipsoid, helmet dome.", "Die Schablone als Körper: drei Rahmenstäbe und ein Strebenstab, Schutzblechbänder, Reifenringe mit Naben, Trägerplatte, Sattelkeil, Lenker, Kettenblatt, Kurbeln und Pedale; Hüft- und Jacken-Loft, ein Kegel je Gliedknochen, Fausthandschuhe, Schuh- und Zehenkeil, Kopfellipsoid, Helmkuppel."),
            ("The bodies of the 1:200 drawing, number for number.", "Die Körper der Zeichnung 1:200, Zahl für Zahl."),
            ("Two or three stations per tube and loft, two points per ball end.", "Zwei bis drei Stationen je Rohr und Loft, zwei Punkte je Kugelende."),
            ("Spokes, whitewalls, face, sock, peak, ponytail and lamp.", "Speichen, Weisswand, Gesicht, Socke, Schirm, Pferdeschwanz und Lampe."),
        ),
    )


def s500():
    f = Fig(SLUG, FOLDER, 500)
    for wheel, zf in (("rear-wheel", 0.1), ("front-wheel", 8)):
        f.wheel(f"{wheel.split('-')[0]}-tyre", wheel, 0.34, 0.26, -0.04, 0.04, "brown-black", "rubber", (0.5, zf, 0.95), n=12)
    f.path("tube-down", "frame", [(0.89, 0.76, 0, 0.04), (0.72, 0.5, 0, 0.04), (0.45, 0.305, 0, 0.04)], "burnt-orange-flat", "steel", (0.6, 0.6, 0.3))
    f.path("tube-seat", "frame", [(0.455, 0.3, 0, 0.04), (0.262, 0.88, 0, 0.04)], "burnt-orange-flat", "steel", (0.61, 0.61, 0.31))
    f.path("fork", "frame", [(1.05, 0.34, 0, 0.04), (0.885, 0.7, 0, 0.04), (0.85, 0.97, 0, 0.04)], "burnt-orange-flat", "steel", (0.62, 8.2, 0.32))
    f.path("stays", "frame", [(0.45, 0.3, 0, 0.04), (0.0, 0.34, 0, 0.04), (0.315, 0.74, 0, 0.04)], "burnt-orange-flat", "steel", (0.58, 0.58, 0.28))
    f.run("saddle", "frame", [(0.16, 0.89, 0.04, 0.095, 3), (0.428, 0.888, 0.04, 0.045, 3)], "brown-black", "leather-saddle", (2.95, 0.7, 2.9))
    f.path("handlebar", "frame", [(0.79, 0.985, 0.275, 0.04), (0.868, 0.99, 0.0, 0.04), (0.79, 0.985, -0.275, 0.04)], "brown-black", "steel", (5.5, 8.4, 4.9))
    rider(f, 2, 2, True, False)
    for side, s in (("l", 1), ("r", -1)):
        d = 0 if s > 0 else 1
        zc = s * 0.088
        f.turned(f"shank-{side}", f"shank-{side}", taper(0.423, 0.06, 0.044, n=2), "mustard-flat", "stretch-trouser", 1.1 + d)
        f.run(f"shoe-{side}", f"foot-{side}", [(0.192, 0.122, 0.044, 0.04, 3), (0.384, 0.112, 0.036, 0.042, 3)], "brown-black", "canvas-sneaker", (1.2 + d, 2.5, 0.9), zc=zc)
        f.run(f"shoe-tip-{side}", f"toe-{side}", [(0.38, 0.112, 0.036, 0.042, 3), (0.46, 0.106, 0.03, 0.04, 3)], "brown-black", "canvas-sneaker", (1.21 + d, 2.6, 0.91), zc=zc)
        f.turned(f"forearm-{side}", f"forearm-{side}", taper(0.251, 0.044, 0.04, n=2), "teal-flat", "softshell", (0.46 if s > 0 else 6.1, 5.1, 5.1), role="detail")
        f.turned(f"glove-{side}", f"hand-{side}", [(-0.02, 0), (-0.02, 0.042), (0.06, 0.042), (0.101, 0.0)], "brown-black", "leather-glove", (0.47 if s > 0 else 6.2, 8.5, 5.2))
    f.limb("jacket", "torso", [(-0.058, 0, 0.092, 0.126, 3.5), (0.37, -0.01, 0.122, 0.187, 3.5), (0.48, -0.014, 0.058, 0.088, 3)], "teal-flat", "softshell", 4)
    f.orb("head", "head", (0.533, 1.62, 0.0), (0.092, 0.113, 0.075), "cream", "skin", (5, 6, 7), role="detail", rotation=TILT, steps=5)
    f.limb("helmet", "head", [(0.062, 0.012, 0.126, 0.1, 2.5), (0.115, 0.012, 0.124, 0.1, 2.5), (0.187, 0.012, 0.05, 0.04, 2)], "burnt-orange-flat", "eps-helmet", (5.2, 6.3, 7.3))
    f.write(
        decisions(
            ("Pictogram 3.6 mm tall: teal leaning wedge on mustard legs under an orange helmet; the bicycle as two dark tyre rings, an orange fork, wave tube, seat tube and one stay, a dark bar and a saddle block.", "Piktogramm von 3,6 mm Höhe: petrolfarbener geneigter Keil auf senfgelben Beinen unter orangem Helm; das Rad als zwei dunkle Reifenringe, orange Gabel, Wellenrohr, Sitzrohr und eine Strebe, dunkler Lenker und Sattelblock."),
            ("Rider and bicycle as measured; every tube, the bar, the tyres, the saddle and the limbs at least 80 mm thick so they print.", "Person und Rad wie gemessen; jedes Rohr, der Lenker, die Reifen, der Sattel und die Glieder mindestens 80 mm dick, damit sie drucken."),
            ("Against 1:200 the hubs are merged into the tyres, the rider's neck into head and jacket; the fork runs on through head tube and stem to the bar.", "Gegenüber 1:200 sind die Naben in die Reifen, der Hals der Person in Kopf und Jacke eingerechnet; die Gabel läuft durch Steuerrohr und Vorbau bis zum Lenker."),
            ("Cranks, pedals, chainring, mudguards, carrier, hubs and neck: wheel and crank rotation are not visible at this scale.", "Kurbeln, Pedale, Kettenblatt, Schutzbleche, Gepäckträger, Naben und Hals: Rad- und Kurbeldrehung sind in diesem Massstab nicht sichtbar."),
        ),
        decisions(
            ("The pictogram in the round: two tyre rings, four frame bars, a bar and a saddle block; hip and jacket lofts, one taper per limb bone, fist gloves, shoe and toe wedges, head ellipsoid, helmet dome.", "Das Piktogramm als Körper: zwei Reifenringe, vier Rahmenstäbe, Lenker und Sattelblock; Hüft- und Jacken-Loft, ein Kegel je Gliedknochen, Fausthandschuhe, Schuh- und Zehenkeil, Kopfellipsoid, Helmkuppel."),
            ("The bodies of the 1:500 drawing, number for number; everything at least 80 mm thick.", "Die Körper der Zeichnung 1:500, Zahl für Zahl; alles mindestens 80 mm dick."),
            ("Two or three stations per bar and loft.", "Zwei bis drei Stationen je Stab und Loft."),
            ("Cranks, pedals, chainring, mudguards, carrier, hubs and neck.", "Kurbeln, Pedale, Kettenblatt, Schutzbleche, Gepäckträger, Naben und Hals."),
        ),
    )


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]:
        {"50": s50, "100": s100, "200": s200, "500": s500}[scale]()
