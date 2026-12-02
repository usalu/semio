"""🚲️ The cyclist, handcrafted futuristic at every scale: a rider in a plated jacket with a cyan reflector band and a vented dome helmet on a step-through bicycle of chamfered strut plates whose wheels are cyan light rings, with faceted fenders, a carrier deck with a magenta tail lamp, a white head lamp and a companion shard at the left shoulder."""
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from bench_c import Fig, box, octa, sym

F = Fig("👤️humans/cyclist", {"hull-deep": "softshell", "hull": "softshell", "hull-lift": "softshell", "visor": "skin", "holo": "steel", "cyan": "steel", "magenta": "steel", "glow": "steel"},
        {**{f"{b}-{s}": m for s in "lr" for b, m in {"thigh": "stretch-trouser", "shank": "stretch-trouser", "foot": "canvas-sneaker", "toe": "canvas-sneaker", "hand": "leather-glove", "crank": "steel", "pedal": "steel"}.items()}, "head": "eps-helmet", "neck": "skin", "pelvis": "stretch-trouser", "frame": "steel", "front-wheel": "rubber", "rear-wheel": "rubber"})
SIDES = (("l", 1), ("r", -1))


def span(s, a, b):
    return (a, b) if s > 0 else (-b, -a)


def arc(cx, cy, outer, inner, angles):
    """🌙️ A faceted fender: straight segments between the given angles about a wheel centre."""
    at = lambda r, a: (cx + r * math.cos(math.radians(a)), cy + r * math.sin(math.radians(a)))
    return [at(outer, a) for a in angles] + [at(inner, a) for a in reversed(angles)]


