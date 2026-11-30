"""🏮 Street lamp in aquarell: an ultramarine column glazed with neutral tint and a sepia core down its shadow side, a granulating plinth and a warm ochre glow under the lantern."""
s = Sheet("🪑️objects/street-lamp")
E_, F_, P_ = "elevation", "front", "plan"

# side elevation (ahead, up)
s.ground(E_, "ground-wash", "foundation", [(-0.36, 0.006), (0.1, 0.016), (0.7, 0.008), (1.3, -0.004), (1.42, -0.022), (0.6, -0.04), (-0.1, -0.034), (-0.38, -0.018)])
s.wash(E_, "plinth", "foundation", [(-0.25, 0.0), (0.0, 0.004), (0.25, 0.0), (0.246, 0.075), (0.25, 0.148), (0.02, 0.153), (-0.248, 0.146), (-0.253, 0.07)], "neutral-tint-pale", 0.8, 0.5, curve=False, hatch="granulation")
s.glaze(E_, "plinth-shade", "foundation", [(0.0, 0.012), (0.12, 0.008), (0.238, 0.012), (0.24, 0.07), (0.236, 0.136), (0.13, 0.14), (0.06, 0.134), (0.03, 0.08)], "neutral-tint", 0.7, 0.55)
s.glaze(E_, "plinth-cool", "foundation", [(-0.2, 0.01), (0.0, 0.016), (0.236, 0.01), (0.238, 0.05), (0.1, 0.062), (-0.08, 0.05), (-0.22, 0.04)], "shadow-blue", 0.75, 0.56)
s.wash(E_, "column", "pole", [(-0.118, 0.15), (-0.1, 0.27), (-0.088, 0.5), (-0.08, 1.6), (-0.074, 2.9), (-0.06, 4.2), (-0.052, 5.3), (-0.046, 5.9), (-0.02, 6.0), (0.03, 5.996), (0.05, 5.9), (0.05, 5.3), (0.062, 4.1), (0.07, 2.8), (0.084, 1.5), (0.088, 0.5), (0.102, 0.26), (0.12, 0.15)], "ultramarine-pale", 0.95, 1)
s.glaze(E_, "column-shade", "pole", [(-0.02, 0.17), (0.106, 0.162), (0.094, 0.28), (0.08, 0.5), (0.077, 1.5), (0.064, 2.8), (0.056, 4.1), (0.044, 5.3), (0.042, 5.88), (0.02, 5.97), (-0.012, 5.88), (0.0, 5.2), (-0.018, 4.0), (0.004, 2.9), (-0.022, 1.7), (-0.004, 0.6)], "neutral-tint", 0.7, 1.05)
s.glaze(E_, "column-core", "pole", [(0.05, 0.18), (0.1, 0.17), (0.086, 0.3), (0.074, 0.55), (0.07, 1.5), (0.058, 2.8), (0.05, 4.1), (0.04, 5.2), (0.02, 5.25), (0.03, 4.1), (0.026, 2.9), (0.04, 1.6), (0.034, 0.7)], "sepia", 0.5, 1.06)
s.pencil(E_, "door", "pole", [(-0.036, 1.02), (-0.032, 1.5), (0.04, 1.505), (0.038, 1.0)], 1.1, curve=False)
s.pencil(E_, "band", "pole", [(-0.056, 5.33), (0.0, 5.322), (0.056, 5.332)], 1.1)
s.wash(E_, "strut", "arm", [(0.045, 5.362), (0.07, 5.332), (0.462, 5.762), (0.432, 5.782)], "ultramarine-pale", 0.75, 1.5, curve=False)
s.wash(E_, "bracket", "arm", [(0.03, 5.838), (0.38, 5.843), (0.76, 5.832), (0.766, 5.772), (0.4, 5.778), (0.03, 5.768)], "ultramarine-pale", 0.95, 2, curve=False)
s.glaze(E_, "bracket-shade", "arm", [(0.06, 5.8), (0.4, 5.806), (0.75, 5.798), (0.756, 5.779), (0.4, 5.785), (0.05, 5.776)], "neutral-tint", 0.7, 2.05)
s.glaze(E_, "glow-halo", "head", [(0.8, 5.752), (0.98, 5.76), (1.16, 5.755), (1.12, 5.7), (0.99, 5.665), (0.86, 5.695)], "yellow-ochre-pale", 0.88, 2.9)
s.wash(E_, "luminaire", "head", [(0.69, 5.8), (0.74, 5.85), (0.9, 5.863), (1.08, 5.855), (1.2, 5.83), (1.225, 5.795), (1.19, 5.762), (1.0, 5.747), (0.78, 5.75), (0.7, 5.765)], "ultramarine-pale", 0.8, 3)
s.glaze(E_, "luminaire-shade", "head", [(0.84, 5.8), (1.0, 5.812), (1.12, 5.81), (1.21, 5.796), (1.18, 5.768), (1.0, 5.754), (0.8, 5.757), (0.74, 5.775)], "neutral-tint", 0.5, 3.05)
s.glaze(E_, "lens-glow", "head", [(0.84, 5.772), (1.0, 5.779), (1.14, 5.774), (1.1, 5.757), (0.9, 5.754)], "yellow-ochre", 0.7, 3.1)

