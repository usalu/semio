"""🛴 The e-scooter rider in aquarell at 1:50, 1:100, 1:200 and 1:500: a rider in a sap-green hooded jacket and ultramarine trousers under an alizarin helmet on a scooter of neutral-tint brush strokes with two small dark wheels.

Every number is placed by hand in the frame of its bone (u along the bone, v its normal, w lateral); the kit lays each placed body into the three views and into the model.
Run: `python3 e-scooter-rider.py [50 100 200 500]`.
"""
import sys
from c_kit import *

PATH = "👤️humans/e-scooter-rider"
SKIN, HAIR, SHELL, TROUSER, GLOVE, SHOE, HELMET, ALU, RUBBER, GRIP, PLASTIC, MOTOR = "skin", "hair", "softshell", "stretch-trouser", "leather-glove", "canvas-sneaker", "eps-helmet", "anodised", "rubber", "griptape", "plastic", "motor-alloy"
NOTES = text(
    "Painted by hand for the aquarell style on the rig of the e-scooter rider; the realistic asset was only read for the wheelbase, the wheel size, the heights of deck and bar, the joint positions and the extents of each scale.",
    "Von Hand für den Aquarell-Stil auf dem Rig der Person auf dem E-Scooter gemalt; das realistische Asset wurde nur für Radstand, Radgrösse, Trittbrett- und Lenkerhöhe, die Gelenklagen und die Ausmasse jedes Massstabs gelesen.",
)


def fender(k, bone, centre, steps, radii, z, id):
    k.tube(id, bone, [tuple(k.s.local(bone, (x, y, 0))[:2]) + (0, *radii) for x, y in arc(*centre, steps)], "neutral-tint-pale", PLASTIC, 0.7, z)


def wheel(k, name, outer, inner, z, ring_w=0.025, hub=0.03, rim=0.074):
    s, bone = k.s, f"wheel-{name}"
    ox = s.bones[bone]["frame"]["o"][0]
    s.wash(E_, f"tyre-{name}", bone, [(x + ox, y + 0.108) for x, y in ring(0, 0, outer)], "neutral-tint", 0.4, z[0], holes=([(x + ox, y + 0.108) for x, y in ring(0, 0, inner, turn=17)],))
    k.disc(f"tyre-{name}", bone, (0, 0), -ring_w, ring_w, (0.107, 0.107), "neutral-tint", RUBBER, 0.4, z, views=(F_, P_), solid=False)
    top, low = max(outer) - 0.001, min(inner)
    k.add(lathe(f"tyre-{name}", bone, RUBBER, "neutral-tint", [(-ring_w, (top + low) / 2), (-ring_w * 0.55, top), (ring_w * 0.55, top), (ring_w, (top + low) / 2), (ring_w * 0.55, low), (-ring_w * 0.55, low), (-ring_w, (top + low) / 2)], [0, 0, 1], [0, 0, 0], tone=0.3))
    if rim:
        k.disc(f"rim-{name}", bone, (0, 0), -0.018, 0.018, (rim, rim), "neutral-tint-pale", MOTOR if name == "f" else ALU, 0.7, (z[0] + 0.02, z[1] - 0.02, z[2] - 0.02), line=False)
    if hub:
        k.disc(f"hub-{name}", bone, (0, 0), -0.04, 0.04, (hub, hub), "paper", ALU, 0.95, (z[0] + 0.05, z[1] + 0.05, z[2] + 0.05), role="detail")


def ground(s, e, f, p):
    s.ground(E_, "ground-wash", "deck", e)
    s.ground(F_, "ground-wash", "deck", f)
    s.ground(P_, "ground-wash", "deck", p)