def scale50():
    d = F.at(50)
    d.plate("frame", "tube-down", "hull", [(0.43, 0.32), (0.465, 0.29), (0.895, 0.72), (0.862, 0.752)], -0.022, 0.022)
    d.plate("frame", "tube-seat", "hull", [(0.435, 0.3), (0.47, 0.31), (0.325, 0.775), (0.29, 0.765)], -0.018, 0.018)
    d.plate("frame", "seatpost", "hull-deep", [(0.296, 0.765), (0.322, 0.772), (0.292, 0.875), (0.268, 0.868)], -0.012, 0.012)
    d.plate("frame", "tube-head", "hull-lift", [(0.862, 0.7), (0.897, 0.71), (0.85, 0.856), (0.812, 0.845)], -0.024, 0.024)
    d.plate("frame", "headlamp", "glow", box(0.9, 0.695, 0.94, 0.74, 0.008), -0.022, 0.022)
    d.plate("frame", "stem", "hull-deep", [(0.815, 0.85), (0.845, 0.858), (0.882, 0.99), (0.852, 1.0)], -0.016, 0.016)
    d.plate("frame", "stem-top", "hull-lift", box(0.79, 0.98, 0.878, 1.006, 0.006), -0.02, 0.02)
    d.plate("frame", "bar", "hull-deep", octa(0.8, 0.993, 0.013), -0.25, 0.25)
    d.plate("frame", "fork-crown", "hull-lift", box(0.862, 0.676, 0.9, 0.71, 0.008), -0.06, 0.06)
    d.plate("frame", "bottom-bracket", "hull-deep", octa(0.45, 0.3, 0.03), -0.04, 0.04)
    d.plate("frame", "chain-guard", "hull-lift", [(0.058, 0.3), (0.1, 0.264), (0.52, 0.264), (0.554, 0.3), (0.554, 0.37), (0.52, 0.405), (0.1, 0.405), (0.058, 0.37)], -0.072, -0.06)
    d.plate("frame", "chain-light", "cyan", box(0.12, 0.328, 0.5, 0.342), -0.076, -0.072)
    d.plate("frame", "saddle", "hull-deep", [(0.16, 0.89), (0.18, 0.866), (0.4, 0.87), (0.425, 0.9), (0.4, 0.924), (0.2, 0.924)], -0.06, 0.06, mat="leather-saddle")
    d.plate("frame", "fender-rear", "hull", arc(0, 0.34, 0.366, 0.348, (180, 135, 90, 45, 20)), -0.028, 0.028)
    d.plate("frame", "fender-front", "hull", arc(1.05, 0.34, 0.366, 0.348, (170, 135, 90, 45, 0, -20)), -0.028, 0.028)
    d.plate("frame", "carrier", "hull-lift", box(-0.119, 0.728, 0.22, 0.742), -0.072, 0.072)
    d.plate("frame", "tail-lamp", "magenta", box(-0.141, 0.693, -0.119, 0.735, 0.006), -0.035, 0.035)
    for side, s in SIDES:
        far = s > 0
        d.plate("frame", f"grip-{side}", "hull-lift", octa(0.8, 0.993, 0.02), *span(s, 0.2, 0.302), mat="rubber", far=far)
        d.plate("frame", f"grip-light-{side}", "cyan", octa(0.8, 0.993, 0.02), *span(s, 0.302, 0.314), far=far)
        d.plate("frame", f"fork-{side}", "hull", [(0.868, 0.69), (0.9, 0.7), (1.066, 0.345), (1.036, 0.335)], *span(s, 0.036, 0.062), far=far)
        d.plate("frame", f"chainstay-{side}", "hull", [(-0.012, 0.322), (0.44, 0.292), (0.44, 0.33), (-0.012, 0.36)], *span(s, 0.042, 0.068), far=far)
        d.plate("frame", f"seatstay-{side}", "hull", [(-0.01, 0.352), (0.03, 0.345), (0.33, 0.735), (0.298, 0.75)], *span(s, 0.042, 0.066), far=far)
        d.plate("frame", f"saddle-wing-{side}", "hull-deep", [(0.16, 0.89), (0.18, 0.87), (0.3, 0.872), (0.3, 0.924), (0.2, 0.924)], *span(s, 0.06, 0.1), mat="leather-saddle", far=far)
        d.plate("frame", f"carrier-leg-{side}", "hull-deep", [(-0.012, 0.355), (0.02, 0.355), (-0.03, 0.73), (-0.07, 0.73)], *span(s, 0.064, 0.078), far=far)
        d.plate(f"crank-{side}", f"crank-{side}", "hull-deep", box(-0.012, -0.02, 0.182, 0.02, 0.008), *span(s, 0.072, 0.086), far=far)
        d.plate(f"pedal-{side}", f"pedal-{side}", "hull-lift", box(-0.052, -0.013, 0.052, 0.013), *span(s, 0.094, 0.176), far=far)
    for w, half in (("rear-wheel", 0.068), ("front-wheel", 0.055)):
        d.ring(w, f"{w}-ring", "cyan", (0, 0), 0.34, 0.306, -0.02, 0.02)
        d.ring(w, f"{w}-rotor", "hull-deep", (0, 0), 0.2, 0.13, -0.012, 0.012, mat="steel")
        d.plate(w, f"{w}-hub", "magenta", octa(0, 0, 0.03), -half, half, mat="steel")
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "arm", "forearm", "hand"))
        d.tube(T, f"thigh-{side}", "hull", [(-0.05, 0.08), (0.04, 0.087), (0.37, 0.068), (0.44, 0.052)], ls=0.9)
        d.plate(K, f"knee-joint-{side}", "hull-deep", octa(0, 0, 0.04), -0.044, 0.044)
        d.plate(K, f"knee-{side}", "hull-lift", [(-0.04, 0.018), (-0.04, 0.042), (-0.02, 0.058), (0.03, 0.056), (0.044, 0.038), (0.03, 0.018)], -0.033, 0.033)
        d.plate(K, f"shank-{side}", "hull", [(0.03, -0.068), (0.03, 0.043), (0.29, 0.043), (0.425, 0.035), (0.425, -0.039), (0.29, -0.049), (0.115, -0.073)], -0.049, 0.049)
        d.plate(K, f"shin-light-{side}", "cyan", [(0.07, 0.043), (0.07, 0.055), (0.25, 0.055), (0.25, 0.043)], -0.011, 0.011)
        d.tube(K, f"clip-{side}", "hull-lift", [(0.3, 0.05), (0.346, 0.048)])
        d.plate(Ft, f"shoe-{side}", "hull-deep", F.sag(Ft, [(0.19, 0.1), (0.38, 0.1), (0.38, 0.132), (0.325, 0.19), (0.225, 0.196), (0.19, 0.172)]), -0.043, 0.043)
        d.plate(Ft, f"sole-{side}", "magenta", F.sag(Ft, box(0.19, 0.086, 0.38, 0.1)), -0.046, 0.046)
        d.plate(To, f"toe-{side}", "hull-deep", F.sag(To, [(0.38, 0.1), (0.44, 0.1), (0.452, 0.108), (0.452, 0.12), (0.38, 0.132)]), -0.043, 0.043)
        d.plate(To, f"toe-sole-{side}", "magenta", F.sag(To, box(0.38, 0.086, 0.447, 0.1)), -0.046, 0.046)
        d.tube(A, f"pauldron-{side}", "hull-lift", [(-0.04, 0.028), (-0.016, 0.054), (0.042, 0.054), (0.072, 0.034)])
        d.tube(A, f"arm-{side}", "hull", [(0.058, 0.048), (0.29, 0.043), (0.319, 0.03)])
        d.plate(Fa, f"elbow-joint-{side}", "hull-deep", octa(0, 0, 0.031), -0.035, 0.035)
        d.tube(Fa, f"gauntlet-{side}", "hull-lift", [(0.014, 0.036), (0.066, 0.044), (0.21, 0.04), (0.236, 0.03)])
        d.tube(Fa, f"gauntlet-light-{side}", "cyan", [(0.086, 0.0465), (0.11, 0.046)])
        d.plate(H, f"glove-{side}", "hull-deep", [(-0.02, -0.018), (-0.02, 0.021), (0.096, 0.021), (0.121, 0.0), (0.121, -0.048), (0.096, -0.062), (0.068, -0.062), (0.068, -0.018)], -0.042, 0.042)
        d.plate(H, f"knuckles-{side}", "hull", [(0.068, 0.004), (0.068, 0.026), (0.101, 0.026), (0.125, 0.004)], -0.038, 0.038)
        d.plate(H, f"thumb-{side}", "hull", [(0.0, -0.058), (0.0, -0.018), (0.097, -0.018), (0.097, -0.038), (0.03, -0.06)], *span(s, -0.051, -0.042))
        d.plate("head", f"comm-{side}", "magenta", octa(-0.01, 0.02, 0.019), *span(s, 0.068, 0.077), mat="skin")
        d.plate("head", f"vent-{side}", "cyan", [(0.146, -0.07), (0.166, -0.04), (0.166, 0.03), (0.146, 0.06), (0.152, 0.064), (0.173, 0.032), (0.173, -0.042), (0.152, -0.074)], *span(s, 0.036, 0.048), far=False)
    d.slab("pelvis", "pelvis", "hull-deep", sym([(-0.108, 0.106), (-0.04, 0.166), (0.088, 0.162)]), -0.074, 0.114)
    d.slab("torso", "waist", "hull", sym([(-0.118, 0.166), (0.0, 0.16), (0.21, 0.178)]), -0.154, 0.116)
    d.slab("torso", "waist-core", "hull-deep", box(0.1, -0.16, 0.3, 0.16), -0.14, 0.104)
    d.slab("torso", "reflector", "cyan", box(0.214, -0.172, 0.24, 0.172), -0.158, 0.118)
    d.slab("torso", "chest", "hull", sym([(0.244, 0.182), (0.3, 0.192), (0.39, 0.19), (0.44, 0.156), (0.468, 0.088)]), -0.154, 0.118)
    d.slab("torso", "breast", "hull-lift", sym([(0.262, 0.14), (0.3, 0.15), (0.378, 0.146), (0.424, 0.098)]), -0.167, -0.154)
    d.slab("torso", "chevron", "magenta", [(0.33, -0.058), (0.288, 0), (0.33, 0.058), (0.355, 0.058), (0.313, 0), (0.355, -0.058)], -0.174, -0.167)
    d.slab("torso", "zip", "cyan", box(0.03, -0.007, 0.19, 0.007), -0.161, -0.154)
    d.slab("torso", "pack", "hull", sym([(0.262, 0.096), (0.41, 0.096)]), 0.118, 0.124)
    d.slab("torso", "spine-light", "cyan", box(0.28, -0.019, 0.39, 0.019), 0.124, 0.13)
    d.plate("neck", "neck", "hull-deep", box(-0.03, -0.058, 0.126, 0.02), -0.048, 0.048)
    d.plate("neck", "collar", "hull", [(-0.035, -0.086), (-0.035, 0.06), (0.03, 0.06), (0.058, 0.03), (0.058, -0.068)], -0.079, 0.079, mat="softshell")
    d.plate("head", "jaw", "hull", [(-0.08, -0.072), (-0.08, 0.038), (-0.03, 0.092), (0.03, 0.092), (0.03, -0.111), (-0.038, -0.111)], -0.068, 0.068, mat="skin")
    d.plate("head", "dome", "hull-lift", [(0.02, -0.121), (0.02, 0.14), (0.096, 0.14), (0.144, 0.097), (0.18, 0.03), (0.18, -0.048), (0.144, -0.101), (0.087, -0.121)], -0.068, 0.068)
    for side, s in SIDES:
        d.plate("head", f"dome-side-{side}", "hull-lift", [(0.034, -0.096), (0.034, 0.111), (0.087, 0.111), (0.125, 0.077), (0.154, 0.02), (0.154, -0.038), (0.125, -0.082), (0.077, -0.096)], *span(s, 0.068, 0.105), far=False)
    d.plate("head", "visor", "cyan", [(-0.038, -0.115), (-0.038, -0.058), (0.02, -0.034), (0.02, -0.115)], -0.072, 0.072, mat="skin")
    d.plate("head", "vent-crest", "cyan", [(0.144, -0.101), (0.18, -0.048), (0.18, 0.03), (0.144, 0.097), (0.151, 0.101), (0.188, 0.032), (0.188, -0.05), (0.151, -0.106)], -0.007, 0.007)
    d.plate("head", "tail", "hull-deep", [(-0.136, 0.088), (-0.136, 0.146), (0.038, 0.153), (0.053, 0.14), (0.0, 0.097)], -0.02, 0.02, mat="hair")
    d.tube("torso", "companion", "holo", [(0.5, 0.01), (0.532, 0.03), (0.542, 0.03), (0.574, 0.01)], at=(0.06, 0.2), role="body", far=False)
    d.tube("torso", "companion-eye", "magenta", [(0.531, 0.032), (0.543, 0.032)], at=(0.06, 0.2), far=False)
    d.decide(
        essence=("A rider in a plated jacket on a step-through bicycle of chamfered strut plates: down tube, seat tube with a dark post, a lit head tube with a white head lamp, fork crown and blades, chain and seat stays, a raised chain guard with a cyan line, faceted fenders, a carrier deck on dark legs with a magenta tail lamp, a stepped saddle, a bar with grips and cyan bar-end lights, cranks and pedal plates, wheels as cyan light rings around a floating rotor with a magenta hub; the rider wears thigh shells, knee plates, greaves with a cyan shin light and a trouser clip, shoes on magenta soles, a waist shell, a cyan reflector band, a chest shell with breast plate, magenta chevron and cyan zip seam, pauldrons, gauntlets with a cyan band, fist gloves, a domed helmet in two tiers with three cyan vent lights over a cyan visor, and a companion shard hovers at the left shoulder.", "Eine Fahrerin in Plattenjacke auf einem Tiefeinsteigerrad aus gefasten Strebenplatten: Unterrohr, Sitzrohr mit dunkler Stütze, ein belichtetes Steuerrohr mit weißem Scheinwerfer, Gabelbrücke und Scheiden, Ketten- und Sitzstreben, ein erhabener Kettenschutz mit cyanfarbener Linie, facettierte Schutzbleche, ein Gepäckträgerdeck auf dunklen Beinen mit magentafarbenem Rücklicht, ein gestufter Sattel, ein Lenker mit Griffen und cyanfarbenen Endlichtern, Kurbeln und Pedalplatten, Räder als cyanfarbene Lichtringe um einen schwebenden Rotor mit magentafarbener Nabe; die Fahrerin trägt Oberschenkelschalen, Knieplatten, Beinschienen mit cyanfarbenem Schienbeinlicht und Hosenklammer, Schuhe auf magentafarbenen Sohlen, eine Taillenschale, ein cyanfarbenes Reflektorband, eine Brustschale mit Brustplatte, magentafarbenem Winkel und cyanfarbener Reißverschlussfuge, Schulterstücke, Stulpen mit Cyanband, Fausthandschuhe, einen zweistufigen Kuppelhelm mit drei cyanfarbenen Lüftungslichtern über cyanfarbenem Visier, und ein Begleitsplitter schwebt an der linken Schulter."),
        proportions=("Bicycle 1.78 m long with 0.68 m wheels on a 1.05 m wheelbase, bar 0.63 m wide at 0.99 m, saddle at 0.92 m; the rider's joints, the crank axis, the pedal axes and the wheel axles are the measured ones, so pedalling turns on the same points; straight edges, 45° chamfers, octagonal limbs, wheels the only circles.", "Fahrrad 1,78 m lang mit 0,68-m-Rädern auf 1,05 m Radstand, Lenker 0,63 m breit auf 0,99 m, Sattel auf 0,92 m; die Gelenke der Fahrerin, die Kurbelachse, die Pedalachsen und die Radachsen sind die gemessenen, sodass das Treten um dieselben Punkte dreht; gerade Kanten, 45°-Fasen, achteckige Glieder, Räder die einzigen Kreise."),
        simplified=("Round tubes are square strut plates, the swept bar is a straight bar, the fenders are faceted arcs of five and six segments, tyre, rim and spokes are a light ring with a rotor, the carrier rack is a deck plate, the chain with its rings is the guard, jacket and trousers are suit plates, the bicycle helmet is a dome over a jaw plate, each glove a fist of palm, knuckle plate and thumb.", "Runde Rohre sind kantige Strebenplatten, der geschwungene Lenker ist eine gerade Stange, die Schutzbleche sind facettierte Bögen aus fünf und sechs Segmenten, Reifen, Felge und Speichen sind ein Lichtring mit Rotor, der Gepäckträger ist eine Deckplatte, die Kette mit ihren Blättern ist der Kettenschutz, Jacke und Hose sind Anzugplatten, der Fahrradhelm ist eine Kuppel über einer Kieferplatte, jeder Handschuh eine Faust aus Handfläche, Knöchelplatte und Daumen."),
        omitted=("Face, ears, single fingers, helmet straps, spokes, chain, brakes and levers, bell, kickstand, fender stays, saddle springs and rails, dropouts, headset.", "Gesicht, Ohren, einzelne Finger, Helmriemen, Speichen, Kette, Bremsen und Hebel, Klingel, Ständer, Schutzblechstreben, Sattelfedern und -streben, Ausfallenden, Steuersatz."))