# front elevation (left, up)
s.ground(F_, "ground-wash", "foundation", [(-0.34, 0.008), (0.0, 0.016), (0.4, 0.006), (0.46, -0.02), (0.1, -0.04), (-0.32, -0.03)])
s.wash(F_, "plinth", "foundation", [(-0.25, 0.0), (0.02, 0.003), (0.25, 0.0), (0.247, 0.08), (0.25, 0.147), (-0.03, 0.152), (-0.25, 0.148), (-0.252, 0.06)], "neutral-tint-pale", 0.8, 0.5, curve=False, hatch="granulation")
s.glaze(F_, "plinth-shade", "foundation", [(0.01, 0.012), (0.13, 0.008), (0.238, 0.012), (0.239, 0.075), (0.236, 0.136), (0.12, 0.14), (0.05, 0.132), (0.03, 0.07)], "neutral-tint", 0.7, 0.55)
s.glaze(F_, "plinth-cool", "foundation", [(-0.21, 0.01), (0.0, 0.015), (0.236, 0.01), (0.238, 0.048), (0.1, 0.06), (-0.1, 0.052), (-0.22, 0.038)], "shadow-blue", 0.75, 0.56)
s.wash(F_, "column", "pole", [(-0.12, 0.15), (-0.102, 0.265), (-0.087, 0.52), (-0.082, 1.7), (-0.072, 3.0), (-0.062, 4.3), (-0.05, 5.4), (-0.048, 5.9), (-0.025, 5.998), (0.02, 6.0), (0.046, 5.9), (0.052, 5.2), (0.06, 4.0), (0.073, 2.7), (0.082, 1.4), (0.09, 0.5), (0.1, 0.27), (0.118, 0.15)], "ultramarine-pale", 0.95, 1)
s.glaze(F_, "column-shade", "pole", [(-0.016, 0.17), (0.104, 0.162), (0.092, 0.28), (0.082, 0.5), (0.075, 1.4), (0.066, 2.7), (0.054, 4.0), (0.046, 5.2), (0.04, 5.88), (0.016, 5.97), (-0.014, 5.86), (-0.002, 5.3), (-0.016, 4.2), (0.0, 3.0), (-0.018, 1.8), (-0.002, 0.7)], "neutral-tint", 0.7, 1.05)
s.glaze(F_, "column-core", "pole", [(0.05, 0.18), (0.098, 0.17), (0.084, 0.3), (0.076, 0.55), (0.068, 1.4), (0.06, 2.7), (0.048, 4.0), (0.04, 5.1), (0.02, 5.15), (0.028, 4.0), (0.03, 2.8), (0.038, 1.5), (0.036, 0.7)], "sepia", 0.5, 1.06)
s.pencil(F_, "band", "pole", [(-0.054, 5.332), (0.0, 5.324), (0.055, 5.33)], 1.1)
s.wash(F_, "bracket", "arm", [(-0.046, 5.84), (0.0, 5.85), (0.047, 5.838), (0.05, 5.6), (0.032, 5.345), (-0.028, 5.34), (-0.05, 5.6)], "ultramarine-pale", 0.8, 2)
s.glaze(F_, "glow-halo", "head", [(-0.11, 5.755), (0.0, 5.762), (0.11, 5.755), (0.08, 5.7), (0.0, 5.668), (-0.08, 5.698)], "yellow-ochre-pale", 0.88, 2.9)
s.wash(F_, "luminaire", "head", [(-0.137, 5.78), (-0.11, 5.832), (-0.03, 5.86), (0.06, 5.857), (0.125, 5.825), (0.137, 5.78), (0.1, 5.752), (0.0, 5.745), (-0.1, 5.752)], "ultramarine-pale", 0.8, 3)
s.glaze(F_, "luminaire-shade", "head", [(-0.03, 5.806), (0.06, 5.814), (0.118, 5.8), (0.126, 5.78), (0.09, 5.76), (0.0, 5.753), (-0.07, 5.764)], "neutral-tint", 0.5, 3.05)
s.glaze(F_, "lens-glow", "head", [(-0.09, 5.772), (0.0, 5.778), (0.08, 5.77), (0.05, 5.756), (-0.06, 5.756)], "yellow-ochre", 0.7, 3.1)

