"""🚗️ Manga city car, drawn by hand: a white hatchback with black glass and white glints, a screentone lower body, black tyres with blade spokes."""

NOTES = text(
    "Drawn by hand for the manga style on the rig of the city car: every vertex typed in rest-pose metres; nothing derived from the realistic shapes.",
    "Von Hand für den Manga-Stil auf dem Rig des Stadtautos gezeichnet: jeder Punkt in Metern der Ruhepose getippt; nichts aus den realistischen Formen abgeleitet.",
)
DECISIONS = {
    "essence": text(
        "A hatchback as manga background mecha: one crisp white silhouette, the glass pure black with white diagonal glints, the body below the shoulder crease a 20 % screentone shadow plane, black sill, intake, tail lamp and tyres, five blade spokes that show the wheels turning.",
        "Ein Schrägheckwagen als Manga-Hintergrundmechanik: eine klare weiße Silhouette, das Glas reines Schwarz mit weißen diagonalen Glanzstreifen, die Karosserie unter der Schulterkante eine Schattenfläche in 20-%-Rasterfolie, Schweller, Lufteinlass, Rückleuchte und Reifen schwarz, fünf Klingenspeichen, die das Drehen der Räder zeigen.",
    ),
    "proportions": text(
        "Length, width, height, wheelbase, wheel size, the bonnet and hatch hinges are the measured ones; the wheel arches are drawn slightly wider and the glasshouse slightly tauter, as manga mechanical drawing does.",
        "Länge, Breite, Höhe, Radstand, Radgröße sowie die Scharniere von Motorhaube und Heckklappe sind die gemessenen; die Radhäuser sind etwas weiter und das Glashaus etwas straffer gezeichnet, wie es die Manga-Technikzeichnung tut.",
    ),
    "simplified": text(
        "Body, bonnet and hatch are one plane each; the side glass is two black panes, lamps are single wedges, door seams two thin lines, the door handle one pen stroke; the cast shadow is one tapered ground stroke.",
        "Karosserie, Motorhaube und Heckklappe sind je eine Fläche; die Seitenscheiben sind zwei schwarze Felder, Leuchten einzelne Keile, Türfugen zwei dünne Linien, der Türgriff ein Federstrich; der Schlagschatten ist ein auslaufender Bodenstrich.",
    ),
    "omitted": text("Interior, wipers, badges, number plate text, tyre tread, brake discs, exhaust and the underbody.", "Innenraum, Wischer, Embleme, Kennzeichentext, Reifenprofil, Bremsscheiben, Auspuff und Unterboden."),
}


def arch(cx, r=0.39):
    return [(cx + r, 0.3), (cx + r * 0.707, 0.3 + r * 0.707, "s"), (cx, 0.3 + r, "s"), (cx - r * 0.707, 0.3 + r * 0.707, "s"), (cx - r, 0.3)]