def scale100():
    d = F.at(100)
    d.plate("frame", "tube-down", "hull", [(0.428, 0.322), (0.467, 0.288), (0.897, 0.718), (0.86, 0.754)], -0.024, 0.024)
    d.plate("frame", "tube-seat", "hull", [(0.432, 0.298), (0.472, 0.31), (0.3, 0.875), (0.262, 0.866)], -0.02, 0.02)
    d.plate("frame", "tube-head", "hull-lift", [(0.862, 0.69), (0.9, 0.7), (0.88, 0.99), (0.83, 1.0), (0.812, 0.845)], -0.024, 0.024)
    d.plate("frame", "headlamp", "glow", box(0.9, 0.692, 0.94, 0.744), -0.024, 0.024)
    d.plate("frame", "bar", "hull-deep", octa(0.8, 0.993, 0.018), -0.314, 0.314, mat="rubber")
    d.plate("frame", "chain-guard", "hull-lift", [(0.058, 0.3), (0.1, 0.264), (0.52, 0.264), (0.554, 0.3), (0.554, 0.37), (0.52, 0.405), (0.1, 0.405), (0.058, 0.37)], -0.074, -0.05)
    d.plate("frame", "saddle", "hull-deep", [(0.16, 0.89), (0.184, 0.866), (0.4, 0.87), (0.425, 0.9), (0.4, 0.924), (0.2, 0.924)], -0.09, 0.09, mat="leather-saddle")
    d.plate("frame", "fender-rear", "hull", arc(0, 0.34, 0.367, 0.342, (180, 135, 90, 45, 20)), -0.03, 0.03)
    d.plate("frame", "fender-front", "hull", arc(1.05, 0.34, 0.366, 0.342, (170, 135, 90, 45, 0, -20)), -0.03, 0.03)
    d.plate("frame", "carrier", "hull-lift", box(-0.119, 0.715, 0.22, 0.742), -0.072, 0.072)
    d.plate("frame", "tail-lamp", "magenta", box(-0.146, 0.69, -0.119, 0.742), -0.036, 0.036)
    for side, s in SIDES:
        far = s > 0
        d.plate("frame", f"fork-{side}", "hull", [(0.862, 0.69), (0.9, 0.7), (1.07, 0.345), (1.032, 0.335)], *span(s, 0.034, 0.062), far=far)
        d.plate("frame", f"chainstay-{side}", "hull", [(-0.012, 0.32), (0.44, 0.29), (0.44, 0.332), (-0.012, 0.362)], *span(s, 0.042, 0.07), far=far)
        d.plate("frame", f"seatstay-{side}", "hull", [(-0.012, 0.354), (0.032, 0.345), (0.334, 0.735), (0.296, 0.752)], *span(s, 0.042, 0.07), far=far)
        d.plate(f"crank-{side}", f"crank-{side}", "hull-deep", box(-0.014, -0.022, 0.184, 0.022), *span(s, 0.068, 0.092), far=far)
        d.plate(f"pedal-{side}", f"pedal-{side}", "hull-lift", box(-0.052, -0.015, 0.052, 0.015), *span(s, 0.092, 0.176), far=far)
    for w, half in (("rear-wheel", 0.068), ("front-wheel", 0.055)):
        d.ring(w, f"{w}-ring", "cyan", (0, 0), 0.34, 0.302, -0.02, 0.02)
        d.plate(w, f"{w}-hub", "hull-deep", octa(0, 0, 0.032), -half, half, mat="steel")
    for side, s in SIDES:
        T, K, Ft, To, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "toe", "arm", "forearm", "hand"))
        d.tube(T, f"thigh-{side}", "hull", [(-0.05, 0.08), (0.04, 0.088), (0.37, 0.07), (0.44, 0.054)], ls=0.9)
        d.plate(K, f"shank-{side}", "hull", [(-0.034, -0.058), (-0.034, 0.038), (-0.01, 0.058), (0.04, 0.056), (0.29, 0.045), (0.425, 0.037), (0.425, -0.041), (0.29, -0.051), (0.115, -0.073)], -0.05, 0.05)
        d.plate(K, f"shin-light-{side}", "cyan", [(0.07, 0.05), (0.07, 0.07), (0.25, 0.064), (0.25, 0.044)], -0.013, 0.013)
        d.plate(Ft, f"shoe-{side}", "hull-deep", F.sag(Ft, [(0.19, 0.086), (0.38, 0.086), (0.38, 0.132), (0.325, 0.19), (0.225, 0.196), (0.19, 0.17)]), -0.045, 0.045)
        d.plate(To, f"toe-{side}", "hull-deep", F.sag(To, [(0.38, 0.086), (0.432, 0.086), (0.452, 0.106), (0.452, 0.12), (0.38, 0.132)]), -0.045, 0.045)
        d.tube(A, f"arm-{side}", "hull", [(-0.04, 0.032), (-0.014, 0.054), (0.048, 0.054), (0.086, 0.048), (0.319, 0.04)])
        d.tube(Fa, f"gauntlet-{side}", "hull-lift", [(-0.02, 0.034), (0.066, 0.044), (0.251, 0.036)])
        d.tube(Fa, f"gauntlet-light-{side}", "cyan", [(0.082, 0.048), (0.112, 0.047)])
        d.plate(H, f"glove-{side}", "hull-deep", [(-0.02, -0.018), (-0.02, 0.023), (0.101, 0.023), (0.124, 0.0), (0.124, -0.042), (0.104, -0.062), (0.068, -0.062), (0.068, -0.018)], -0.043, 0.043)
    d.slab("pelvis", "pelvis", "hull-deep", sym([(-0.108, 0.108), (-0.04, 0.166), (0.088, 0.162)]), -0.074, 0.114)
    d.slab("torso", "waist", "hull", sym([(-0.118, 0.166), (0.0, 0.16), (0.2, 0.178)]), -0.156, 0.118)
    d.slab("torso", "reflector", "cyan", box(0.2, -0.172, 0.23, 0.172), -0.148, 0.11)
    d.slab("torso", "chest", "hull", sym([(0.23, 0.18), (0.3, 0.192), (0.39, 0.19), (0.44, 0.156), (0.468, 0.088)]), -0.167, 0.124)
    d.slab("torso", "chevron", "magenta", [(0.336, -0.068), (0.286, 0), (0.336, 0.068), (0.37, 0.068), (0.32, 0), (0.37, -0.068)], -0.181, -0.167)
    d.slab("torso", "spine-light", "cyan", box(0.27, -0.019, 0.41, 0.019), 0.124, 0.135)
    d.plate("neck", "collar", "hull", [(-0.035, -0.086), (-0.035, 0.06), (0.048, 0.06), (0.126, 0.02), (0.126, -0.058), (0.058, -0.078)], -0.079, 0.079, mat="softshell")
    d.plate("head", "jaw", "hull", [(-0.08, -0.072), (-0.08, 0.038), (-0.03, 0.092), (0.03, 0.092), (0.03, -0.111), (-0.038, -0.111)], -0.07, 0.07, mat="skin")
    d.plate("head", "dome", "hull-lift", [(0.02, -0.121), (0.02, 0.14), (0.096, 0.14), (0.144, 0.097), (0.18, 0.03), (0.18, -0.048), (0.144, -0.101), (0.087, -0.121)], -0.07, 0.07)
    for side, s in SIDES:
        d.plate("head", f"dome-side-{side}", "hull-lift", [(0.04, -0.092), (0.04, 0.108), (0.087, 0.108), (0.123, 0.073), (0.15, 0.02), (0.15, -0.038), (0.123, -0.079), (0.077, -0.092)], *span(s, 0.07, 0.105), far=False)
    d.plate("head", "visor", "cyan", [(-0.043, -0.117), (-0.043, -0.058), (0.02, -0.034), (0.02, -0.117)], -0.075, 0.075, mat="skin")
    d.plate("head", "vent-crest", "cyan", [(0.144, -0.101), (0.18, -0.048), (0.18, 0.03), (0.144, 0.097), (0.155, 0.104), (0.193, 0.033), (0.193, -0.052), (0.155, -0.109)], -0.0125, 0.0125)
    d.tube("torso", "companion", "holo", [(0.495, 0.012), (0.532, 0.034), (0.542, 0.034), (0.579, 0.012)], at=(0.06, 0.2), role="body", far=False)
    d.decide(
        essence=("Panel level: a rider in a plated jacket on a bicycle of one strut plate per member: down tube, seat tube, a head plate with a white head lamp, fork blades, chain and seat stays, a chain guard, faceted fenders, a carrier deck with a magenta tail lamp, a saddle, a bar, cranks, pedals and wheels as cyan light rings with a dark hub; thigh shells, greaves with a cyan shin light, shoes with toe caps, a waist shell, the cyan reflector band, a chest shell with the magenta chevron and a cyan spine light, arm shells, gauntlets with a cyan band, fist gloves, a domed two-tier helmet with a cyan vent crest over a cyan visor, and the companion shard hovering at the left shoulder.", "Paneelstufe: eine Fahrerin in Plattenjacke auf einem Fahrrad mit einer Strebenplatte je Glied: Unterrohr, Sitzrohr, eine Kopfplatte mit weißem Scheinwerfer, Gabelscheiden, Ketten- und Sitzstreben, ein Kettenschutz, facettierte Schutzbleche, ein Gepäckträgerdeck mit magentafarbenem Rücklicht, ein Sattel, ein Lenker, Kurbeln, Pedale und Räder als cyanfarbene Lichtringe mit dunkler Nabe; Oberschenkelschalen, Beinschienen mit cyanfarbenem Schienbeinlicht, Schuhe mit Zehenkappen, eine Taillenschale, das cyanfarbene Reflektorband, eine Brustschale mit magentafarbenem Winkel und cyanfarbenem Rückenlicht, Armschalen, Stulpen mit Cyanband, Fausthandschuhe, ein zweistufiger Kuppelhelm mit cyanfarbenem Lüftungskamm über cyanfarbenem Visier und der Begleitsplitter, der an der linken Schulter schwebt."),
        proportions=("Bicycle 1.78 m long with 0.68 m wheels, bar 0.63 m wide, saddle at 0.92 m; struts of 0.04 m and more, ring width 0.038 m, light strips of 0.025 m, fenders 0.025 m thick.", "Fahrrad 1,78 m lang mit 0,68-m-Rädern, Lenker 0,63 m breit, Sattel auf 0,92 m; Streben ab 0,04 m, Ringbreite 0,038 m, Lichtstreifen von 0,025 m, Schutzbleche 0,025 m dick."),
        simplified=("Head tube, stem and fork crown are one head plate, seat tube and post are one strut, bar and grips are one bar, the saddle is one plate, the carrier is a deck without legs, knee plate and greave are one shell, pauldron and arm are one shell, breast plate and pack are part of the chest shell, neck and collar are one plate, the glove is one fist.", "Steuerrohr, Vorbau und Gabelbrücke sind eine Kopfplatte, Sitzrohr und Stütze sind eine Strebe, Lenker und Griffe sind eine Stange, der Sattel ist eine Platte, der Gepäckträger ist ein Deck ohne Beine, Knieplatte und Beinschiene sind eine Schale, Schulterstück und Arm sind eine Schale, Brustplatte und Rückenmodul gehören zur Brustschale, Hals und Kragen sind eine Platte, der Handschuh ist eine Faust."),
        omitted=("Rotors, magenta hubs and soles, bar-end lights, chain guard line, bottom bracket, trouser clip, thumb and knuckle plates, zip seam, side vents, tail plate, comm nodes, the eye of the shard.", "Rotoren, magentafarbene Naben und Sohlen, Lenkerendlichter, Linie des Kettenschutzes, Tretlager, Hosenklammer, Daumen und Knöchelplatten, Reißverschlussfuge, seitliche Lüftungen, Schweifplatte, Funkknoten, das Auge des Splitters."))