# plan (ahead, left)
s.ground(P_, "ground-wash", "foundation", [(-0.2, -0.3), (0.1, -0.34), (0.33, -0.32), (0.36, -0.1), (0.34, 0.14), (0.29, 0.2), (0.27, -0.05), (0.25, -0.26), (0.0, -0.27), (-0.2, -0.265)])
s.ground(P_, "ground-wash-head", "head", [(0.78, -0.17), (1.0, -0.2), (1.2, -0.19), (1.3, -0.12), (1.32, 0.0), (1.27, 0.03), (1.24, -0.08), (1.15, -0.145), (0.95, -0.15), (0.8, -0.13)], z=0.02)
s.wash(P_, "plinth", "foundation", [(-0.25, -0.25), (0.0, -0.247), (0.25, -0.25), (0.247, 0.02), (0.25, 0.25), (-0.02, 0.247), (-0.25, 0.25), (-0.252, -0.03)], "neutral-tint-pale", 0.8, 0.5, curve=False, hatch="granulation")
s.glaze(P_, "plinth-shade", "foundation", [(-0.2, -0.236), (0.0, -0.24), (0.236, -0.238), (0.24, 0.0), (0.236, 0.22), (0.19, 0.21), (0.17, 0.0), (0.15, -0.12), (0.05, -0.16), (-0.1, -0.17), (-0.2, -0.18)], "neutral-tint", 0.7, 0.55)
s.glaze(P_, "plinth-cool", "foundation", [(0.12, -0.232), (0.232, -0.232), (0.234, -0.1), (0.19, -0.13), (0.15, -0.18)], "shadow-blue", 0.75, 0.56)
s.wash(P_, "column", "pole", [(-0.12, 0.0), (-0.086, 0.083), (0.0, 0.118), (0.084, 0.086), (0.12, 0.0), (0.085, -0.084), (0.0, -0.12), (-0.083, -0.086)], "ultramarine-pale", 0.95, 1)
s.glaze(P_, "column-shade", "pole", [(-0.05, -0.09), (0.0, -0.108), (0.076, -0.076), (0.108, 0.0), (0.08, 0.06), (0.06, 0.0), (0.0, -0.05)], "neutral-tint", 0.7, 1.05)
s.pencil(P_, "cap", "pole", [(-0.046, 0.0), (-0.03, 0.034), (0.002, 0.045), (0.034, 0.03), (0.045, 0.0), (0.03, -0.033), (0.0, -0.046), (-0.033, -0.032)], 1.1, closed=True)
s.wash(P_, "bracket", "arm", [(0.02, 0.032), (0.4, 0.035), (0.76, 0.03), (0.765, -0.03), (0.4, -0.033), (0.02, -0.03)], "ultramarine-pale", 0.95, 2, curve=False)
s.glaze(P_, "bracket-shade", "arm", [(0.06, -0.004), (0.4, -0.002), (0.75, -0.006), (0.752, -0.022), (0.4, -0.024), (0.06, -0.022)], "neutral-tint", 0.7, 2.05, curve=False)
s.wash(P_, "luminaire", "head", [(0.69, 0.0), (0.72, 0.07), (0.82, 0.125), (1.0, 0.137), (1.15, 0.12), (1.215, 0.06), (1.225, -0.01), (1.2, -0.08), (1.12, -0.13), (0.95, -0.137), (0.8, -0.12), (0.71, -0.06)], "ultramarine-pale", 0.8, 3)
s.glaze(P_, "luminaire-shade", "head", [(0.82, -0.05), (1.0, -0.03), (1.13, 0.02), (1.2, 0.01), (1.196, -0.07), (1.11, -0.118), (0.95, -0.125), (0.8, -0.106)], "neutral-tint", 0.5, 3.05)
s.pencil(P_, "fin-0", "head", [(0.9, 0.085), (0.905, -0.02)], 3.1)
s.pencil(P_, "fin-1", "head", [(0.98, 0.095), (0.983, -0.01)], 3.1)
s.pencil(P_, "fin-2", "head", [(1.06, 0.09), (1.064, 0.0)], 3.1)

