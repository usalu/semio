"""🐈 Domestic cat in aquarell: a ginger tabby of soft ochre wash bodies (one per bone, so every pose keeps its shape), burnt-sienna stripes and belly shadow, white paper bib and socks, and a few graphite strokes for back, head and legs."""
s = Sheet("🐕️animals/domestic-cat", lift=0.23511)
E_, F_, P_ = "elevation", "front", "plan"
ALL = (E_, F_, P_)
FUR, WARM, STRIPE, COOL, PINK, EYE = "yellow-ochre-pale", "burnt-sienna-pale", "burnt-sienna", "shadow-blue", "alizarin-pale", "sepia"

# soft bodies: sections (u along the bone, v, w, half depth, half width) in the frame of the bone, the same body in all three views
LEG = {
    "thigh": [(-0.01, -0.005, 0, 0.04, 0.022), (0.04, -0.008, 0, 0.04, 0.024), (0.085, -0.006, 0, 0.026, 0.02), (0.1, 0, 0, 0.018, 0.016)],
    "shank": [(0.0, 0, 0, 0.02, 0.016), (0.05, 0.004, 0, 0.016, 0.014), (0.104, 0, 0, 0.011, 0.011)],
    "metatarsus": [(0, 0, 0, 0.011, 0.011), (0.07, 0, 0, 0.01, 0.011)],
    "scapula": [(0.0, 0, 0, 0.026, 0.012), (0.035, 0, 0, 0.03, 0.014), (0.066, 0, 0, 0.024, 0.014)],
    "humerus": [(0, 0, 0, 0.024, 0.014), (0.045, 0, 0, 0.022, 0.015), (0.09, 0, 0, 0.016, 0.013)],
    "forearm": [(0, 0, 0, 0.016, 0.013), (0.045, 0, 0, 0.012, 0.012), (0.084, 0, 0, 0.01, 0.011)],
    "metacarpus": [(0, 0, 0, 0.01, 0.011), (0.04, 0, 0, 0.01, 0.012)],
}
HIND_PAW = [(0.0, 0.004, 0, 0.01, 0.013), (0.02, 0.003, 0, 0.011, 0.015), (0.032, 0.0, 0, 0.008, 0.012)]
FORE_PAW = [(0.0, 0.004, 0, 0.01, 0.013), (0.016, 0.003, 0, 0.011, 0.015), (0.027, 0, 0, 0.008, 0.012)]
for side, swatch, tone, z in (("f", WARM, 0.75, 1), ("n", FUR, 0.85, 6)):
    for part in ("thigh", "shank", "metatarsus"):
        s.loft(f"{part}-h{side}", f"{part}-h{side}", LEG[part], swatch, tone, z, line=False)
    for part in ("scapula", "humerus", "forearm", "metacarpus"):
        s.loft(f"{part}-f{side}", f"{part}-f{side}", LEG[part], swatch, tone, z, line=False)
    s.loft(f"sock-h{side}", f"paw-h{side}", HIND_PAW, "paper", 0.95, z + 0.1)
    s.loft(f"sock-f{side}", f"paw-f{side}", FORE_PAW, "paper", 0.95, z + 0.1)
for i, (bone, r0, r1, length) in enumerate((("tail-1", 0.019, 0.016, 0.064), ("tail-2", 0.016, 0.015, 0.064), ("tail-3", 0.015, 0.014, 0.063), ("tail-4", 0.014, 0.013, 0.059))):
    s.loft(f"tail-{i}", bone, [(0, 0, 0, r0, r0), (length, 0, 0, r1, r1)], FUR, 0.85, 2, line=False)