def scale200():
    d = F.at(200)
    d.plate("frame", "tube-down", "hull", [(0.425, 0.325), (0.47, 0.285), (0.9, 0.715), (0.857, 0.757)], -0.025, 0.025)
    d.plate("frame", "tube-seat", "hull", [(0.425, 0.296), (0.475, 0.31), (0.305, 0.876), (0.257, 0.864)], -0.025, 0.025)
    d.plate("frame", "tube-head", "hull", [(0.855, 0.69), (0.905, 0.7), (0.885, 0.99), (0.825, 1.0), (0.805, 0.845)], -0.025, 0.025)
    d.plate("frame", "bar", "hull-deep", octa(0.8, 0.99, 0.025), -0.314, 0.314, mat="rubber")
    d.plate("frame", "saddle", "hull-deep", [(0.16, 0.864), (0.425, 0.864), (0.425, 0.924), (0.16, 0.924)], -0.09, 0.09, mat="leather-saddle")
    for side, s in SIDES:
        d.plate("frame", f"fork-{side}", "hull-deep", [(0.855, 0.69), (0.905, 0.7), (1.075, 0.345), (1.027, 0.333)], *span(s, 0.03, 0.065), far=False)
        d.plate("frame", f"chainstay-{side}", "hull-deep", [(-0.012, 0.315), (0.44, 0.285), (0.44, 0.335), (-0.012, 0.365)], *span(s, 0.035, 0.07), far=False)
        d.plate(f"crank-{side}", f"crank-{side}", "hull-deep", box(-0.02, -0.025, 0.19, 0.025), *span(s, 0.06, 0.092), far=False)
        d.plate(f"pedal-{side}", f"pedal-{side}", "hull", box(-0.052, -0.025, 0.052, 0.025), *span(s, 0.092, 0.176), far=False)
    for w in ("rear-wheel", "front-wheel"):
        d.ring(w, f"{w}-ring", "cyan", (0, 0), 0.34, 0.29, -0.022, 0.022)
    for side, s in SIDES:
        T, K, Ft, A, Fa, H = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "arm", "forearm", "hand"))
        d.tube(T, f"thigh-{side}", "hull", [(-0.05, 0.087), (0.44, 0.058)], ls=0.9)
        d.plate(K, f"shank-{side}", "hull-deep", [(-0.03, -0.063), (-0.03, 0.053), (0.425, 0.039), (0.425, -0.043), (0.115, -0.073)], -0.051, 0.051)
        d.plate(Ft, f"shoe-{side}", "hull-deep", F.sag(Ft, [(0.19, 0.086), (0.452, 0.086), (0.452, 0.12), (0.325, 0.193), (0.19, 0.193)]), -0.046, 0.046)
        d.tube(A, f"arm-{side}", "hull", [(-0.04, 0.053), (0.086, 0.051), (0.319, 0.042)])
        d.tube(Fa, f"forearm-{side}", "hull", [(-0.02, 0.04), (0.251, 0.038)])
        d.plate(H, f"glove-{side}", "hull-deep", box(-0.02, -0.058, 0.123, 0.025, (0, 0, 0.03, 0)), -0.043, 0.043)
    d.slab("pelvis", "pelvis", "hull-deep", sym([(-0.108, 0.128), (-0.068, 0.166), (0.088, 0.162)]), -0.076, 0.112)
    d.slab("torso", "waist", "hull", sym([(-0.115, 0.166), (0.19, 0.176)]), -0.158, 0.104)
    d.slab("torso", "reflector", "cyan", box(0.19, -0.17, 0.24, 0.17), -0.15, 0.096)
    d.slab("torso", "chest", "hull", sym([(0.24, 0.18), (0.3, 0.192), (0.39, 0.19), (0.468, 0.112)]), -0.167, 0.104)
    d.slab("torso", "chest-node", "magenta", octa(0.34, 0, 0.033), -0.192, -0.167)
    d.plate("neck", "collar", "hull-deep", box(-0.03, -0.084, 0.13, 0.05, (0, 0, 0.04, 0)), -0.07, 0.07, mat="softshell")
    d.plate("head", "helmet", "hull-lift", [(-0.08, -0.072), (-0.08, 0.038), (-0.03, 0.092), (0.02, 0.14), (0.106, 0.14), (0.18, 0.066), (0.18, -0.062), (0.121, -0.121), (0.02, -0.121), (0.02, -0.111), (-0.041, -0.111)], -0.105, 0.105)
    d.plate("head", "visor", "cyan", box(-0.043, -0.119, 0.02, -0.05), -0.109, 0.109, mat="skin")
    d.tube("torso", "companion", "holo", [(0.495, 0.015), (0.54, 0.04), (0.585, 0.015)], at=(0.06, 0.2), role="body", far=False)
    d.decide(
        essence=("Module level: a rider on a bicycle of one module per rigid group: down, seat and head plates, dark fork blades and chain stays, a bar, a saddle block, cranks, pedals and open cyan light rings; thigh, shank and shoe modules, a pelvis module, a waist and a chest wedge parted by the cyan reflector band, a magenta chest node, arm, forearm and glove modules, a collar, a helmet with a cyan visor band and the companion shard hovering at the shoulder.", "Modulstufe: eine Fahrerin auf einem Fahrrad aus einem Modul je starrer Gruppe: Unter-, Sitz- und Kopfplatte, dunkle Gabelscheiden und Kettenstreben, ein Lenker, ein Sattelblock, Kurbeln, Pedale und offene cyanfarbene Lichtringe; Oberschenkel-, Unterschenkel- und Schuhmodule, ein Beckenmodul, ein Taillen- und ein Brustkeil, getrennt durch das cyanfarbene Reflektorband, ein magentafarbener Brustknoten, Oberarm-, Unterarm- und Handschuhmodule, ein Kragen, ein Helm mit cyanfarbenem Visierband und der Begleitsplitter, der an der Schulter schwebt."),
        proportions=("Bicycle 1.73 m long over the rings with 0.68 m wheels, bar 0.63 m wide, saddle at 0.92 m; struts of 0.05 m, ring width 0.05 m, light bands of 0.05 m, chamfers of 0.04 m, the node 0.066 m, the shard 0.08 m.", "Fahrrad 1,73 m lang über die Ringe mit 0,68-m-Rädern, Lenker 0,63 m breit, Sattel auf 0,92 m; Streben von 0,05 m, Ringbreite 0,05 m, Lichtbänder von 0,05 m, Fasen von 0,04 m, der Knoten 0,066 m, der Splitter 0,08 m."),
        simplified=("Shoe and toe cap are one plate, the helmet is one plate, the trunk is two wedges, the chevron is a node, the glove is a block, the saddle is a block.", "Schuh und Zehenkappe sind eine Platte, der Helm ist eine Platte, der Rumpf besteht aus zwei Keilen, der Winkel ist ein Knoten, der Handschuh ist ein Block, der Sattel ist ein Block."),
        omitted=("Fenders, carrier and tail lamp, head lamp, chain guard, seat stays, hubs, shin, spine and gauntlet lights, helmet tiers and vents, everything the panel level already left out.", "Schutzbleche, Gepäckträger und Rücklicht, Scheinwerfer, Kettenschutz, Sitzstreben, Naben, Schienbein-, Rücken- und Stulpenlichter, Helmstufen und Lüftungen, alles, was schon die Paneelstufe wegließ."))