def scale50():
    k = Kit(PATH, 50)
    for side, m, leg, arm in (("l", 1, (1.0, 2.0, 2.2), (1.3, 5.0, 4.3)), ("r", -1, (2.0, 2.0, 2.2), (7.0, 5.0, 4.3))):
        k.soft(f"sneaker-{side}", f"toe-{side}", [(-0.19, 0.002, 0, 0.032, 0.038), (-0.135, 0.014, 0, 0.046, 0.045), (-0.05, 0.004, 0, 0.038, 0.048), (0.025, -0.008, 0, 0.027, 0.048), (0.064, -0.014, 0, 0.021, 0.042)], "paper", SHOE, 0.95, (leg[0] - 0.2, leg[1] - 0.1, leg[2] - 0.2))
        k.soft(f"sole-{side}", f"toe-{side}", [(-0.165, -0.02, 0.003, 0.012, 0.032), (-0.03, -0.022, 0.003, 0.011, 0.038), (0.062, -0.025, 0.003, 0.008, 0.032)], "neutral-tint-pale", SHOE, 0.75, (leg[0] - 0.15, leg[1] - 0.05, leg[2] - 0.15), line=False, proud=(-0.006, 0))
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.004, 0, 0.056, 0.052), (0.115, -0.014, 0, 0.059, 0.053), (0.29, -0.008, 0, 0.045, 0.042), (0.415, -0.002, 0, 0.04, 0.038)], "ultramarine-pale", TROUSER, 0.78, leg, cap=(0.02, 0.01))
        k.soft(f"shank-shade-{side}", f"shank-{side}", [(0.03, 0.008, 0.013, 0.014, 0.013), (0.125, 0.004, 0.013, 0.031, 0.027), (0.28, 0.006, 0.011, 0.023, 0.021), (0.39, 0.008, 0.009, 0.012, 0.011)], "ultramarine", TROUSER, 0.5, (leg[0] + 0.05, leg[1] + 0.05, leg[2] + 0.05), line=False, views=(E_, F_), proud=(0.012, 0.004))
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.0, 0.008, 0.008 * m, 0.088, 0.079), (0.145, 0.01, 0.008 * m, 0.083, 0.073), (0.31, 0.004, 0.004 * m, 0.066, 0.06), (0.418, 0.0, 0, 0.056, 0.052)], "ultramarine-pale", TROUSER, 0.78, (leg[0] + 0.1, leg[1] + 0.2, leg[2] + 0.8), cap=(0.03, 0.02))
        k.soft(f"thigh-shade-{side}", f"thigh-{side}", [(0.03, 0.03, 0.02, 0.02, 0.02), (0.11, 0.032, 0.022, 0.044, 0.04), (0.26, 0.028, 0.02, 0.036, 0.032), (0.4, 0.02, 0.015, 0.017, 0.015)], "ultramarine", TROUSER, 0.5, (leg[0] + 0.15, leg[1] + 0.25, leg[2] + 0.85), line=False, views=(E_, F_), proud=(0.014, 0.004))
        k.soft(f"glove-{side}", f"hand-{side}", [(0.0, 0.0, 0, 0.023, 0.035), (0.052, 0.004, 0, 0.025, 0.044), (0.104, 0.008, 0, 0.025, 0.042), (0.13, 0.012, 0, 0.019, 0.031)], "sepia", GLOVE, 0.3, (arm[0], arm[1] + 0.5, arm[2] - 0.7), cap=(0.006, 0.01))
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.046, 0.045), (0.125, 0.002, 0, 0.043, 0.042), (0.25, 0.002, 0, 0.037, 0.037)], "sap-green-pale", SHELL, 0.8, (arm[0] + 0.1, arm[1] + 0.1, arm[2] - 0.6), cap=(0.015, 0.008))
        k.soft(f"forearm-shade-{side}", f"forearm-{side}", [(0.01, 0.012, 0.01, 0.012, 0.012), (0.105, 0.012, 0.01, 0.023, 0.021), (0.23, 0.01, 0.008, 0.012, 0.012)], "sap-green", SHELL, 0.5, (arm[0] + 0.15, arm[1] + 0.15, arm[2] - 0.55), line=False, views=(E_, F_), proud=(0.01, 0.003))
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.054, 0.054), (0.125, 0.002, 0, 0.052, 0.05), (0.33, 0, 0, 0.045, 0.045)], "sap-green-pale", SHELL, 0.8, (arm[0] + 0.2, arm[1], arm[2]), cap=(0.03, 0.015))
        k.soft(f"sleeve-shade-{side}", f"arm-{side}", [(0.03, 0.014, 0.012, 0.014, 0.014), (0.125, 0.014, 0.014, 0.029, 0.027), (0.31, 0.012, 0.01, 0.016, 0.016)], "sap-green", SHELL, 0.5, (arm[0] + 0.25, arm[1] + 0.05, arm[2] + 0.05), line=False, views=(E_, F_), proud=(0.012, 0.004))
    k.soft("seat", "pelvis", [(-0.093, 0.02, 0, 0.088, 0.145), (0.0, 0.022, 0, 0.101, 0.168), (0.083, 0.02, 0, 0.093, 0.155)], "ultramarine-pale", TROUSER, 0.78, (3.0, 2.3, 3.2), cap=(0.025, 0.02))
    k.soft("seat-shade", "pelvis", [(-0.083, -0.016, 0.052, 0.021, 0.041), (-0.01, -0.018, 0.052, 0.05, 0.088), (0.062, -0.016, 0.052, 0.029, 0.057)], "ultramarine", TROUSER, 0.5, (3.05, 2.35, 3.25), line=False, views=(E_, F_), proud=(-0.016, 0.004))
    k.soft("jacket", "torso", [(-0.155, 0.0, 0, 0.101, 0.16), (-0.05, -0.002, 0, 0.104, 0.158), (0.083, -0.004, 0, 0.104, 0.155), (0.207, -0.006, 0, 0.112, 0.171), (0.33, -0.002, 0, 0.114, 0.188), (0.414, 0.006, 0, 0.101, 0.186), (0.466, 0.01, 0, 0.072, 0.145)], "sap-green-pale", SHELL, 0.8, (4.2, 2.5, 4.0), cap=(0.02, 0.03))
    k.soft("jacket-shade", "torso", [(-0.135, -0.036, 0.052, 0.031, 0.052), (-0.03, -0.04, 0.054, 0.052, 0.089), (0.104, -0.042, 0.054, 0.054, 0.091), (0.25, -0.046, 0.058, 0.052, 0.093), (0.373, -0.036, 0.056, 0.035, 0.07)], "sap-green", SHELL, 0.5, (4.3, 2.6, 4.1), line=False, flip_plan=True, proud=(-0.016, 0.004))
    k.soft("jacket-glaze", "torso", [(-0.124, -0.044, 0.072, 0.017, 0.029), (-0.04, -0.05, 0.075, 0.029, 0.05), (0.052, -0.048, 0.072, 0.019, 0.035)], "shadow-blue", SHELL, 0.6, (4.35, 2.65, 4.15), line=False, flip_plan=True, proud=(-0.03, 0.01))
    k.soft("hood", "torso", [(0.39, 0.086, 0, 0.046, 0.112), (0.46, 0.076, 0, 0.04, 0.092)], "sap-green", SHELL, 0.5, (4.36, 1.2, 4.36), cap=(0.03, 0.02))
    k.soft("neck", "neck", [(0, 0, 0, 0.048, 0.048), (0.083, 0, 0, 0.044, 0.044)], "burnt-sienna-pale", SKIN, 0.82, (4.4, 2.8, 4.4), cap=(0.01, 0.008))
    k.soft("head", "head", [(-0.057, -0.014, 0, 0.052, 0.046), (-0.03, -0.01, 0, 0.077, 0.062), (0.0, -0.006, 0, 0.091, 0.07), (0.047, -0.002, 0, 0.098, 0.077), (0.088, 0.002, 0, 0.097, 0.077), (0.124, 0.006, 0, 0.085, 0.07)], "burnt-sienna-pale", SKIN, 0.82, (5.0, 3.2, 5.0), cap=(0.02, 0.02))
    k.soft("hair-nape", "head", [(0.0, 0.06, 0, 0.037, 0.064), (0.062, 0.056, 0, 0.043, 0.072)], "sepia", HAIR, 0.3, (5.05, 1.3, 5.02), cap=(0.02, 0.01), views=(E_, P_))
    k.soft("nose", "head", [(-0.005, -0.101, 0, 0.016, 0.011), (0.031, -0.097, 0, 0.012, 0.009)], "burnt-sienna-pale", SKIN, 0.82, (5.1, 3.3, 5.05), views=(E_, P_))
    for side, m in (("l", 1), ("r", -1)):
        k.dot(f"eye-{side}", "head", (0.046, -0.091, 0.031 * m), 0.007, "sepia", SKIN, 0.3, (5.2 if m < 0 else 4.9, 3.4, 5.06), views=(E_, F_) if m < 0 else (F_,))
    k.pencil("nose-line", "head", [(0.052, -0.101, 0.002), (0.012, -0.111, -0.008), (0.0, -0.103, 0.006)], 3.4, views=(F_,))
    k.pencil("mouth", "head", [(-0.031, -0.089, -0.018), (-0.035, -0.093, 0.0), (-0.031, -0.089, 0.018)], 3.4, views=(F_,), material=SKIN)
    k.pencil("mouth-side", "head", [(-0.03, -0.072, -0.031), (-0.033, -0.089, -0.021)], 5.2, views=(E_,))
    k.soft("helmet", "head", [(0.062, 0.02, 0, 0.129, 0.104), (0.104, 0.018, 0, 0.137, 0.109), (0.145, 0.016, 0, 0.122, 0.099), (0.176, 0.014, 0, 0.083, 0.068)], "alizarin-pale", HELMET, 0.8, (5.5, 3.6, 5.5), cap=(0.01, 0.019))
    k.soft("helmet-shade", "head", [(0.078, -0.04, 0.031, 0.052, 0.052), (0.109, -0.036, 0.033, 0.068, 0.062), (0.14, -0.03, 0.031, 0.06, 0.052), (0.164, -0.024, 0.027, 0.035, 0.033)], "alizarin", HELMET, 0.5, (5.55, 3.65, 5.55), line=False, flip_plan=True, proud=(-0.008, 0.004))
    k.pencil("vent-r", "head", [(0.093, -0.093, -0.052), (0.155, -0.041, -0.058), (0.174, 0.031, -0.058), (0.153, 0.104, -0.052)], 5.6)
    k.pencil("vent-l", "head", [(0.093, -0.093, 0.052), (0.155, -0.041, 0.058), (0.174, 0.031, 0.058), (0.153, 0.104, 0.052)], 5.6, views=(F_, P_))
    k.pencil("strap", "head", [(0.067, -0.031, -0.079), (0.0, -0.048, -0.072), (-0.052, -0.052, -0.046)], 5.3, views=(E_,))
    k.pencil("zip", "torso", [(0.435, -0.087, 0.004), (0.207, -0.116, -0.004), (-0.145, -0.1, 0.003)], 2.7, views=(F_,), material=SHELL)
    k.pencil("pocket", "torso", [(0.0, -0.03, -0.158), (-0.062, -0.06, -0.155), (-0.104, -0.07, -0.153)], 4.4, views=(E_,))
    k.pencil("knee-fold", "shank-r", [(0.02, -0.03, -0.05), (0.03, 0.01, -0.052), (0.02, 0.046, -0.04)], 2.3, views=(E_,))

    # the scooter: deck, neck, stem and bar as brush strokes in the frames of deck, fork and stem
    k.tube("deck", "deck", [(-0.31, 0.122, 0, 0.028, 0.07), (0.0, 0.124, 0, 0.03, 0.075), (0.28, 0.122, 0, 0.028, 0.07)], "neutral-tint-pale", ALU, 0.7, (0.9, 0.6, 0.8))
    k.tube("deck-mat", "deck", [(-0.27, 0.153, 0, 0.008, 0.062), (0.0, 0.155, 0, 0.008, 0.064), (0.2, 0.153, 0, 0.008, 0.062)], "sepia", GRIP, 0.3, (0.95, 0.65, 0.85), line=False)
    for side, m in (("l", 1), ("r", -1)):
        k.tube(f"stay-{side}", "deck", [(-0.3, 0.122, 0.048 * m, 0.02, 0.008), (-0.44, 0.11, 0.048 * m, 0.016, 0.008)], "neutral-tint", ALU, 0.45, (0.7 if m > 0 else 1.9, 0.5, 0.75))
        k.tube(f"blade-{side}", "fork", [(0.13, 0, 0.042 * m, 0.012, 0.008), (0.275, 0, 0.042 * m, 0.012, 0.008)], "neutral-tint", ALU, 0.45, (0.7 if m > 0 else 1.9, 4.5, 1.45))
        k.tube(f"grip-{side}", "stem", [(0.722, 0, 0.1 * m, 0.018, 0.018), (0.722, 0, 0.212 * m, 0.018, 0.018)], "sepia", RUBBER, 0.25, (5.9 if m < 0 else 1.25, 5.4, 3.5))
    k.tube("scooter-neck", "deck", [(0.24, 0.125, 0, 0.03, 0.05), (0.31, 0.2, 0, 0.028, 0.04), (0.372, 0.3, 0, 0.026, 0.026)], "neutral-tint", ALU, 0.45, (2.0, 4.0, 1.4))
    k.tube("steerer", "fork", [(0.0, 0, 0, 0.022, 0.022), (0.14, 0, 0, 0.018, 0.03)], "neutral-tint", ALU, 0.45, (2.2, 4.4, 1.5))
    k.tube("stem", "stem", [(0.03, 0, 0, 0.022, 0.022), (0.36, 0.003, 0, 0.022, 0.022), (0.7, 0, 0, 0.023, 0.023)], "neutral-tint", ALU, 0.45, (2.4, 4.45, 3.3))
    k.tube("bar", "stem", [(0.722, 0, -0.2, 0.011, 0.011), (0.724, 0, 0, 0.011, 0.011), (0.722, 0, 0.2, 0.011, 0.011)], "neutral-tint", ALU, 0.45, (5.8, 5.3, 3.4))
    k.dot("headlight", "stem", (0.7, -0.04, 0), 0.016, "yellow-ochre", PLASTIC, 0.7, (2.5, 4.9, 3.35), line=True)
    k.dot("tail-light", "deck", (-0.538, 0.132, 0), 0.016, "alizarin", PLASTIC, 0.5, (0.85, 0.3, 1.2), line=True)
    fender(k, "deck", (-0.43, 0.108), [(28, 0.119), (60, 0.121), (92, 0.12), (124, 0.119), (152, 0.121), (176, 0.12)], (0.008, 0.028), (0.75, 0.35, 1.1), "fender-r")
    fender(k, "fork", (0.43, 0.108), [(36, 0.12), (64, 0.121), (92, 0.119), (120, 0.121), (148, 0.12)], (0.008, 0.028), (0.75, 4.6, 1.1), "fender-f")
    wheel(k, "r", [0.108, 0.106, 0.109, 0.107, 0.108, 0.105, 0.107, 0.109], [0.072, 0.07, 0.074, 0.071, 0.073, 0.07, 0.072, 0.074], (0.8, 0.4, 1.0))
    wheel(k, "f", [0.107, 0.109, 0.106, 0.108, 0.107, 0.105, 0.108, 0.106], [0.071, 0.074, 0.07, 0.072, 0.073, 0.07, 0.074, 0.071], (0.8, 4.7, 1.0))
    ground(k.s, [(-0.5, 0.004), (-0.1, 0.012), (0.35, 0.01), (0.72, 0.0), (0.45, -0.014), (-0.1, -0.022), (-0.54, -0.01)], [(-0.12, 0.004), (0.05, 0.01), (0.3, 0.004), (0.4, -0.006), (0.2, -0.02), (-0.05, -0.022), (-0.14, -0.01)], [(-0.4, -0.05), (0.1, -0.09), (0.55, -0.06), (0.8, -0.1), (0.5, -0.22), (0.0, -0.24), (-0.4, -0.18)])
    k.write(
        {
            "essence": text(
                "A loosely washed rider standing on an e-scooter: a pale sap-green hooded jacket with a deeper green second wash and a cool glaze in its lowest fold, ultramarine trousers with a spindle of full pigment on every segment, sepia gloves, paper sneakers and a pale alizarin helmet with a red touch. The scooter is a pale neutral-tint deck under a sepia grip mat, a darker neck, stem and bar as single brush lines, two small neutral-tint tyre rings with pale rims and paper hubs, an ochre headlight and an alizarin tail light.",
                "Eine locker lavierte Person, die auf einem E-Scooter steht: helle saftgrüne Kapuzenjacke mit tieferer grüner Zweitlavierung und kühler Lasur in der untersten Falte, ultramarine Hose mit einer Spindel vollen Pigments auf jedem Segment, Sepia-Handschuhe, papierweisse Turnschuhe und ein hell alizarinroter Helm mit rotem Tupfer. Der Scooter ist ein helles Neutraltinte-Trittbrett unter einer Sepia-Griffmatte, ein dunklerer Hals, Lenksäule und Lenker als einzelne Pinselstriche, zwei kleine Neutraltinte-Reifenringe mit hellen Felgen und Papiernaben, ein ockerfarbenes Frontlicht und ein Alizarin-Rücklicht.",
            ),
            "proportions": text(
                "Deck top at 0.15 m, wheels 0.22 m on a wheelbase of 0.86 m, bar at 1.09 m and 0.42 m wide; the rider keeps the bone lengths of the rig (thigh 0.42 m, shank 0.44 m, torso 0.47 m), head ratio about 1:7.5, 1.95 m to the helmet when cruising.",
                "Trittbrett-Oberkante auf 0,15 m, Räder 0,22 m bei 0,86 m Radstand, Lenker auf 1,09 m und 0,42 m breit; die Person behält die Knochenlängen des Rigs (Oberschenkel 0,42 m, Unterschenkel 0,44 m, Rumpf 0,47 m), Kopfverhältnis etwa 1:7,5, 1,95 m bis zum Helm beim Fahren.",
            ),
            "simplified": text(
                "Each limb segment is one soft body, the same in the three views; gloves are mittens on the grips, the sneaker one body with a grey sole touch, the hood one darker roll behind the neck; deck, neck, steerer, stem and bar are one stroke each, the fork two blades, the fenders two pale arcs.",
                "Jedes Gliedsegment ist ein weicher Körper, derselbe in den drei Ansichten; die Handschuhe sind Fäustlinge an den Griffen, der Turnschuh ein Körper mit grauem Sohlentupfer, die Kapuze ein dunklerer Wulst hinter dem Nacken; Trittbrett, Hals, Gabelschaft, Lenksäule und Lenker sind je ein Strich, die Gabel zwei Scheiden, die Schutzbleche zwei helle Bögen.",
            ),
            "omitted": text(
                "Fingers, ears, brows, the reflective band, trouser clips, laces; hinge and fold lever, display, brake lever and caliper, brake disc, throttle, bell, side stand, bearings and axles.",
                "Finger, Ohren, Brauen, das Reflexband, Hosenklammern, Schnürsenkel; Gelenk und Klapphebel, Anzeige, Bremshebel und Bremssattel, Bremsscheibe, Gashebel, Klingel, Seitenständer, Lager und Achsen.",
            ),
        },
        {
            "essence": text(
                "The rider is the soft bodies of the drawing, one loaded brush stroke per limb segment in the pale first wash; the stronger second washes swell out of the first on the shadow side. The scooter is modelled as it is painted: a soft deck with its mat, round strokes for neck, stem and bar, tyres as soft rings round pale rims.",
                "Die Person besteht aus den weichen Körpern der Zeichnung, ein Strich mit vollem Pinsel je Gliedsegment in der hellen Erstlavierung; die kräftigeren Zweitlavierungen quellen auf der Schattenseite aus der ersten. Der Scooter ist modelliert, wie er gemalt ist: ein weiches Trittbrett mit Matte, runde Striche für Hals, Lenksäule und Lenker, Reifen als weiche Ringe um helle Felgen.",
            ),
            "proportions": text("As the drawing: 1.09 m long, 0.45 m across the sleeves, 1.91 m to the helmet at rest.", "Wie die Zeichnung: 1,09 m lang, 0,45 m über die Ärmel, 1,91 m bis zum Helm in Ruhe."),
            "simplified": text("One body per limb segment, mitten gloves, sneakers with a sole touch; every scooter member one stroke, each wheel a ring, a rim disc and a paper hub.", "Ein Körper je Gliedsegment, Fäustlinge, Turnschuhe mit Sohlentupfer; jedes Scooter-Glied ein Strich, jedes Rad ein Ring, eine Felgenscheibe und eine Papiernabe."),
            "omitted": text("Fingers, ears, helmet vents and strap, hinge, levers, brake, bell, stand; the ground stroke of the drawing (paint on the paper).", "Finger, Ohren, Helmschlitze und Riemen, Gelenk, Hebel, Bremse, Klingel, Ständer; der Bodenstrich der Zeichnung (Farbe auf dem Papier)."),
        },
        NOTES,
    )


