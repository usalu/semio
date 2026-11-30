"""💡️ Manga street lamp, drawn by hand: a white tapering pole with one long spot-black shadow plane, black fittings and a two-plane luminaire."""

NOTES = text(
    "Drawn by hand for the manga style on the rig of the street lamp: every vertex typed in rest-pose metres; nothing derived from the realistic shapes.",
    "Von Hand für den Manga-Stil auf dem Rig der Straßenleuchte gezeichnet: jeder Punkt in Metern der Ruhepose getippt; nichts aus den realistischen Formen abgeleitet.",
)
DECISIONS = {
    "essence": text(
        "A street lamp as a manga street prop: a clean white mast split by one long black shadow plane on the side away from the upper-left light, black base flare, collar, brace and arm, and a luminaire of a lit white shell over a black underside with a white lens glint.",
        "Eine Straßenleuchte als Manga-Straßenrequisit: ein sauberer weißer Mast, geteilt von einer langen schwarzen Schattenfläche auf der dem Licht oben links abgewandten Seite, schwarzer Mastfuß, Schelle, Strebe und Ausleger sowie ein Leuchtenkopf aus belichteter weißer Schale über schwarzer Unterseite mit weißem Linsenglanz.",
    ),
    "proportions": text(
        "Mast height, outreach, head length and the foundation slab are the measured ones; the taper of the mast is drawn a little stronger so the silhouette reads as one pen sweep.",
        "Masthöhe, Ausladung, Kopflänge und Fundamentplatte sind die gemessenen; die Verjüngung des Mastes ist etwas stärker gezeichnet, damit die Silhouette als ein Federzug lesbar ist.",
    ),
    "simplified": text(
        "The mast is one quadrilateral with one shadow plane, the luminaire two planes and a glint; the concrete slab carries crossed pen hatching (kakeami) and a black end face; the service door is one thin rectangle.",
        "Der Mast ist ein Viereck mit einer Schattenfläche, der Leuchtenkopf zwei Flächen und ein Glanzstrich; die Betonplatte trägt gekreuzte Federschraffur (Kakeami) und eine schwarze Stirnfläche; die Wartungstür ist ein dünnes Rechteck.",
    ),
    "omitted": text("Anchor bolts, cooling fins in elevation, cable entry, weld seams and the bracket bolts.", "Ankerbolzen, Kühlrippen in der Ansicht, Kabeleinführung, Schweißnähte und Schellenschrauben."),
}