def scale500():
    d = F.at(500, dim=False)
    d.plate("frame", "tube-down", "hull", [(0.42, 0.33), (0.475, 0.28), (0.91, 0.71), (0.855, 0.765)], -0.03, 0.03)
    d.plate("frame", "tube-seat", "hull", [(0.415, 0.295), (0.485, 0.31), (0.315, 0.878), (0.245, 0.862)], -0.03, 0.03)
    d.plate("frame", "tube-head", "hull", [(0.845, 0.69), (0.915, 0.7), (0.895, 0.99), (0.815, 1.0), (0.795, 0.845)], -0.03, 0.03)
    d.plate("frame", "bar", "hull-deep", octa(0.8, 0.985, 0.03), -0.322, 0.322, mat="rubber")
    d.plate("frame", "saddle", "hull-deep", box(0.16, 0.86, 0.425, 0.93), -0.09, 0.09, mat="leather-saddle")
    for side, s in SIDES:
        d.plate("frame", f"fork-{side}", "hull-deep", [(0.845, 0.69), (0.915, 0.7), (1.085, 0.345), (1.017, 0.33)], *span(s, 0.03, 0.07))
        d.plate("frame", f"chainstay-{side}", "hull-deep", box(-0.012, 0.305, 0.44, 0.37), *span(s, 0.035, 0.075))
        d.plate(f"pedal-{side}", f"pedal-{side}", "hull", box(-0.06, -0.03, 0.06, 0.03), *span(s, 0.075, 0.176))
    for w in ("rear-wheel", "front-wheel"):
        d.ring(w, f"{w}-ring", "cyan", (0, 0), 0.34, 0.215, -0.025, 0.025)
    for side, s in SIDES:
        T, K, Ft, A, Fa = (f"{b}-{side}" for b in ("thigh", "shank", "foot", "arm", "forearm"))
        d.tube(T, f"thigh-{side}", "hull", [(-0.05, 0.087), (0.46, 0.066)], ls=0.9)
        d.tube(K, f"shank-{side}", "hull-deep", [(-0.03, 0.0625), (0.425, 0.0625)], ls=0.85)
        d.plate(Ft, f"shoe-{side}", "hull-deep", F.sag(Ft, [(0.19, 0.086), (0.452, 0.086), (0.452, 0.12), (0.325, 0.193), (0.19, 0.193)]), -0.048, 0.048)
        d.tube(A, f"arm-{side}", "hull", [(-0.04, 0.0625), (0.319, 0.0625)], ls=0.88)
        d.tube(Fa, f"forearm-{side}", "hull", [(-0.02, 0.0625), (0.37, 0.0625)], ls=0.75)
    d.slab("pelvis", "pelvis", "hull-deep", box(-0.105, -0.166, 0.09, 0.166), -0.076, 0.114)
    d.slab("torso", "trunk", "hull", sym([(-0.115, 0.155), (0.37, 0.192), (0.485, 0.098)]), -0.167, 0.104)
    d.plate("head", "helmet", "hull", box(-0.078, -0.125, 0.19, 0.118, 0.07), -0.1, 0.1)
    d.plate("head", "visor", "cyan", box(-0.058, -0.129, 0.044, -0.028), -0.104, 0.104, mat="skin")
    d.decide(
        essence=("Glyph level: a helmet octagon with a cyan visor band over a leaning V trunk wedge, leg plates down to the pedal blocks and arm plates to the bar, on a V of two frame plates with a head plate, dark fork blades and stays, a saddle block and two broad cyan light rings as wheels.", "Glyphenstufe: ein Helmachteck mit cyanfarbenem Visierband über einem geneigten V-Rumpfkeil, Beinplatten bis zu den Pedalblöcken und Armplatten bis zum Lenker, auf einem V aus zwei Rahmenplatten mit Kopfplatte, dunklen Gabelscheiden und Streben, einem Sattelblock und zwei breiten cyanfarbenen Lichtringen als Rädern."),
        proportions=("Bicycle 1.73 m long over the rings with 0.68 m wheels, bar 0.64 m wide; limb plates of 0.125 m, frame struts widened to 0.07 m, ring width 0.125 m, the visor band 0.1 m high.", "Fahrrad 1,73 m lang über die Ringe mit 0,68-m-Rädern, Lenker 0,64 m breit; Gliedplatten von 0,125 m, Rahmenstreben auf 0,07 m verbreitert, Ringbreite 0,125 m, das Visierband 0,1 m hoch."),
        simplified=("Trunk, waist and neck are one wedge, each glove is part of its forearm plate, shoe and toe are one plate, the cranks are left to the pedal blocks, far limbs are as light as near ones.", "Rumpf, Taille und Hals sind ein Keil, jeder Handschuh gehört zur Unterarmplatte, Schuh und Zehe sind eine Platte, die Kurbeln gehen in den Pedalblöcken auf, ferne Glieder sind so hell wie nahe."),
        omitted=("Magenta, companion shard, reflector band, cranks, every light under 0.125 m, hubs.", "Magenta, Begleitsplitter, Reflektorband, Kurbeln, jedes Licht unter 0,125 m, Naben."))


scale50()
scale100()
scale200()
scale500()
F.write(("Drawn and modelled by hand for the futuristic style on the rig of the asset: every part is one solid on its bone, the same in the body and in the three drawings; the bicycle hangs on the frame, the two wheel bones, the cranks and the pedals, so pedalling, braking and dismounting animate it.", "Von Hand für den futuristischen Stil auf dem Rig des Assets gezeichnet und modelliert: jedes Teil ist ein Körper an seinem Knochen, derselbe im Körper und in den drei Zeichnungen; das Fahrrad hängt am Rahmen, an den beiden Radknochen, den Kurbeln und den Pedalen, sodass Treten, Bremsen und Absteigen es bewegen."))