def scale100():
    k = Kit(PATH, 100)
    for side, m, leg, arm in (("l", 1, (1.0, 2.0, 2.2), (1.3, 5.0, 4.3)), ("r", -1, (2.0, 2.0, 2.2), (7.0, 5.0, 4.3))):
        k.soft(f"sneaker-{side}", f"toe-{side}", [(-0.185, 0.002, 0, 0.034, 0.04), (-0.09, 0.012, 0, 0.044, 0.048), (0.06, -0.012, 0, 0.023, 0.044)], "paper", SHOE, 0.95, (leg[0] - 0.2, leg[1] - 0.1, leg[2] - 0.2), flow=2)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.006, 0, 0.057, 0.052), (0.135, -0.014, 0, 0.058, 0.052), (0.415, -0.002, 0, 0.04, 0.038)], "ultramarine-pale", TROUSER, 0.78, leg, cap=(0.02, 0.01), flow=2)
        k.soft(f"shank-shade-{side}", f"shank-{side}", [(0.04, -0.002, 0.013, 0.016, 0.015), (0.145, -0.002, 0.013, 0.031, 0.027), (0.375, 0.004, 0.009, 0.015, 0.015)], "ultramarine", TROUSER, 0.5, (leg[0] + 0.05, leg[1] + 0.05, leg[2] + 0.05), line=False, views=(E_, F_), proud=(0.02, 0.004), flow=2)
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.0, 0.008, 0.008 * m, 0.088, 0.079), (0.207, 0.008, 0.006 * m, 0.077, 0.068), (0.418, 0.0, 0, 0.056, 0.052)], "ultramarine-pale", TROUSER, 0.78, (leg[0] + 0.1, leg[1] + 0.2, leg[2] + 0.8), cap=(0.03, 0.02), flow=2)
        k.soft(f"thigh-shade-{side}", f"thigh-{side}", [(0.04, 0.02, 0.02, 0.022, 0.022), (0.155, 0.022, 0.02, 0.04, 0.038), (0.385, 0.016, 0.012, 0.018, 0.018)], "ultramarine", TROUSER, 0.5, (leg[0] + 0.15, leg[1] + 0.25, leg[2] + 0.85), line=False, views=(E_, F_), proud=(0.024, 0.004), flow=2)
        k.soft(f"glove-{side}", f"hand-{side}", [(0.0, 0.0, 0, 0.023, 0.037), (0.062, 0.005, 0, 0.026, 0.044), (0.13, 0.012, 0, 0.019, 0.031)], "sepia", GLOVE, 0.3, (arm[0], arm[1] + 0.5, arm[2] - 0.7), cap=(0.006, 0.01), flow=2)
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.046, 0.045), (0.25, 0.002, 0, 0.037, 0.037)], "sap-green-pale", SHELL, 0.8, (arm[0] + 0.1, arm[1] + 0.1, arm[2] - 0.6), cap=(0.015, 0.008), flow=2)
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.054, 0.054), (0.33, 0, 0, 0.045, 0.045)], "sap-green-pale", SHELL, 0.8, (arm[0] + 0.2, arm[1], arm[2]), cap=(0.03, 0.015), flow=2)
    k.soft("seat", "pelvis", [(-0.093, 0.02, 0, 0.089, 0.147), (0.0, 0.022, 0, 0.101, 0.168), (0.083, 0.02, 0, 0.093, 0.155)], "ultramarine-pale", TROUSER, 0.78, (3.0, 2.3, 3.2), cap=(0.025, 0.02), flow=2)
    k.soft("jacket", "torso", [(-0.155, 0.0, 0, 0.101, 0.16), (0.083, -0.004, 0, 0.104, 0.155), (0.33, -0.002, 0, 0.114, 0.188), (0.466, 0.01, 0, 0.072, 0.145)], "sap-green-pale", SHELL, 0.8, (4.2, 2.5, 4.0), cap=(0.02, 0.03), flow=2)
    k.soft("jacket-shade", "torso", [(-0.124, -0.03, 0.052, 0.033, 0.054), (0.052, -0.034, 0.054, 0.052, 0.089), (0.27, -0.036, 0.058, 0.052, 0.091), (0.383, -0.03, 0.056, 0.031, 0.062)], "sap-green", SHELL, 0.5, (4.3, 2.6, 4.1), line=False, flip_plan=True, proud=(-0.026, 0.006), flow=2)
    k.soft("jacket-glaze", "torso", [(-0.114, -0.04, 0.072, 0.019, 0.031), (-0.02, -0.044, 0.075, 0.029, 0.05), (0.072, -0.042, 0.072, 0.019, 0.033)], "shadow-blue", SHELL, 0.6, (4.35, 2.65, 4.15), line=False, flip_plan=True, proud=(-0.04, 0.01), flow=2)
    k.soft("hood", "torso", [(0.39, 0.086, 0, 0.046, 0.112), (0.46, 0.076, 0, 0.04, 0.092)], "sap-green", SHELL, 0.5, (4.36, 1.2, 4.36), cap=(0.03, 0.02), flow=0)
    k.soft("neck", "neck", [(0, 0, 0, 0.049, 0.049), (0.083, 0, 0, 0.045, 0.045)], "burnt-sienna-pale", SKIN, 0.82, (4.4, 2.8, 4.4), cap=(0.01, 0.008), flow=0)
    k.soft("head", "head", [(-0.057, -0.014, 0, 0.052, 0.046), (-0.01, -0.008, 0, 0.087, 0.068), (0.062, 0.0, 0, 0.099, 0.077), (0.124, 0.006, 0, 0.085, 0.07)], "burnt-sienna-pale", SKIN, 0.82, (5.0, 3.2, 5.0), cap=(0.02, 0.02), flow=2)
    for side, m in (("l", 1), ("r", -1)):
        k.dot(f"eye-{side}", "head", (0.046, -0.087, 0.031 * m), 0.01, "sepia", SKIN, 0.3, (5.2 if m < 0 else 4.9, 3.4, 5.06), views=(E_, F_) if m < 0 else (F_,))
    k.soft("helmet", "head", [(0.062, 0.02, 0, 0.129, 0.104), (0.114, 0.018, 0, 0.137, 0.109), (0.176, 0.014, 0, 0.083, 0.068)], "alizarin-pale", HELMET, 0.8, (5.5, 3.6, 5.5), cap=(0.01, 0.019), flow=2)
    k.pencil("vent-r", "head", [(0.093, -0.093, -0.052), (0.174, 0.021, -0.058), (0.153, 0.104, -0.052)], 5.6)
    k.pencil("zip", "torso", [(0.435, -0.087, 0.004), (0.207, -0.116, -0.004), (-0.145, -0.1, 0.003)], 2.7, views=(F_,))

    k.tube("deck", "deck", [(-0.31, 0.122, 0, 0.028, 0.07), (0.0, 0.124, 0, 0.03, 0.075), (0.28, 0.122, 0, 0.028, 0.07)], "neutral-tint-pale", ALU, 0.7, (0.9, 0.6, 0.8))
    k.tube("stay", "deck", [(-0.3, 0.122, 0, 0.02, 0.05), (-0.44, 0.11, 0, 0.016, 0.05)], "neutral-tint", ALU, 0.45, (0.7, 0.5, 0.75))
    k.tube("blade", "fork", [(0.13, 0, 0, 0.015, 0.045), (0.275, 0, 0, 0.015, 0.045)], "neutral-tint", ALU, 0.45, (0.7, 4.5, 1.45))
    k.tube("scooter-neck", "deck", [(0.24, 0.125, 0, 0.03, 0.05), (0.31, 0.2, 0, 0.028, 0.04), (0.372, 0.3, 0, 0.026, 0.026)], "neutral-tint", ALU, 0.45, (2.0, 4.0, 1.4))
    k.tube("stem", "stem", [(-0.1, 0, 0, 0.022, 0.026), (0.36, 0.003, 0, 0.022, 0.022), (0.7, 0, 0, 0.023, 0.023)], "neutral-tint", ALU, 0.45, (2.4, 4.45, 3.3))
    k.tube("bar", "stem", [(0.722, 0, -0.21, 0.016, 0.016), (0.724, 0, 0, 0.016, 0.016), (0.722, 0, 0.21, 0.016, 0.016)], "neutral-tint", ALU, 0.45, (5.8, 5.3, 3.4))
    k.dot("headlight", "stem", (0.69, -0.04, 0), 0.018, "yellow-ochre", PLASTIC, 0.7, (2.5, 4.9, 3.35), line=True)
    fender(k, "deck", (-0.43, 0.108), [(28, 0.122), (66, 0.124), (104, 0.123), (142, 0.124), (176, 0.122)], (0.013, 0.03), (0.75, 0.35, 1.1), "fender-r")
    fender(k, "fork", (0.43, 0.108), [(36, 0.123), (74, 0.124), (112, 0.122), (148, 0.124)], (0.013, 0.03), (0.75, 4.6, 1.1), "fender-f")
    wheel(k, "r", [0.108, 0.106, 0.109, 0.107, 0.108, 0.105, 0.108], [0.066, 0.064, 0.068, 0.065, 0.067, 0.064, 0.066], (0.8, 0.4, 1.0), rim=0.068, hub=0.027)
    wheel(k, "f", [0.107, 0.109, 0.106, 0.108, 0.107, 0.105, 0.107], [0.065, 0.068, 0.064, 0.066, 0.067, 0.064, 0.068], (0.8, 4.7, 1.0), rim=0.068, hub=0.027)
    ground(k.s, [(-0.5, 0.004), (-0.1, 0.012), (0.4, 0.008), (0.75, -0.002), (0.2, -0.024), (-0.54, -0.01)], [(-0.12, 0.004), (0.1, 0.01), (0.4, -0.006), (0.15, -0.022), (-0.14, -0.012)], [(-0.4, -0.05), (0.1, -0.09), (0.55, -0.06), (0.8, -0.1), (0.3, -0.24), (-0.4, -0.18)])
    k.write(
        {
            "essence": text("The same rider with a bigger brush: pale sap-green jacket with one deeper wash and one cool touch, a dark hood roll, ultramarine legs with one spindle each on thigh and shank, sepia mittens, paper sneakers, a pale alizarin helmet; the scooter is a pale deck, three neutral-tint strokes and two dark rings with pale rims and paper hubs, with an ochre headlight.", "Dieselbe Person mit grösserem Pinsel: helle saftgrüne Jacke mit einer tieferen Lavierung und einem kühlen Tupfer, ein dunkler Kapuzenwulst, ultramarine Beine mit je einer Spindel an Ober- und Unterschenkel, Sepia-Fäustlinge, papierweisse Turnschuhe, ein hell alizarinroter Helm; der Scooter ist ein helles Trittbrett, drei Neutraltinte-Striche und zwei dunkle Ringe mit hellen Felgen und Papiernaben, mit ockerfarbenem Frontlicht."),
            "proportions": text("Unchanged: deck at 0.15 m, wheels 0.22 m, wheelbase 0.86 m, bar at 1.09 m; no stroke thinner than 30 mm, so bar, fork and fenders are a little heavier than at 1:50.", "Unverändert: Trittbrett auf 0,15 m, Räder 0,22 m, Radstand 0,86 m, Lenker auf 1,09 m; kein Strich dünner als 30 mm, Lenker, Gabel und Schutzbleche sind daher etwas kräftiger als bei 1:50."),
            "simplified": text("Soft bodies of two or three placed sections; fork blades and stays are one stroke each, steerer and stem one stroke, the grips part of the bar; the face is two sepia dots; one helmet vent and the zip are the only graphite.", "Weiche Körper aus zwei oder drei gesetzten Schnitten; Gabelscheiden und Streben sind je ein Strich, Gabelschaft und Lenksäule ein Strich, die Griffe Teil des Lenkers; das Gesicht besteht aus zwei Sepia-Punkten; ein Helmschlitz und der Reissverschluss sind der einzige Graphit."),
            "omitted": text("Second washes on arms, seat and helmet, nose, mouth, hair, sole touch, grip mat, tail light and everything already left out at 1:50.", "Zweitlavierungen an Armen, Gesäss und Helm, Nase, Mund, Haar, Sohlentupfer, Griffmatte, Rücklicht und alles, was schon bei 1:50 fehlt."),
        },
        {
            "essence": text("The soft bodies of the 1:100 drawing: one stroke per limb segment, proud spindles on torso, thighs and shanks, a cool third body low on the jacket; the scooter in merged strokes with soft tyre rings.", "Die weichen Körper der Zeichnung 1:100: ein Strich je Gliedsegment, vorstehende Spindeln an Rumpf, Ober- und Unterschenkeln, ein kühler dritter Körper tief an der Jacke; der Scooter in zusammengefassten Strichen mit weichen Reifenringen."),
            "proportions": text("As the drawing of this scale; second washes proud by 20 to 40 mm.", "Wie die Zeichnung dieses Massstabs; Zweitlavierungen stehen 20 bis 40 mm vor."),
            "simplified": text("Fork and stays as single flat strokes on the centre plane; stem and steerer one stroke.", "Gabel und Streben als einzelne flache Striche in der Mittelebene; Lenksäule und Gabelschaft ein Strich."),
            "omitted": text("Nose, mouth, hair, grips, mat, tail light, the graphite strokes, the ground stroke.", "Nase, Mund, Haar, Griffe, Matte, Rücklicht, die Graphitstriche, der Bodenstrich."),
        },
        NOTES,
    )