s.loft("tail-tip", "tail-5", [(0, 0, 0, 0.013, 0.013), (0.036, 0, 0, 0.011, 0.011), (0.046, 0, 0, 0.008, 0.008)], FUR, 0.85, 2, line=False)
s.loft("tail-ring-0", "tail-2", [(0.02, 0, 0, 0.014, 0.014), (0.04, 0, 0, 0.0135, 0.0135)], STRIPE, 0.5, 2.1, line=False)
s.loft("tail-ring-1", "tail-4", [(0.01, 0, 0, 0.012, 0.012), (0.03, 0, 0, 0.0115, 0.0115)], STRIPE, 0.5, 2.1, line=False)
s.loft("tail-ring-2", "tail-5", [(0.026, 0, 0, 0.011, 0.011), (0.044, 0, 0, 0.008, 0.008)], STRIPE, 0.5, 2.1, line=False)
s.loft("rump", "pelvis", [(-0.02, -0.032, 0, 0.06, 0.046), (0.03, -0.04, 0, 0.066, 0.052), (0.06, -0.045, 0, 0.064, 0.052)], FUR, 0.85, 3, line=False)
s.loft("loin", "lumbar", [(-0.03, -0.052, 0, 0.062, 0.052), (0.03, -0.058, 0, 0.068, 0.06), (0.09, -0.06, 0, 0.07, 0.062), (0.15, -0.062, 0, 0.07, 0.06)], FUR, 0.85, 3, line=False)
s.loft("ribs", "thorax-a", [(-0.02, -0.056, 0, 0.07, 0.06), (0.04, -0.05, 0, 0.07, 0.06), (0.08, -0.045, 0, 0.066, 0.056)], FUR, 0.85, 3, line=False)
s.loft("chest", "thorax-b", [(0.0, -0.045, 0, 0.066, 0.054), (0.04, -0.035, 0, 0.06, 0.05), (0.062, -0.03, 0, 0.05, 0.044)], FUR, 0.85, 3, line=False)
s.loft("neck", "neck", [(-0.01, 0.0, 0, 0.05, 0.036), (0.04, 0.0, 0, 0.042, 0.034), (0.075, 0.002, 0, 0.036, 0.032)], FUR, 0.85, 3.2, line=False)
s.loft("belly-shade-loin", "lumbar", [(0.0, -0.09, 0, 0.026, 0.045), (0.07, -0.095, 0, 0.03, 0.05), (0.14, -0.096, 0, 0.03, 0.048)], WARM, 0.75, 3.3, line=False, views=(E_, F_))
s.loft("belly-shade-ribs", "thorax-a", [(0.0, -0.093, 0, 0.03, 0.048), (0.07, -0.082, 0, 0.026, 0.044)], WARM, 0.75, 3.3, line=False, views=(E_, F_))
s.loft("flank-shade", "lumbar", [(0.0, -0.05, -0.034, 0.05, 0.02), (0.14, -0.05, -0.036, 0.05, 0.02)], WARM, 0.75, 3.3, line=False, views=(P_,))
for i, (bone, u) in enumerate((("lumbar", 0.005), ("lumbar", 0.045), ("lumbar", 0.085), ("lumbar", 0.125), ("thorax-a", 0.03))):
    s.loft(f"stripe-{i}", bone, [(u, -0.022, 0, 0.03, 0.046), (u + 0.006, -0.022, 0, 0.032, 0.05)], STRIPE, 0.5, 3.4, line=False, views=(E_, P_), cap=(0.006, 0.006))
s.loft("bib", "thorax-b", [(0.035, -0.066, 0, 0.026, 0.034), (0.074, -0.046, 0, 0.026, 0.03)], "paper", 0.95, 3.5, line=False)
s.loft("head", "head", [(-0.008, 0.002, 0, 0.03, 0.03), (0.02, 0.004, 0, 0.041, 0.04), (0.05, 0.0, 0, 0.036, 0.038), (0.075, -0.008, 0, 0.024, 0.026), (0.086, -0.012, 0, 0.014, 0.018)], FUR, 0.85, 4, line=False)
s.loft("muzzle", "head", [(0.064, -0.017, 0, 0.015, 0.02), (0.09, -0.016, 0, 0.011, 0.015)], "paper", 0.95, 4.1, line=False)
for side, z in (("f", 3.9), ("n", 4.2)):
    s.loft(f"ear-{side}", f"ear-{side}", [(0.0, 0.0, 0, 0.014, 0.016), (0.03, 0.0, 0, 0.008, 0.01), (0.052, 0.0, 0, 0.002, 0.003)], FUR, 0.85, z, line=False, cap=(0.004, 0))
    s.loft(f"ear-inner-{side}", f"ear-{side}", [(0.008, -0.004, 0, 0.007, 0.009), (0.03, -0.003, 0, 0.003, 0.005)], PINK, 0.8, z + 0.05, line=False, views=(E_, F_), cap=(0.003, 0.002))