s.notes = text(
    "Drawn by hand for the aquarell style on the rig of the street lamp; nothing is traced or transformed from the realistic drawing, which was only read for the heights, the taper and the pivots.",
    "Von Hand für den Aquarell-Stil auf dem Rig der Strassenleuchte gezeichnet; nichts ist von der realistischen Zeichnung durchgepaust oder umgerechnet, sie wurde nur für Höhen, Verjüngung und Drehpunkte gelesen.",
)
s.decisions = {
    "essence": text(
        "A slender column in a pale ultramarine first wash, glazed with neutral tint and a pooled sepia core down the shadow side, a granulating grey plinth, and warm yellow ochre where the lens glows with a pale halo beneath it; an ultramarine stroke on the ground anchors it.",
        "Ein schlanker Mast in heller Ultramarin-Lavierung, auf der Schattenseite mit Neutraltinte und einem zusammengelaufenen Sepia-Kern lasiert, ein granulierender grauer Sockel und warmer Ocker, wo die Linse leuchtet, mit hellem Lichthof darunter; ein Ultramarin-Strich am Boden verankert ihn.",
    ),
    "proportions": text(
        "Height 6.00 m, reach 1.225 m, plinth 0.50 m square and the taper of the column are kept; edges wobble by about 10 mm (0.2 mm on paper).",
        "Höhe 6,00 m, Ausladung 1,225 m, Sockel 0,50 m im Quadrat und die Verjüngung des Masts bleiben; die Kanten schwanken um etwa 10 mm (0,2 mm auf dem Papier).",
    ),
    "simplified": text(
        "Base plate, shroud and cone are one soft column shape; the bracket, its sleeve and socket are one bar; the luminaire is one rounded body with a shadow wash and three pencil fins in plan; the inspection door and the brace band are single graphite strokes.",
        "Fussplatte, Manschette und Konus sind eine weiche Mastform; Ausleger, Muffe und Stutzen sind ein Stab; die Leuchte ist ein gerundeter Körper mit Schattenlavierung und drei Bleistift-Rippen im Grundriss; Wartungstür und Schelle sind einzelne Graphitstriche.",
    ),
    "omitted": text(
        "Anchor nuts and bolts, the clamp bolts and lugs, the gear-hatch joint and parting line of the luminaire, the dome cap seam.",
        "Ankermuttern und Bolzen, Klemmschrauben und Laschen, Gerätefach-Fuge und Trennlinie der Leuchte, die Naht der Kappe.",
    ),
}
s.write()