def scale200():
    k = Kit(PATH, 200)
    for side, m, leg, arm in (("l", 1, (1.0, 2.0, 2.2), (1.3, 5.0, 4.3)), ("r", -1, (2.0, 2.0, 2.2), (7.0, 5.0, 4.3))):
        k.soft(f"sneaker-{side}", f"toe-{side}", [(-0.175, 0.004, 0, 0.038, 0.042), (0.055, -0.01, 0, 0.027, 0.044)], "paper", SHOE, 0.95, (leg[0] - 0.2, leg[1] - 0.1, leg[2] - 0.2), flow=1)
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.008, 0, 0.058, 0.052), (0.415, -0.002, 0, 0.042, 0.04)], "ultramarine-pale", TROUSER, 0.78, leg, cap=(0.02, 0.01), flow=1)
        k.soft(f"thigh-{side}", f"thigh-{side}", [(-0.02, 0.01, 0.008 * m, 0.092, 0.084), (0.418, 0.0, 0, 0.058, 0.054)], "ultramarine-pale", TROUSER, 0.78, (leg[0] + 0.1, leg[1] + 0.2, leg[2] + 0.8), cap=(0.05, 0.02), flow=1)
        k.soft(f"forearm-{side}", f"forearm-{side}", [(0, 0, 0, 0.046, 0.045), (0.25, 0.004, 0, 0.038, 0.042), (0.365, 0.01, 0, 0.029, 0.038)], "sap-green-pale", SHELL, 0.8, (arm[0] + 0.1, arm[1] + 0.1, arm[2] - 0.6), cap=(0.015, 0.012), flow=1)
        k.soft(f"sleeve-{side}", f"arm-{side}", [(0, 0, 0, 0.054, 0.054), (0.33, 0, 0, 0.046, 0.046)], "sap-green-pale", SHELL, 0.8, (arm[0] + 0.2, arm[1], arm[2]), cap=(0.03, 0.015), flow=1)
    k.soft("thigh-shade-l", "thigh-l", [(0.06, 0.016, 0.014, 0.03, 0.03), (0.36, 0.012, 0.01, 0.03, 0.03)], "ultramarine", TROUSER, 0.5, (1.15, 2.25, 3.05), line=False, views=(E_, F_), proud=(0.032, 0.008), flow=1)
    k.soft("shank-shade-l", "shank-l", [(0.05, -0.002, 0.008, 0.03, 0.028), (0.35, 0.002, 0.004, 0.03, 0.03)], "ultramarine", TROUSER, 0.5, (1.05, 2.05, 2.25), line=False, views=(E_, F_), proud=(0.024, 0.006), flow=1)
    k.soft("jacket", "torso", [(-0.2, 0.01, 0, 0.097, 0.157), (0.083, -0.004, 0, 0.104, 0.157), (0.33, -0.002, 0, 0.114, 0.188), (0.466, 0.01, 0, 0.072, 0.145)], "sap-green-pale", SHELL, 0.8, (4.2, 2.5, 4.0), cap=(0.03, 0.03), flow=1)
    k.soft("jacket-shade", "torso", [(-0.104, -0.03, 0.052, 0.041, 0.062), (0.124, -0.032, 0.056, 0.054, 0.093), (0.352, -0.03, 0.056, 0.037, 0.072)], "sap-green", SHELL, 0.5, (4.3, 2.6, 4.1), line=False, flip_plan=True, proud=(-0.04, 0.01), flow=1)
    k.soft("neck", "neck", [(-0.01, 0, 0, 0.049, 0.049), (0.104, 0, 0, 0.046, 0.046)], "burnt-sienna-pale", SKIN, 0.82, (4.4, 2.8, 4.4), cap=(0.01, 0.008), flow=0)
    k.soft("head", "head", [(-0.052, -0.012, 0, 0.058, 0.052), (0.031, -0.004, 0, 0.097, 0.076), (0.124, 0.006, 0, 0.085, 0.07)], "burnt-sienna-pale", SKIN, 0.82, (5.0, 3.2, 5.0), cap=(0.02, 0.02), flow=1)
    k.soft("helmet", "head", [(0.062, 0.02, 0, 0.129, 0.104), (0.114, 0.018, 0, 0.137, 0.109), (0.176, 0.014, 0, 0.083, 0.068)], "alizarin-pale", HELMET, 0.8, (5.5, 3.6, 5.5), cap=(0.01, 0.019), flow=1)
    k.soft("helmet-touch", "head", [(0.09, -0.03, 0.03, 0.05, 0.05), (0.15, -0.024, 0.028, 0.045, 0.042)], "alizarin", HELMET, 0.5, (5.55, 3.65, 5.55), line=False, flip_plan=True, proud=(-0.03, 0.008), flow=0)

    k.tube("deck", "deck", [(-0.44, 0.115, 0, 0.03, 0.06), (0.0, 0.124, 0, 0.032, 0.075), (0.28, 0.122, 0, 0.03, 0.07)], "neutral-tint-pale", ALU, 0.7, (0.9, 0.6, 0.8))
    k.tube("scooter-neck", "deck", [(0.24, 0.125, 0, 0.03, 0.05), (0.372, 0.3, 0, 0.03, 0.03)], "neutral-tint", ALU, 0.45, (2.0, 4.0, 1.4))
    k.tube("stem", "stem", [(-0.26, 0, 0, 0.03, 0.04), (0.2, 0.003, 0, 0.03, 0.03), (0.7, 0, 0, 0.03, 0.03)], "neutral-tint", ALU, 0.45, (2.4, 4.45, 3.3))
    k.tube("bar", "stem", [(0.72, 0, -0.2, 0.03, 0.03), (0.722, 0, 0, 0.03, 0.03), (0.72, 0, 0.2, 0.03, 0.03)], "neutral-tint", ALU, 0.45, (5.8, 5.3, 3.4))
    wheel(k, "r", [0.108, 0.105, 0.109, 0.106, 0.108, 0.105], [0.046, 0.043, 0.048, 0.044, 0.047, 0.043], (0.8, 0.4, 1.0), ring_w=0.03, rim=0, hub=0)
    wheel(k, "f", [0.106, 0.109, 0.105, 0.108, 0.107, 0.105], [0.044, 0.048, 0.043, 0.046, 0.047, 0.043], (0.8, 4.7, 1.0), ring_w=0.03, rim=0, hub=0)
    ground(k.s, [(-0.5, 0.004), (0.0, 0.014), (0.5, 0.008), (0.75, -0.004), (0.1, -0.028), (-0.54, -0.01)], [(-0.12, 0.004), (0.1, 0.012), (0.4, -0.006), (0.15, -0.024), (-0.14, -0.012)], [(-0.4, -0.05), (0.2, -0.09), (0.8, -0.08), (0.4, -0.24), (-0.4, -0.18)])
    k.write(
        {
            "essence": text("A rider in a few wet touches: a sap-green torso with one deeper wash down its front, an arm stroke in two parts, ultramarine legs with one loose dark touch down the far one, a pale head under an alizarin helmet with one red touch; the scooter is a pale deck stroke, two neutral-tint strokes for neck and stem, a bar and two dark rings.", "Eine Person in wenigen nassen Tupfern: ein saftgrüner Rumpf mit einer tieferen Lavierung an der Vorderseite, ein Armstrich in zwei Teilen, ultramarine Beine mit einem lockeren dunklen Tupfer am fernen, ein heller Kopf unter einem Alizarin-Helm mit einem roten Tupfer; der Scooter ist ein heller Trittbrettstrich, zwei Neutraltinte-Striche für Hals und Lenksäule, ein Lenker und zwei dunkle Ringe."),
            "proportions": text("Deck, wheel size and bar height as measured; every stroke of the scooter is 60 mm thick (0.3 mm on paper) and the tyres are thick rings with a small eye, so the machine is heavier than built.", "Trittbrett, Radgrösse und Lenkerhöhe wie gemessen; jeder Strich des Scooters ist 60 mm stark (0,3 mm auf dem Papier), die Reifen sind dicke Ringe mit kleinem Auge, das Fahrzeug ist also kräftiger als gebaut."),
            "simplified": text("Soft bodies of two placed sections; the hand is part of the forearm, the seat part of thighs and jacket hem; fork, steerer and stem are one stroke, deck and stays one.", "Weiche Körper aus zwei gesetzten Schnitten; die Hand ist Teil des Unterarms, das Gesäss Teil der Oberschenkel und des Jackensaums; Gabel, Gabelschaft und Lenksäule sind ein Strich, Trittbrett und Streben einer."),
            "omitted": text("Face, gloves, hood, the cool glaze, second washes on the near leg; fenders, rims, hubs, lights, every graphite stroke.", "Gesicht, Handschuhe, Kapuze, die kühle Lasur, Zweitlavierungen am nahen Bein; Schutzbleche, Felgen, Naben, Lichter, jeder Graphitstrich."),
        },
        {
            "essence": text("One soft body per mass: torso, two arm parts and two leg parts a side, head and helmet; one proud second wash down the torso, one down a leg, one touch on the helmet; the scooter as four thick strokes and two fat rings.", "Ein weicher Körper je Masse: Rumpf, zwei Armteile und zwei Beinteile je Seite, Kopf und Helm; eine vorstehende Zweitlavierung am Rumpf, eine an einem Bein, ein Tupfer am Helm; der Scooter als vier kräftige Striche und zwei dicke Ringe."),
            "proportions": text("As the drawing of this scale; strokes 60 mm, second washes proud by 25 to 40 mm.", "Wie die Zeichnung dieses Massstabs; Striche 60 mm, Zweitlavierungen stehen 25 bis 40 mm vor."),
            "simplified": text("Hands merged into the forearms, seat into thighs and hem; fork and stem one stroke.", "Hände in den Unterarmen, Gesäss in Oberschenkeln und Saum aufgegangen; Gabel und Lenksäule ein Strich."),
            "omitted": text("Face, hood, fenders, rims, lights, the ground stroke.", "Gesicht, Kapuze, Schutzbleche, Felgen, Lichter, der Bodenstrich."),
        },
        NOTES,
    )


