"""💧️ circulation-pump at 1:500: the realistic drawing and the five styled drawings, every number typed by hand for this asset.
Rest-pose metres: side elevation (ahead x, up y), front (left z, up y), plan (ahead x, left z). `python3 <this> [write]`."""
import importlib.util
import os

_s = importlib.util.spec_from_file_location("b08_sheet", os.path.dirname(os.path.abspath(__file__)) + "/🧰️b08_sheet.py")
sheet = importlib.util.module_from_spec(_s)
_s.loader.exec_module(sheet)
kit, T2 = sheet.kit, sheet.T2
P, E, W, C = kit.P, kit.E, kit.W, kit.C
PENS = {"body": 0.2, "detail": None, "texture": None, "glazing": None, "ground": 0.25}


def R(x0, x1, y0, y1):
    return [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]


def real(b):
    cas = {"region": "casing"}
    g = {
        "elevation": [
            P(b, "elevation", "pipes", "housing", 2.9, 0.5, [[-0.11, 0.037], [-0.097, 0.037], [-0.097, 0.021], [-0.078, 0.021], [-0.078, 0.03], [0.078, 0.03], [0.078, 0.021], [0.097, 0.021], [0.097, 0.037], [0.11, 0.037], [0.11, 0.065], [0.097, 0.065], [0.097, 0.081], [0.078, 0.081], [0.078, 0.072], [-0.078, 0.072], [-0.078, 0.081], [-0.097, 0.081], [-0.097, 0.065], [-0.11, 0.065]], material="brass", **cas),
            E(b, "elevation", "casing", "housing", 3, 0.42, 0.0015, 0.048, 0.047, 0.048, material="cast-iron", **cas),
            E(b, "elevation", "motor-head", "motor", 3.3, 0.62, 0, 0.051, 0.042, 0.042, region="motor", material="aluminium"),
            E(b, "elevation", "window", "motor", 3.4, 0.18, 0, 0.051, 0.0265, 0.0265, region="rotor-window", material="window-glass"),
            P(b, "elevation", "terminal", "terminal", 3.5, 0.78, R(-0.031, 0.031, 0.079, 0.126), region="terminal-box", material="polyamide"),
            P(b, "elevation", "terminal-lid", "terminal", 3.55, 0.86, R(-0.031, 0.031, 0.1125, 0.126), region="terminal-box", material="polyamide"),
        ],
        "front": [
            P(b, "front", "casing", "housing", 3, 0.42, [[0.015, 0.009], [0.0225, 0], [0.057, 0], [0.067, 0.015], [0.067, 0.081], [0.057, 0.096], [0.0225, 0.096], [0.015, 0.093]], material="cast-iron", **cas),
            P(b, "front", "motor-head", "motor", 3.3, 0.62, [[-0.06, 0.009], [0.015, 0.009], [0.015, 0.093], [-0.06, 0.093], [-0.06, 0.08], [-0.067, 0.08], [-0.067, 0.022], [-0.06, 0.022]], region="motor", material="aluminium"),
            P(b, "front", "flange", "housing", 3.35, 0.3, R(0.0085, 0.015, 0.009, 0.093), material="cast-iron", **cas),
            P(b, "front", "motor-flange", "motor", 3.36, 0.5, R(0.0005, 0.008, 0.009, 0.093), region="motor", material="aluminium"),
            P(b, "front", "terminal", "terminal", 3.5, 0.78, R(-0.062, 0.006, 0.079, 0.126), region="terminal-box", material="polyamide"),
            P(b, "front", "terminal-lid", "terminal", 3.55, 0.86, R(-0.062, 0.006, 0.1125, 0.126), region="terminal-box", material="polyamide"),
            E(b, "front", "pipes", "housing", 3.8, 0.5, 0.035, 0.051, 0.028, 0.03, material="brass", **cas),
        ],
        "plan": [
            P(b, "plan", "pipes", "housing", 2.9, 0.5, [[-0.11, 0.021], [-0.097, 0.021], [-0.097, 0.009], [-0.078, 0.009], [-0.078, 0.013], [0.078, 0.013], [0.078, 0.009], [0.097, 0.009], [0.097, 0.021], [0.11, 0.021], [0.11, 0.049], [0.097, 0.049], [0.097, 0.061], [0.078, 0.061], [0.078, 0.057], [-0.078, 0.057], [-0.078, 0.061], [-0.097, 0.061], [-0.097, 0.049], [-0.11, 0.049]], material="brass", **cas),
            P(b, "plan", "casing", "housing", 3, 0.42, [[-0.046, 0.015], [0.05, 0.015], [0.05, 0.057], [0.035, 0.067], [-0.031, 0.067], [-0.046, 0.057]], material="cast-iron", **cas),
            P(b, "plan", "motor-head", "motor", 3.3, 0.62, [[-0.038, -0.06], [-0.03, -0.06], [-0.03, -0.067], [0.03, -0.067], [0.03, -0.06], [0.038, -0.06], [0.042, -0.056], [0.042, 0.015], [-0.042, 0.015], [-0.042, -0.056]], region="motor", material="aluminium"),
            P(b, "plan", "flange", "housing", 3.35, 0.3, R(-0.042, 0.042, 0.0085, 0.015), material="cast-iron", **cas),
            P(b, "plan", "motor-flange", "motor", 3.36, 0.5, R(-0.042, 0.042, 0.0005, 0.008), region="motor", material="aluminium"),
            P(b, "plan", "terminal", "terminal", 3.5, 0.82, R(-0.031, 0.031, -0.062, 0.006), region="terminal-box", material="polyamide"),
        ],
    }
    d = {
        "silhouette": T2("Side, 0.44 mm by 0.25 mm on paper: the pipe run with its two union nuts as one bar through the round casing, the motor face with its dark window in front of it and the terminal box on top. Front, 0.27 mm by 0.25 mm: motor can and volute side by side under the terminal box, the pipe end as a disc. Plan, 0.44 mm by 0.27 mm: the pipe bar across the volute, the motor can ahead of it under the terminal box.", "Seite, 0,44 mm auf 0,25 mm auf Papier: der Rohrstrang mit seinen zwei Überwurfmuttern als ein Balken durch das runde Gehäuse, davor die Motorfront mit dem dunklen Fenster und obenauf der Klemmenkasten. Vorderansicht, 0,27 mm auf 0,25 mm: Motortopf und Spirale nebeneinander unter dem Klemmenkasten, das Rohrende als Scheibe. Grundriss, 0,44 mm auf 0,27 mm: der Rohrbalken quer durch die Spirale, davor der Motortopf unter dem Klemmenkasten."),
        "retained": T2("Port to port 0.22 m, height 0.126 m with the terminal box, depth 0.134 m, casing 96 mm, motor 84 mm, window 53 mm, the steps of the union nuts.", "Stutzen zu Stutzen 0,22 m, Höhe 0,126 m mit Klemmenkasten, Tiefe 0,134 m, Gehäuse 96 mm, Motor 84 mm, Fenster 53 mm, die Stufen der Überwurfmuttern."),
        "merged": T2("Pipe tails, union nuts and cast necks are one stepped bar; volute, crown and sump one casing; motor head and bezel one can; terminal neck, box and gland one box. The two flange plates between casing and motor (7 and 8 mm) and the terminal lid (14 mm) stay shapes of their own, as thin as the body keeps them.", "Rohrenden, Überwurfmuttern und Gussstutzen sind ein gestufter Balken; Spirale, Scheitel und Sumpf ein Gehäuse; Motorkopf und Blende ein Topf; die zwei Flanschplatten zwischen Gehäuse und Motor (7 und 8 mm) und der Klemmendeckel (14 mm) bleiben eigene Formen, so dünn wie der Körper sie führt; Klemmenhals, Kasten und Verschraubung ein Kasten."),
        "omitted": T2("Rotor, impeller, bearings, suction plate, shaft end and pointer behind the window (the body keeps them as texture), the status lamp, screws and every section detail of the 1:200 front view and plan.", "Rotor, Laufrad, Lager, Saugplatte, Wellenende und Zeiger hinter dem Fenster (der Körper führt sie als Textur), die Statusleuchte, Schrauben und alle Schnittdetails von Vorderansicht und Grundriss 1:200."),
        "thinElements": T2("The pipe tails of 28 mm (0.06 mm) print as their 0.2 mm line, as do the flange plates of 7 and 8 mm and the terminal lid of 14 mm; the window of 53 mm (0.11 mm) is the smallest round form.", "Die Rohrenden von 28 mm (0,06 mm) drucken als ihre Linie von 0,2 mm, ebenso die Flanschplatten von 7 und 8 mm und der Klemmendeckel von 14 mm; das Fenster von 53 mm (0,11 mm) ist die kleinste runde Form."),
        "hatching": T2("None.", "Keine."),
        "styles": T2("Pipes 0.5, casing 0.42, motor 0.62, window 0.18, terminal box 0.78 (0.82 from above) with its lid 0.86, flange plates 0.3 and 0.5; one body pen of 0.2 mm.", "Rohre 0,5, Gehäuse 0,42, Motor 0,62, Fenster 0,18, Klemmenkasten 0,78 (von oben 0,82) mit Deckel 0,86, Flanschplatten 0,3 und 0,5; ein Körperstift von 0,2 mm."),
        "overlays": T2("Pipes and casing draw the casing region, the motor face the motor, the window the rotor window, the box the terminal box; the rotor is hidden.", "Rohre und Gehäuse zeichnen die Region Gehäuse, die Motorfront den Motor, das Fenster das Rotorfenster, der Kasten den Klemmenkasten; der Rotor ist verdeckt."),
    }
    return sheet.representation(dict(PENS), g, d)