# graphite, side elevation (ahead, up)
s.ground(E_, "ground-wash-hind", "paw-hn", [(-0.05, 0.004), (0.0, 0.006), (0.05, 0.003), (0.075, -0.003), (0.02, -0.008), (-0.04, -0.006)])
s.ground(E_, "ground-wash-fore", "paw-fn", [(0.2, 0.004), (0.25, 0.006), (0.3, 0.003), (0.33, -0.003), (0.27, -0.008), (0.21, -0.006)])
s.pencil(E_, "back-line", "lumbar", [(-0.03, 0.252), (0.03, 0.265), (0.1, 0.268), (0.18, 0.264), (0.25, 0.256)], 7)
s.pencil(E_, "belly-line", "lumbar", [(0.07, 0.135), (0.13, 0.124), (0.2, 0.121), (0.26, 0.124)], 7)
s.pencil(E_, "chest-line", "thorax-b", [(0.3, 0.215), (0.322, 0.185), (0.312, 0.15), (0.29, 0.13)], 7)
s.pencil(E_, "brow-line", "head", [(0.365, 0.312), (0.395, 0.305), (0.418, 0.285), (0.43, 0.264), (0.42, 0.246), (0.395, 0.235)], 7)
s.pencil(E_, "jaw-line", "head", [(0.395, 0.235), (0.365, 0.232), (0.345, 0.24)], 7)
s.pencil(E_, "ear-line", "ear-n", [(0.338, 0.303), (0.36, 0.356), (0.366, 0.302)], 7, curve=False)
s.pencil(E_, "whisker-0", "head", [(0.415, 0.252), (0.432, 0.246), (0.446, 0.247)], 7)
s.pencil(E_, "whisker-1", "head", [(0.413, 0.248), (0.43, 0.237), (0.443, 0.233)], 7)
s.pencil(E_, "tail-line", "tail-3", [(-0.15, 0.283), (-0.2, 0.3), (-0.24, 0.318)], 7)
s.pencil(E_, "tail-root-line", "tail-1", [(-0.03, 0.236), (-0.06, 0.236), (-0.09, 0.24)], 7)
s.pencil(E_, "haunch-line", "thigh-hn", [(-0.03, 0.25), (-0.045, 0.2), (-0.02, 0.15), (0.02, 0.132)], 7)
s.pencil(E_, "hock-line", "shank-hn", [(0.04, 0.14), (0.0, 0.105), (-0.04, 0.085)], 7)
s.pencil(E_, "cannon-line", "metatarsus-hn", [(-0.047, 0.08), (-0.042, 0.055), (-0.036, 0.03)], 7)
s.pencil(E_, "elbow-line", "humerus-fn", [(0.27, 0.18), (0.225, 0.15), (0.203, 0.13)], 7)
s.pencil(E_, "foreleg-line", "forearm-fn", [(0.235, 0.13), (0.237, 0.095), (0.236, 0.06)], 7)
s.glaze(E_, "eye", "head", ring(0.392, 0.283, [0.005, 0.0045, 0.005, 0.0048, 0.005, 0.0046]), EYE, 0.25, 6.9)
s.glaze(E_, "nose", "head", ring(0.427, 0.262, [0.004, 0.0036, 0.004, 0.0038, 0.004]), "alizarin", 0.5, 6.9)

# graphite, front elevation (left, up)
s.ground(F_, "ground-wash-near", "paw-fn", [(-0.07, 0.003), (-0.03, 0.005), (0.0, 0.002), (-0.02, -0.007), (-0.06, -0.006)])
s.ground(F_, "ground-wash-far", "paw-ff", [(0.01, 0.003), (0.04, 0.005), (0.08, 0.002), (0.06, -0.007), (0.02, -0.006)])
s.pencil(F_, "head-line", "head", [(-0.04, 0.27), (-0.03, 0.305), (0.0, 0.316), (0.03, 0.305), (0.04, 0.27), (0.025, 0.24), (0.0, 0.232), (-0.025, 0.24)], 7, closed=True)
s.pencil(F_, "ear-line-n", "ear-n", [(-0.044, 0.3), (-0.03, 0.354), (-0.01, 0.305)], 7, curve=False)
s.pencil(F_, "ear-line-f", "ear-f", [(0.01, 0.305), (0.03, 0.354), (0.044, 0.3)], 7, curve=False)
s.pencil(F_, "flank-line-n", "lumbar", [(-0.058, 0.245), (-0.063, 0.19), (-0.05, 0.135)], 6.5)
s.pencil(F_, "flank-line-f", "lumbar", [(0.058, 0.245), (0.063, 0.19), (0.05, 0.135)], 6.5)
s.pencil(F_, "mouth", "head", [(-0.012, 0.243), (0.0, 0.25), (0.012, 0.243)], 7, curve=False)
s.pencil(F_, "whisker-0", "head", [(-0.02, 0.252), (-0.045, 0.25), (-0.062, 0.256)], 7)
s.pencil(F_, "whisker-1", "head", [(0.02, 0.252), (0.045, 0.25), (0.062, 0.256)], 7)
s.glaze(F_, "eye-n", "head", ring(-0.017, 0.283, [0.006, 0.0055, 0.006, 0.0058, 0.006, 0.0056]), EYE, 0.25, 6.9)
s.glaze(F_, "eye-f", "head", ring(0.017, 0.283, [0.006, 0.0056, 0.006, 0.0055, 0.006, 0.0058]), EYE, 0.25, 6.9)
s.glaze(F_, "nose", "head", ring(0.0, 0.258, [0.005, 0.0045, 0.005, 0.0046, 0.005]), "alizarin", 0.5, 6.9)