def draw(a):
    a.el("slab", "foundation", P([(-0.25, 0), (0.25, 0), (0.25, 0.12), (-0.25, 0.12)]), "white", hatch="kakeami", z=1)
    a.el("slab-shade", "foundation", P([(0.19, 0), (0.25, 0), (0.25, 0.12), (0.17, 0.12)]), "black", role="texture", z=2)
    a.el("flare", "pole", G([(-0.125, 0.12), (0.125, 0.12), (0.1, 0.17, "s"), (0.085, 0.34), (-0.085, 0.34), (-0.1, 0.17, "s")]), "black", z=3)
    a.el("pole", "pole", P([(-0.085, 0.3), (0.085, 0.3), (0.046, 5.95), (-0.046, 5.95)]), "white", z=4)
    a.el("pole-shade", "pole", P([(0.022, 0.3), (0.085, 0.3), (0.046, 5.95), (0.014, 5.95)]), "black", role="texture", z=5)
    a.el("pole-shade-notch", "pole", K([(0.012, 0.3), (0.004, 1.3), (0.012, 2.6)], 0.03, peak=0.25), "black", role="texture", z=5)
    a.el("door", "pole", P([(-0.066, 0.92), (-0.006, 0.92), (-0.009, 1.42), (-0.062, 1.42)]), "white", role="detail", z=6)
    a.el("door-lock", "pole", E(-0.036, 1.17, 0.009, 0.009), "black", role="detail", z=7)
    a.el("collar", "pole", P([(-0.066, 5.2), (0.066, 5.2), (0.064, 5.31), (-0.064, 5.31)]), "black", z=6)
    a.el("cap", "pole", G([(-0.052, 5.93), (0.052, 5.93), (0.046, 5.985, "s"), (0, 6.0, "s"), (-0.046, 5.985, "s")]), "black", z=6)
    a.el("brace", "arm", P([(0.052, 5.235), (0.078, 5.215), (0.655, 5.768), (0.6, 5.768)]), "black", z=3)
    a.el("arm", "arm", P([(0.03, 5.768), (0.75, 5.775), (0.75, 5.826), (0.03, 5.834)]), "black", z=3)
    a.el("head", "head", G([(0.7, 5.775), (0.74, 5.84, "s"), (0.95, 5.878, "s"), (1.17, 5.856, "s"), (1.225, 5.805), (1.19, 5.75, "s"), (0.77, 5.738)]), "white", z=7)
    a.el("head-shade", "head", G([(0.7, 5.775), (0.95, 5.8, "s"), (1.225, 5.805), (1.19, 5.75, "s"), (0.77, 5.738)]), "black", role="texture", z=8)
    a.el("head-lens", "head", K([(0.82, 5.764), (1.0, 5.768), (1.16, 5.776)], 0.016, peak=0.4), "white", role="texture", z=9)
    a.el("head-glint", "head", K([(0.8, 5.838), (0.95, 5.856), (1.1, 5.846)], 0.007, peak=0.3), "black", role="texture", z=9)

    a.fr("slab", "foundation", P([(-0.25, 0), (0.25, 0), (0.25, 0.12), (-0.25, 0.12)]), "white", hatch="kakeami", z=1)
    a.fr("slab-shade", "foundation", P([(0.19, 0), (0.25, 0), (0.25, 0.12), (0.17, 0.12)]), "black", role="texture", z=2)
    a.fr("flare", "pole", G([(-0.125, 0.12), (0.125, 0.12), (0.1, 0.17, "s"), (0.085, 0.34), (-0.085, 0.34), (-0.1, 0.17, "s")]), "black", z=3)
    a.fr("pole", "pole", P([(-0.085, 0.3), (0.085, 0.3), (0.046, 5.95), (-0.046, 5.95)]), "white", z=4)
    a.fr("pole-shade", "pole", P([(0.022, 0.3), (0.085, 0.3), (0.046, 5.95), (0.014, 5.95)]), "black", role="texture", z=5)
    a.fr("pole-shade-notch", "pole", K([(0.012, 0.3), (0.004, 1.3), (0.012, 2.6)], 0.03, peak=0.25), "black", role="texture", z=5)
    a.fr("collar", "pole", P([(-0.066, 5.2), (0.066, 5.2), (0.064, 5.31), (-0.064, 5.31)]), "black", z=6)
    a.fr("cap", "pole", G([(-0.052, 5.93), (0.052, 5.93), (0.046, 5.985, "s"), (0, 6.0, "s"), (-0.046, 5.985, "s")]), "black", z=6)
    a.fr("brace", "arm", P([(-0.018, 5.26), (0.018, 5.26), (0.014, 5.76), (-0.014, 5.76)]), "black", z=7)
    a.fr("head", "head", G([(-0.15, 5.79), (-0.115, 5.848, "s"), (0, 5.878, "s"), (0.115, 5.848, "s"), (0.15, 5.79), (0.1, 5.748, "s"), (0, 5.738, "s"), (-0.1, 5.748, "s")]), "white", z=8)
    a.fr("head-shade", "head", G([(-0.15, 5.79), (0, 5.806, "s"), (0.15, 5.79), (0.1, 5.748, "s"), (0, 5.738, "s"), (-0.1, 5.748, "s")]), "black", role="texture", z=9)
    a.fr("head-lens", "head", K([(-0.085, 5.77), (0, 5.764), (0.085, 5.77)], 0.016, peak=0.5), "white", role="texture", z=10)
    a.fr("head-glint", "head", K([(-0.08, 5.836), (-0.02, 5.852), (0.04, 5.852)], 0.007, peak=0.3), "black", role="texture", z=10)

    a.pl("slab", "foundation", P([(-0.25, -0.25), (0.25, -0.25), (0.25, 0.25), (-0.25, 0.25)]), "white", hatch="kakeami", z=1)
    a.pl("slab-shade", "foundation", P([(-0.25, -0.25), (0.25, -0.25), (0.25, 0.25), (0.2, 0.2), (0.2, -0.2), (-0.2, -0.2)]), "black", role="texture", z=2)
    a.pl("flare", "pole", E(0, 0, 0.125, 0.125), "black", z=3)
    a.pl("pole", "pole", E(0, 0, 0.085, 0.085), "white", z=4)
    a.pl("pole-shade", "pole", G([(0.085, 0, "s"), (0.06, -0.06, "s"), (0, -0.085, "s"), (0.03, -0.03, "s")]), "black", role="texture", z=5)
    a.pl("cap", "pole", E(0, 0, 0.046, 0.046), "black", z=6)
    a.pl("arm", "arm", P([(0.03, -0.026), (0.75, -0.026), (0.75, 0.026), (0.03, 0.026)]), "black", z=7)
    head = [(0.7, -0.07), (0.76, -0.125, "s"), (1.0, -0.15, "s"), (1.18, -0.12, "s"), (1.225, 0, "s"), (1.18, 0.12, "s"), (1.0, 0.15, "s"), (0.76, 0.125, "s"), (0.7, 0.07)]
    a.pl("head", "head", G(head), "white", z=8)
    a.pl("head-shade", "head", G([(0.7, -0.07), (0.76, -0.125, "s"), (1.0, -0.15, "s"), (1.18, -0.12, "s"), (1.225, 0, "s"), (1.16, -0.07, "s"), (1.0, -0.1, "s"), (0.8, -0.085, "s")]), "black", role="texture", z=9)
    for i, x in enumerate((0.86, 0.94, 1.02, 1.1)):
        a.pl(f"head-fin-{i + 1}", "head", K([(x, 0.105), (x + 0.004, 0.02), (x, -0.055)], 0.012, peak=0.3), "black", role="texture", z=10)