def styled(b):
    out = {}
    # ---- goofy, "the confetti": a cherry volute and a sky motor on a grey pipe with two sunflower unions
    g = sheet.Draw(b, pen=0.04)
    g.mass("tails", "housing", 0.4, "shade", (-0.11, 0.11), (0.034, 0.066), (-0.016, 0.016), "ccc")
    g.mass("union-in", "housing", 0.85, "sunflower", (-0.095, -0.06), (0.022, 0.078), (-0.028, 0.028), "eee")
    g.mass("union-out", "housing", 0.85, "sunflower", (0.06, 0.095), (0.022, 0.078), (-0.028, 0.028), "eee")
    g.mass("volute", "housing", 0.5, "cherry", (-0.064, 0.064), (0, 0.1), (-0.039, 0.067), "eee")
    g.mass("motor", "motor", 0.7, "sky", (-0.054, 0.054), (0.002, 0.102), (-0.062, 0.005), "eee")
    g.mass("glass", "motor", 0.95, "cream", (-0.027, 0.027), (0.025, 0.079), (-0.07, -0.06), "ecc")
    g.mass("terminal", "terminal", 0.4, "shade", (-0.028, 0.044), (0.086, 0.126), (-0.023, 0.037), "ccc")
    out["goofy"] = g.done(
        T2("A sky-blue motor with a cream eye on a cherry volute, strung on a grey pipe between two sunflower nuts.", "Ein himmelblauer Motor mit cremefarbenem Auge auf einer kirschroten Spirale, aufgefädelt auf ein graues Rohr zwischen zwei sonnengelben Muttern."),
        T2("Extents of the styled body: 0.22 m long, 0.126 m high, 0.137 m deep; pen of 0.04 mm.", "Maße des Stilkörpers: 0,22 m lang, 0,126 m hoch, 0,137 m tief; Stift von 0,04 mm."),
        T2("Ellipses and capsules only, one per part.", "Nur Ellipsen und Kapseln, eine je Teil."),
        T2("The cherry needle in the glass.", "Die kirschrote Nadel im Glas."),
    )
    # ---- aquarell: a pale alizarin volute on a sienna pipe, the blue motor behind, a sepia box, one alizarin drop
    g = sheet.Draw(b)
    g.mass("copper-pipe", "housing", 0.8, "burnt-sienna-pale", (-0.11, 0.11), (0.037, 0.065), (-0.014, 0.014), "www", sway=(1, 0, 1, 1, 0, 1, 1, 0))
    g.mass("volute", "housing", 0.8, "alizarin-pale", (-0.063, 0.069), (0, 0.098), (-0.067, 0.04), "www", sway=(4, 2, 3, 4, 2, 3, 4, 3))
    g.mass("motor-can", "motor", 0.75, "shadow-blue", (-0.047, 0.047), (0.005, 0.099), (-0.017, 0.067), "-ww", sway=(3, 2, 3, 2, 3, 2, 3, 2))
    g.mass("terminal-box", "terminal", 0.4, "sepia", (-0.033, 0.036), (0.087, 0.126), (-0.039, 0.014), "www", sway=(1, 1, 2, 1, 1, 2, 1, 1))
    g.mass("red-drop", "housing", 0.5, "alizarin", (0.018, 0.054), (0.01, 0.04), (-0.066, -0.032), "www", role="texture", lift=(1, 1, 1), sway=(1, 1, 2, 1, 1, 2, 1, 1))
    g.dash("housing", (0.0, 0.17), -0.03, (-0.11, 0.03))
    out["aquarell"] = g.done(
        T2("A pale red blot of pump on a sienna line of pipe, with one drop of alizarin low on the right.", "Ein blassroter Fleck Pumpe auf einer sienafarbenen Rohrlinie, mit einem Tropfen Alizarin unten rechts."),
        T2("Envelope of the styled body, 0.22 m by 0.126 m by 0.135 m; washes pulled in by 0 to 4 mm.", "Hülle des Stilkörpers, 0,22 m auf 0,126 m auf 0,135 m; Lasuren um 0 bis 4 mm eingezogen."),
        T2("Pipe and unions one wash; volute and rear cap one wash; the motor can shows from front and above.", "Rohr und Verschraubungen eine Lasur; Spirale und Rückdeckel eine Lasur; die Motordose zeigt sich von vorn und oben."),
        T2("The ochre of the unions, sight glass and needle, pencil.", "Das Ocker der Verschraubungen, Schauglas und Nadel, Bleistift."),
    )
    # ---- manga, "the sign": a black volute and black junction on a toned pipe, white unions, the white motor behind
    g = sheet.Draw(b)
    g.mass("tails", "housing", 0.8, "tone-light", (-0.11, 0.11), (0.038, 0.064), (-0.013, 0.013), "rrr")
    g.mass("unions", "housing", 0.97, "white", (-0.091, 0.091), (0.029, 0.073), (-0.022, 0.022), "rrr", lift=(0.1, 0, 0))
    g.mass("volute", "housing", 0.04, "black", (-0.062, 0.054), (0, 0.102), (-0.068, 0.011), "hhh", cut=0.02)
    g.mass("motor", "motor", 0.97, "white", (-0.046, 0.046), (0.005, 0.097), (-0.003, 0.068), "-rr")
    g.mass("junction", "terminal", 0.04, "black", (-0.03, 0.037), (0.089, 0.126), (-0.026, 0.021), "rrr")
    out["manga"] = g.done(
        T2("A black cut-corner volute with a black box on top, on a toned bar of pipe; the white motor behind it.", "Eine schwarze Spirale mit gekappten Ecken und schwarzem Kasten obenauf, auf einem gerasterten Rohrbalken; der weiße Motor dahinter."),
        T2("Extents of the styled body, true widths; corners of the volute cut by 20 mm.", "Maße des Stilkörpers, wahre Breiten; Ecken der Spirale um 20 mm gekappt."),
        T2("The two unions are one white bar; sight and pointer merge into the white motor.", "Die zwei Verschraubungen sind ein weißer Balken; Schauglas und Zeiger gehen im weißen Motor auf."),
        T2("Screentone dots, glints.", "Rasterpunkte, Glanzlichter."),
    )
    # ---- futuristic, "the glyph": chamfered volute between lifted inlet and deep outlet, the motor cap with the cyan impeller
    g = sheet.Draw(b, pen=0.07)
    g.mass("volute", "housing", 0.26, "hull", (-0.052, 0.054), (0.002, 0.095), (0.009, 0.067), "hhh", cut=0.015)
    g.mass("inlet", "housing", 0.4, "hull-lift", (-0.11, -0.042), (0.023, 0.078), (0.012, 0.064), "hhh", cut=0.01)
    g.mass("outlet", "housing", 0.14, "hull-deep", (0.043, 0.11), (0.021, 0.081), (0.011, 0.064), "hhh", cut=0.01)
    g.mass("motor-cap", "motor", 0.14, "hull-deep", (-0.042, 0.042), (0.009, 0.093), (-0.067, 0.013), "hhh", cut=0.012)
    g.mass("impeller", "rotor", 0.8, "cyan", (-0.031, 0.031), (0.02, 0.082), (-0.064, 0.034), "h--", cut=0.012, lift=(1, 0, 0))
    g.mass("controller", "terminal", 0.4, "hull-lift", (-0.046, 0.031), (0.079, 0.126), (-0.062, 0.006), "hhh", cut=0.008)
    out["futuristic"] = g.done(
        T2("A navy glyph: chamfered volute between two ports, a deep motor cap with the cyan impeller glowing through it, a lifted controller on top.", "Eine marineblaue Glyphe: gefaste Spirale zwischen zwei Stutzen, eine tiefe Motorkappe, durch die das cyanfarbene Laufrad leuchtet, ein aufgehellter Regler obenauf."),
        T2("Extents of the styled body; chamfers of 8 to 15 mm; pen of 0.07 mm.", "Maße des Stilkörpers; Fasen von 8 bis 15 mm; Stift von 0,07 mm."),
        T2("One plate per module, all of role body; the impeller is the one light, in the side view.", "Eine Platte je Modul, alle in der Rolle Körper; das Laufrad ist das eine Licht, in der Seitenansicht."),
        T2("The holo readout, seams, scanlines.", "Die Holo-Anzeige, Fugen, Zeilenschraffur."),
    )
    # ---- retro, "the pictogram": orange iron, mustard unions, teal motor head with a mustard bezel, brown-black box
    g = sheet.Draw(b, pen=0.002)
    g.mass("tails", "housing", 0.5, "burnt-orange-flat", (-0.11, 0.11), (0.036, 0.066), (0.02, 0.055), "rrr")
    g.mass("iron-volute", "housing", 0.5, "burnt-orange-flat", (-0.05, 0.05), (0, 0.096), (0.008, 0.067), "rrr")
    g.mass("union-west", "housing", 0.68, "mustard-flat", (-0.097, -0.07), (0.02, 0.082), (0.005, 0.061), "rrr")
    g.mass("union-east", "housing", 0.68, "mustard-flat", (0.07, 0.097), (0.02, 0.082), (0.005, 0.061), "rrr")
    g.mass("motor-head", "motor", 0.4, "teal-flat", (-0.042, 0.042), (0.009, 0.093), (-0.067, 0.004), "rrr")
    g.mass("bezel", "motor", 0.68, "mustard-flat", (-0.032, 0.032), (0.019, 0.083), (-0.067, -0.059), "h--", cut=0.012, lift=(0.2, 0, 0))
    g.mass("junction-box", "terminal", 0.15, "brown-black", (-0.046, 0.03), (0.093, 0.119), (-0.061, 0.005), "rrr")
    g.mass("terminal-lid", "terminal", 0.4, "teal-flat", (-0.03, 0.03), (0.117, 0.126), (-0.061, 0.005), "rrr")
    out["retro"] = g.done(
        T2("A teal motor head with a mustard bezel in front of orange iron, mustard unions at both ends, a brown-black box under a teal lid.", "Ein petrolfarbener Motorkopf mit senfgelber Blende vor orangem Guss, senfgelbe Verschraubungen an beiden Enden, ein braunschwarzer Kasten unter petrolfarbenem Deckel."),
        T2("Extents of the styled body; hairline pen of 0.002 mm as in this rendition.", "Maße des Stilkörpers; Haarstrich von 0,002 mm wie in dieser Wiedergabe."),
        T2("Straight cuts, one rectangle per part; the bezel an octagon.", "Gerade Schnitte, ein Rechteck je Teil; die Blende ein Achteck."),
        T2("Indicator, cable gland, status light.", "Anzeiger, Kabelverschraubung, Statusleuchte."),
    )
    return out


if __name__ == "__main__":
    sheet.run("circulation-pump", real, styled)