# graphite, plan (ahead, left)
s.ground(P_, "ground-wash-hind", "paw-hn", [(-0.02, -0.05), (0.02, -0.062), (0.05, -0.05), (0.045, -0.035), (0.02, -0.048)])
s.ground(P_, "ground-wash-fore", "paw-fn", [(0.233, -0.05), (0.273, -0.062), (0.303, -0.05), (0.298, -0.035), (0.273, -0.048)])
s.pencil(P_, "flank-line-f", "lumbar", [(-0.02, 0.045), (0.06, 0.06), (0.15, 0.063), (0.24, 0.058), (0.3, 0.045)], 7)
s.pencil(P_, "flank-line-n", "lumbar", [(-0.02, -0.045), (0.06, -0.06), (0.15, -0.063), (0.24, -0.058), (0.3, -0.045)], 7)
s.pencil(P_, "head-line", "head", [(0.33, 0.0), (0.345, 0.035), (0.38, 0.041), (0.41, 0.025), (0.429, 0.0), (0.41, -0.025), (0.38, -0.041), (0.345, -0.035)], 7, closed=True)
s.pencil(P_, "ear-line-f", "ear-f", [(0.34, 0.012), (0.352, 0.042), (0.364, 0.012)], 7, curve=False)
s.pencil(P_, "ear-line-n", "ear-n", [(0.34, -0.012), (0.352, -0.042), (0.364, -0.012)], 7, curve=False)
s.pencil(P_, "tail-line", "tail-3", [(-0.15, 0.014), (-0.2, 0.013), (-0.24, 0.012)], 7)

# more graphite, so the line views read as a whole cat although the washes carry no line
for i, (bone, points) in enumerate((
    ("tail-1", [(-0.035, 0.268), (-0.07, 0.271), (-0.1, 0.272)]), ("tail-2", [(-0.1, 0.271), (-0.13, 0.277), (-0.16, 0.285)]), ("tail-2", [(-0.096, 0.239), (-0.127, 0.245), (-0.158, 0.253)]),
    ("tail-3", [(-0.157, 0.254), (-0.185, 0.265), (-0.213, 0.278)]), ("tail-4", [(-0.214, 0.279), (-0.24, 0.29), (-0.268, 0.303)]), ("tail-5", [(-0.27, 0.33), (-0.31, 0.338), (-0.326, 0.327), (-0.31, 0.314), (-0.27, 0.304)]),
    ("thigh-hn", [(0.03, 0.2), (0.06, 0.16), (0.062, 0.14)]), ("shank-hn", [(0.06, 0.14), (0.02, 0.1), (-0.02, 0.082)]), ("metatarsus-hn", [(-0.024, 0.082), (-0.016, 0.05), (-0.012, 0.03)]),
    ("forearm-fn", [(0.208, 0.13), (0.212, 0.09), (0.214, 0.058)]), ("metacarpus-fn", [(0.214, 0.055), (0.217, 0.042), (0.22, 0.03)]), ("metacarpus-fn", [(0.236, 0.058), (0.238, 0.044), (0.24, 0.03)]),
    ("neck", [(0.25, 0.256), (0.29, 0.28), (0.33, 0.3)]), ("neck", [(0.32, 0.2), (0.345, 0.225), (0.355, 0.236)]),
)):
    s.pencil(E_, f"sketch-{i}", bone, points, 7)