def scale500():
    k = Kit(PATH, 500)
    for side, m, z in (("l", 1, (1.0, 2.0, 2.2)), ("r", -1, (2.0, 2.0, 2.2))):
        k.soft(f"shank-{side}", f"shank-{side}", [(0.0, -0.006, 0, 0.072, 0.07), (0.47, 0.006, 0, 0.07, 0.07)], "ultramarine-pale", TROUSER, 0.78, z, cap=(0.03, 0.04), flow=0)
        k.soft(f"thigh-{side}", f"thigh-{side}", [(0.0, 0.006, 0.004 * m, 0.088, 0.082), (0.418, 0.0, 0, 0.074, 0.072)], "ultramarine-pale", TROUSER, 0.78, (z[0] + 0.1, z[1] + 0.2, z[2] + 0.8), cap=(0.04, 0.03), flow=0)
    k.soft("torso", "torso", [(-0.23, 0.012, 0, 0.098, 0.155), (0.104, -0.002, 0, 0.108, 0.17), (0.414, 0.004, 0, 0.103, 0.184), (0.518, -0.012, 0, 0.057, 0.078)], "sap-green-pale", SHELL, 0.8, (4.2, 2.5, 4.0), cap=(0.04, 0.02), flow=1)
    for side, layer in (("l", 1.35), ("r", 6.8)):
        k.soft(f"sleeve-{side}", f"arm-{side}", [(-.003, .003, 0, .059, .057), (.326, 0, 0, .048, .047)], "sap-green-pale", SHELL, .8, (layer, 5.0, 4.2), cap=(.022, .015), flow=1)
        k.soft(f"cuff-{side}", f"forearm-{side}", [(0, 0, 0, .049, .048), (.257, .004, 0, .038, .041)], "sap-green-pale", SHELL, .8, (layer+.1, 5.1, 4.3), cap=(.012, .009), flow=1)
        k.soft(f"glove-{side}", f"hand-{side}", [(0, .002, 0, .029, .035), (.079, .006, 0, .032, .044), (.154, .011, 0, .021, .032)], "sepia", GLOVE, .35, (layer+.2, 5.4, 4.4), cap=(.005, .012), flow=1)
    k.soft("drop", "torso", [(-0.165, -0.03, 0.04, 0.062, 0.093), (0.124, -0.03, 0.05, 0.072, 0.104)], "sap-green", SHELL, 0.5, (4.3, 2.6, 4.1), line=False, flip_plan=True, proud=(-0.06, 0.02), flow=0)
    k.soft("head", "head", [(-0.041, -0.01, 0, 0.078, 0.077), (0.114, 0.006, 0, 0.089, 0.077)], "burnt-sienna-pale", SKIN, 0.82, (5.0, 3.2, 5.0), flow=0)
    k.soft("helmet", "head", [(0.072, 0.02, 0, 0.126, 0.105), (0.166, 0.014, 0, 0.093, 0.083)], "alizarin-pale", HELMET, 0.8, (5.5, 3.6, 5.5), cap=(0.02, 0.03), flow=0)
    k.tube("deck", "deck", [(-0.43, 0.108, 0, 0.055, 0.07), (0.0, 0.12, 0, 0.055, 0.075), (0.3, 0.13, 0, 0.055, 0.07)], "neutral-tint-pale", ALU, 0.7, (0.9, 0.6, 0.8))
    k.tube("stem", "stem", [(-0.26, 0, 0, 0.055, 0.055), (0.2, 0.003, 0, 0.055, 0.055), (0.68, 0, 0, 0.055, 0.075)], "neutral-tint", ALU, 0.45, (2.4, 4.45, 3.3))
    for name, z in (("r", (0.8, 0.4, 1.0)), ("f", (0.8, 4.7, 1.0))):
        k.disc(f"wheel-{name}", f"wheel-{name}", (0, 0), -0.035, 0.035, (0.108, 0.106), "neutral-tint", RUBBER, 0.4, z)
    ground(k.s, [(-0.5, 0.006), (0.0, 0.018), (0.5, 0.012), (0.75, -0.006), (0.1, -0.034), (-0.54, -0.012)], [(-0.14, 0.006), (0.15, 0.016), (0.44, -0.008), (0.1, -0.034)], [(-0.4, -0.06), (0.2, -0.1), (0.8, -0.08), (0.4, -0.28), (-0.4, -0.2)])
    k.write(
        {
            "essence": text("A blot on a dash: a pale sap-green torso wash that runs out into the arms, one drop of full green low on its front, ultramarine leg strokes, a pale head dot under an alizarin touch; the scooter is one pale deck stroke between two dark wheel touches and one neutral-tint stem line up to the hands.", "Ein Klecks auf einem Strich: eine helle saftgrüne Rumpflavierung, die in die Arme ausläuft, ein Tropfen volles Grün tief an der Vorderseite, ultramarine Beinstriche, ein heller Kopfpunkt unter einem Alizarin-Tupfer; der Scooter ist ein heller Trittbrettstrich zwischen zwei dunklen Radtupfern und eine Neutraltinte-Lenksäule bis zu den Händen."),
            "proportions": text("1.08 m long, 1.92 m to the helmet, 0.42 m across the arms; wheels 0.22 m. No touch is thinner than 110 to 150 mm (0.2 to 0.3 mm on paper), so legs, deck and stem are far heavier than built.", "1,08 m lang, 1,92 m bis zum Helm, 0,42 m über die Arme; Räder 0,22 m. Kein Tupfer ist dünner als 110 bis 150 mm (0,2 bis 0,3 mm auf dem Papier), Beine, Trittbrett und Lenksäule sind daher viel kräftiger als gebaut."),
            "simplified": text("Sleeves, forearms and gloves follow each joint to the bar; thigh and shank stay two strokes a side so the kick still reads, the foot is the end of the shank; the wheels are full touches, deck with stays one stroke, fork with stem one stroke.", "Ärmel, Unterarme und Handschuhe folgen ihren Gelenken bis zum Lenker; Ober- und Unterschenkel bleiben zwei Striche je Seite, damit der Abstoss lesbar bleibt, der Fuss ist das Ende des Unterschenkels; die Räder sind volle Tupfer, Trittbrett mit Streben ein Strich, Gabel mit Lenksäule ein Strich."),
            "omitted": text("Neck, hair, face, fingers, feet, every graphite stroke and paper light; bar, scooter neck, fenders, lights.", "Hals, Haar, Gesicht, Finger, Füsse, jeder Graphitstrich und jedes Papierlicht; Lenker, Scooter-Hals, Schutzbleche, Lichter."),
        },
        {
            "essence": text("The blot as bodies: a soft torso with a jointed sleeves and gloves reaching the bar, a proud drop, two strokes per leg, head and helmet cap; a deck stroke, a stem stroke and two wheel discs.", "Der Klecks als Körper: ein weicher Rumpf mit beweglichen Ärmeln und Handschuhen bis zum Lenker, ein vorstehender Tropfen, zwei Striche je Bein, Kopf und Helmkappe; ein Trittbrettstrich, ein Lenksäulenstrich und zwei Radscheiben."),
            "proportions": text("As the drawing of this scale; strokes 110 to 150 mm, the drop proud by 60 mm.", "Wie die Zeichnung dieses Massstabs; Striche 110 bis 150 mm, der Tropfen steht 60 mm vor."),
            "simplified": text("Three brushstrokes per side follow shoulder, elbow and wrist; the wheels are solid discs.", "Drei Pinselstriche je Seite folgen Schulter, Ellbogen und Handgelenk; die Räder sind volle Scheiben."),
            "omitted": text("Neck, hair, fingers, feet, bar, fenders, lights, the ground stroke.", "Hals, Haar, Finger, Füsse, Lenker, Schutzbleche, Lichter, der Bodenstrich."),
        },
        NOTES,
    )


SCALES = {"50": scale50, "100": scale100, "200": scale200, "500": scale500}
for name in sys.argv[1:] or SCALES:
    SCALES[name]()