def draw(a):
    front_arch, rear_arch = arch(1.15), arch(-1.3)
    a.el("cast-shadow", "chassis", K([(-1.78, 0.015), (0, 0.017), (1.82, 0.015)], 0.03, peak=0.5), "black", role="ground", z=0)
    a.el("arch-liner-f", "chassis", G([(0.72, 0.2), (1.58, 0.2), (1.58, 0.4), (1.15, 0.74, "s"), (0.72, 0.4)]), "black", z=1)
    a.el("arch-liner-r", "chassis", G([(-1.73, 0.2), (-0.87, 0.2), (-0.87, 0.4), (-1.3, 0.74, "s"), (-1.73, 0.4)]), "black", z=1)
    body = [(-1.9, 0.24), (-1.964, 0.3, "s"), (-1.964, 0.6), (-1.94, 0.82), (-1.88, 0.86), (-1.47, 1.43), (-1.3, 1.493, "s"), (-0.5, 1.5, "s"), (0.15, 1.49, "s"), (0.38, 1.455), (0.95, 0.975), (1.86, 0.79), (1.935, 0.72, "s"), (1.965, 0.56), (1.965, 0.32), (1.92, 0.24, "s"), (1.56, 0.22)]
    body += front_arch + [(0.76, 0.2), (-0.91, 0.2)] + rear_arch + [(-1.69, 0.24)]
    a.el("body", "chassis", G(body), "white", z=3)
    lower = [(-1.9, 0.24), (-1.964, 0.3, "s"), (-1.964, 0.6), (-0.6, 0.64, "s"), (1.0, 0.63, "s"), (1.965, 0.56), (1.965, 0.32), (1.92, 0.24, "s"), (1.56, 0.22)] + front_arch + [(0.76, 0.2), (-0.91, 0.2)] + rear_arch + [(-1.69, 0.24)]
    a.el("lower-body", "chassis", G(lower), "tone-light", role="texture", z=4)
    a.el("crease", "chassis", G([(-1.964, 0.6), (-0.6, 0.64, "s"), (1.0, 0.63, "s"), (1.965, 0.56)], closed=False), "black", role="detail", z=4.5)
    a.el("sill", "chassis", P([(0.76, 0.2), (0.76, 0.275), (-0.91, 0.275), (-0.91, 0.2)]), "black", role="detail", z=5)
    a.el("intake", "chassis", P([(1.72, 0.29), (1.965, 0.32), (1.965, 0.45), (1.76, 0.42)]), "black", role="detail", z=5)
    a.el("tail-lamp", "chassis", P([(-1.94, 0.82), (-1.88, 0.86), (-1.83, 0.79), (-1.85, 0.67), (-1.958, 0.65)]), "black", role="detail", z=5)
    a.el("head-lamp", "chassis", G([(1.6, 0.805), (1.86, 0.765), (1.93, 0.705, "s"), (1.9, 0.655), (1.66, 0.69)]), "white", role="detail", z=5)
    a.el("head-lamp-pupil", "chassis", K([(1.7, 0.75), (1.8, 0.735), (1.88, 0.7)], 0.03, peak=0.6), "black", role="texture", z=6)
    a.el("glass-rear", "chassis", P([(-1.62, 1.0), (-1.38, 1.4), (-0.42, 1.42), (-0.42, 1.0)]), "black", role="detail", z=5)
    a.el("glass-front", "chassis", P([(-0.3, 1.0), (-0.3, 1.42), (0.3, 1.42), (0.78, 1.0)]), "black", role="detail", z=5)
    a.el("glint-rear-a", "chassis", P([(-1.1, 1.0), (-0.96, 1.0), (-0.77, 1.4), (-0.91, 1.4)]), "white", role="texture", z=6)
    a.el("glint-rear-b", "chassis", P([(-0.87, 1.0), (-0.82, 1.0), (-0.63, 1.4), (-0.68, 1.4)]), "white", role="texture", z=6)
    a.el("glint-front-a", "chassis", P([(-0.14, 1.0), (0.0, 1.0), (0.195, 1.41), (0.055, 1.41)]), "white", role="texture", z=6)
    a.el("glint-front-b", "chassis", P([(0.1, 1.0), (0.15, 1.0), (0.31, 1.335), (0.26, 1.335)]), "white", role="texture", z=6)
    a.el("seam-front", "chassis", G([(0.8, 0.985), (0.84, 0.62, "s"), (0.79, 0.28)], closed=False), "black", role="detail", z=6)
    a.el("seam-rear", "chassis", P([(-0.36, 1.0), (-0.36, 0.28)], closed=False), "black", role="detail", z=6)
    a.el("handle", "chassis", K([(-0.31, 0.895), (-0.2, 0.905), (-0.1, 0.897)], 0.034, peak=0.3), "black", role="texture", z=7)
    a.el("fuel-cap", "chassis", E(-1.56, 0.82, 0.05, 0.05), "white", role="detail", z=6)
    a.el("shoulder", "chassis", K([(-1.8, 0.93), (-0.4, 0.955), (0.66, 0.95)], 0.012, peak=0.7), "black", role="texture", z=6)
    a.el("mirror", "chassis", G([(0.62, 1.0), (0.66, 1.07, "s"), (0.76, 1.085, "s"), (0.81, 1.01), (0.7, 0.965, "s")]), "black", z=9)
    a.el("hatch", "hatch", P([(-1.53, 1.452), (-1.47, 1.43), (-1.88, 0.86), (-1.94, 0.82)]), "white", z=7)
    a.el("hatch-glass", "hatch", P([(-1.525, 1.425), (-1.486, 1.408), (-1.725, 1.075), (-1.763, 1.075)]), "black", role="texture", z=8)
    a.el("spoiler", "hatch", P([(-1.6, 1.468), (-1.46, 1.452), (-1.5, 1.42)]), "black", z=8)
    a.el("bonnet", "bonnet", P([(0.95, 0.975), (0.985, 1.0), (1.855, 0.83), (1.86, 0.79)]), "white", z=7)
    for wheel, cx in (("f", 1.15), ("r", -1.3)):
        bone = f"wheel-{wheel}"
        a.el(f"tyre-{wheel}", bone, E(cx, 0.3, 0.3, 0.3), "black", z=10)
        a.el(f"tyre-glint-{wheel}", bone, K([(cx - 0.245, 0.39), (cx - 0.185, 0.485), (cx - 0.09, 0.545)], 0.016, peak=0.5), "white", role="texture", z=11)
        a.el(f"rim-{wheel}", bone, E(cx, 0.3, 0.195, 0.195), "white", role="detail", z=11)
        for i in range(5):
            t = math.radians(90 + 72 * i)
            s = math.radians(90 + 72 * i - 26)
            a.el(f"spoke-{wheel}-{i + 1}", bone, K([(cx + 0.035 * math.cos(t), 0.3 + 0.035 * math.sin(t)), (cx + 0.11 * math.cos((t + s) / 2), 0.3 + 0.11 * math.sin((t + s) / 2)), (cx + 0.188 * math.cos(s), 0.3 + 0.188 * math.sin(s))], 0.06, peak=0.25, tail=0.012), "black", role="texture", z=12)
        a.el(f"hub-{wheel}", bone, E(cx, 0.3, 0.05, 0.05), "black", role="detail", z=13)

    a.fr("cast-shadow", "chassis", K([(-0.84, 0.015), (0, 0.017), (0.9, 0.015)], 0.03, peak=0.5), "black", role="ground", z=0)
    for side, s in (("l", 1), ("r", -1)):
        a.fr(f"tyre-{side}", "wheel-f", G([(s * 0.63, 0.02), (s * 0.65, 0, "s"), (s * 0.84, 0, "s"), (s * 0.86, 0.02), (s * 0.86, 0.5), (s * 0.63, 0.5)]), "black", z=1)
    a.fr("body", "chassis", G([(-0.86, 0.3), (-0.84, 0.22, "s"), (-0.6, 0.2), (0.6, 0.2), (0.84, 0.22, "s"), (0.86, 0.3), (0.86, 0.72), (0.83, 0.9, "s"), (0.78, 0.98), (-0.78, 0.98), (-0.83, 0.9, "s"), (-0.86, 0.72)]), "white", z=2)
    a.fr("lower-body", "chassis", G([(-0.86, 0.3), (-0.84, 0.22, "s"), (-0.6, 0.2), (0.6, 0.2), (0.84, 0.22, "s"), (0.86, 0.3), (0.86, 0.57), (0, 0.6, "s"), (-0.86, 0.57)]), "tone-light", role="detail", z=3)
    a.fr("intake", "chassis", P([(-0.52, 0.27), (0.52, 0.27), (0.45, 0.4), (-0.45, 0.4)]), "black", role="detail", z=4)
    a.fr("plate", "chassis", P([(-0.26, 0.44), (0.26, 0.44), (0.26, 0.55), (-0.26, 0.55)]), "white", role="detail", z=4)
    a.fr("grille", "chassis", P([(-0.38, 0.635), (0.38, 0.635), (0.35, 0.7), (-0.35, 0.7)]), "black", role="detail", z=4)
    for side, s in (("l", 1), ("r", -1)):
        lamp = [(0.48, 0.745), (0.82, 0.775), (0.845, 0.71, "s"), (0.78, 0.65), (0.53, 0.66)]
        a.fr(f"head-lamp-{side}", "chassis", G(lamp if s > 0 else mx(lamp)), "white", role="detail", z=5)
        a.fr(f"head-lamp-pupil-{side}", "chassis", E(s * 0.71, 0.708, 0.04, 0.04), "black", role="texture", z=6)
        mirror = [(0.8, 1.0), (0.84, 1.08, "s"), (0.93, 1.1, "s"), (0.95, 1.04), (0.9, 0.985, "s")]
        a.fr(f"mirror-{side}", "chassis", G(mirror if s > 0 else mx(mirror)), "black", z=8)
        crease = [(s * 0.34, 0.83), (s * 0.315, 0.9), (s * 0.33, 0.972)]
        a.fr(f"bonnet-crease-{side}", "bonnet", K(crease, 0.01, peak=0.3), "black", role="texture", z=7)
    a.fr("bonnet", "bonnet", G([(-0.8, 0.79), (0, 0.815, "s"), (0.8, 0.79), (0.78, 0.98), (-0.78, 0.98)]), "white", z=5)
    a.fr("glasshouse", "chassis", G([(-0.78, 0.98), (0.78, 0.98), (0.64, 1.44), (0.57, 1.49, "s"), (0, 1.5, "s"), (-0.57, 1.49, "s"), (-0.64, 1.44)]), "white", z=6)
    a.fr("windscreen", "chassis", P([(-0.7, 1.0), (0.7, 1.0), (0.58, 1.42), (-0.58, 1.42)]), "black", role="detail", z=7)
    a.fr("glint-a", "chassis", P([(-0.42, 1.0), (-0.24, 1.0), (-0.05, 1.42), (-0.23, 1.42)]), "white", role="texture", z=8)
    a.fr("glint-b", "chassis", P([(-0.15, 1.0), (-0.09, 1.0), (0.1, 1.42), (0.04, 1.42)]), "white", role="texture", z=8)

    base = [(-1.964, -0.7), (-1.93, -0.82, "s"), (-1.75, -0.86), (1.6, -0.86), (1.88, -0.78, "s"), (1.965, -0.5, "s"), (1.965, 0.5, "s"), (1.88, 0.78, "s"), (1.6, 0.86), (-1.75, 0.86), (-1.93, 0.82, "s"), (-1.964, 0.7)]
    a.pl("body", "chassis", G(base), "tone-light", z=1)
    a.pl("body-shade", "chassis", G([(-1.75, -0.86), (1.6, -0.86), (1.88, -0.78, "s"), (1.965, -0.5, "s"), (1.965, -0.3), (1.92, -0.56, "s"), (1.6, -0.815), (-1.75, -0.815)]), "black", role="texture", z=2)
    for side, s in (("l", 1), ("r", -1)):
        glass = [(-1.56, 0.7), (-1.4, 0.58), (0.36, 0.6), (0.86, 0.72)]
        a.pl(f"glass-{side}", "chassis", P(glass if s > 0 else my(glass)), "black", role="detail", z=2)
        mirror = [(0.66, 0.84), (0.8, 0.84), (0.83, 0.95, "s"), (0.7, 0.95, "s")]
        a.pl(f"mirror-{side}", "chassis", G(mirror if s > 0 else my(mirror)), "black", z=2)
        a.pl(f"bonnet-crease-{side}", "bonnet", K([(1.05, s * 0.33), (1.45, s * 0.315), (1.8, s * 0.33)], 0.014, peak=0.3), "black", role="texture", z=6)
    a.pl("windscreen", "chassis", G([(0.36, -0.6), (0.95, -0.76), (1.0, 0, "s"), (0.95, 0.76), (0.36, 0.6), (0.42, 0, "s")]), "black", role="detail", z=3)
    a.pl("glint-a", "chassis", P([(0.44, 0.3), (0.95, 0.52), (0.965, 0.38), (0.445, 0.16)]), "white", role="texture", z=4)
    a.pl("glint-b", "chassis", P([(0.45, 0.06), (0.98, 0.28), (0.985, 0.22), (0.45, 0.0)]), "white", role="texture", z=4)
    a.pl("bonnet", "bonnet", G([(0.95, -0.76), (1.6, -0.78, "s"), (1.86, -0.6, "s"), (1.9, 0, "s"), (1.86, 0.6, "s"), (1.6, 0.78, "s"), (0.95, 0.76), (1.0, 0, "s")]), "white", z=5)
    a.pl("roof", "chassis", G([(-1.47, -0.58), (0.36, -0.6), (0.42, 0, "s"), (0.36, 0.6), (-1.47, 0.58), (-1.5, 0, "s")]), "white", z=5)
    a.pl("roof-shade", "chassis", K([(-1.36, -0.52), (-0.5, -0.545), (0.3, -0.54)], 0.03, peak=0.6), "black", role="texture", z=6)
    a.pl("hatch-glass", "hatch", G([(-1.47, -0.58), (-1.5, 0, "s"), (-1.47, 0.58), (-1.76, 0.7), (-1.8, 0, "s"), (-1.76, -0.7)]), "black", z=3)
    a.pl("hatch-glint", "hatch", P([(-1.74, 0.42), (-1.5, 0.2), (-1.505, 0.08), (-1.75, 0.3)]), "white", role="texture", z=4)
    a.pl("hatch", "hatch", G([(-1.76, -0.7), (-1.8, 0, "s"), (-1.76, 0.7), (-1.9, 0.76), (-1.945, 0, "s"), (-1.9, -0.76)]), "white", z=3)