for i, (bone, points) in enumerate((
    ("forearm-fn", [(-0.052, 0.14), (-0.05, 0.09), (-0.048, 0.03)]), ("forearm-fn", [(-0.024, 0.13), (-0.023, 0.08), (-0.022, 0.03)]),
    ("forearm-ff", [(0.052, 0.14), (0.05, 0.09), (0.048, 0.03)]), ("forearm-ff", [(0.024, 0.13), (0.023, 0.08), (0.022, 0.03)]), ("thorax-b", [(-0.04, 0.14), (0.0, 0.125), (0.04, 0.14)]),
)):
    s.pencil(F_, f"sketch-{i}", bone, points, 7)
for i, (bone, points) in enumerate((
    ("tail-1", [(-0.03, 0.018), (-0.065, 0.016), (-0.1, 0.015)]), ("tail-1", [(-0.03, -0.018), (-0.065, -0.016), (-0.1, -0.015)]), ("tail-2", [(-0.1, 0.015), (-0.13, 0.0145), (-0.16, 0.014)]), ("tail-2", [(-0.1, -0.015), (-0.13, -0.0145), (-0.16, -0.014)]),
    ("tail-3", [(-0.15, -0.014), (-0.2, -0.013), (-0.24, -0.012)]), ("tail-5", [(-0.27, 0.012), (-0.32, 0.008), (-0.328, 0.0), (-0.32, -0.008), (-0.27, -0.012)]),
    ("neck", [(0.3, 0.045), (0.32, 0.04), (0.335, 0.036)]), ("neck", [(0.3, -0.045), (0.32, -0.04), (0.335, -0.036)]), ("pelvis", [(-0.02, 0.045), (-0.045, 0.02), (-0.045, -0.02), (-0.02, -0.045)]),
)):
    s.pencil(P_, f"sketch-{i}", bone, points, 7)

s.notes = text(
    "Drawn by hand for the aquarell style on the rig of the domestic cat; the realistic drawing was only read for the body length, the heights of back, belly and head and the joint positions.",
    "Von Hand für den Aquarell-Stil auf dem Rig der Hauskatze gezeichnet; die realistische Zeichnung wurde nur für Körperlänge, die Höhen von Rücken, Bauch und Kopf und die Gelenklagen gelesen.",
)
s.decisions = {
    "essence": text(
        "A ginger tabby made of soft washes without outlines: yellow-ochre bodies that overlap and deepen at the joints, a burnt-sienna belly shadow, five stripes over the back and three tail rings, the far legs in burnt sienna, bib, muzzle and socks left as paper. Graphite only where a sketch needs it: back, belly, brow, ear, haunch, hock and whiskers.",
        "Eine rote Tigerkatze aus weichen Lavierungen ohne Umriss: ockerfarbene Körper, die sich überlappen und an den Gelenken vertiefen, ein Bauchschatten in gebrannter Siena, fünf Streifen über den Rücken und drei Schwanzringe, die hinteren Beine in gebrannter Siena, Latz, Schnauze und Socken als Papier belassen. Graphit nur, wo eine Skizze ihn braucht: Rücken, Bauch, Stirn, Ohr, Keule, Sprunggelenk und Schnurrhaare.",
    ),
    "proportions": text(
        "Body 0.76 m long with the tail, 0.35 m to the ear tips, 0.13 m wide; joints sit on the bones, so standing, sitting, stretching and walking keep the anatomy. The tail is drawn a fifth fuller than measured, as wet fur reads.",
        "Körper mit Schwanz 0,76 m lang, 0,35 m bis zu den Ohrspitzen, 0,13 m breit; die Gelenke liegen auf den Knochen, so dass Stehen, Sitzen, Strecken und Gehen die Anatomie behalten. Der Schwanz ist ein Fünftel voller gezeichnet als gemessen, wie nasses Fell wirkt.",
    ),
    "simplified": text(
        "Every bone carries one soft body, the same in the three views; the trunk is four of them, each leg four and a sock; stripes are short bands across the back (side and plan only); the eye is a sepia dot, the nose an alizarin dot.",
        "Jeder Knochen trägt einen weichen Körper, derselbe in den drei Ansichten; der Rumpf besteht aus vier, jedes Bein aus vier und einer Socke; Streifen sind kurze Bänder über den Rücken (nur Seite und Grundriss); das Auge ist ein Sepia-Punkt, die Nase ein Alizarin-Punkt.",
    ),
    "omitted": text(
        "The jaw as a separate part, toes and pads, the inner ear in plan, shoulder and hip lines, fur texture.",
        "Der Unterkiefer als eigenes Teil, Zehen und Ballen, das Innenohr im Grundriss, Schulter- und Hüftlinien, Fellstruktur.",
    ),
}
s.write()
