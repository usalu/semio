"""🐈 The aquarell cat in 3D, modelled by hand: the soft ochre wash bodies of the drawing, one per bone, the far legs in the warmer wash, a burnt-sienna belly shadow, saddle stripes and tail rings that stand proud of the fur, paper bib, muzzle and socks.

Usage: python3 🧰️aquarell-volumes-domestic-cat.py
"""
import os
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️aquarell-volumes-board.py"), encoding="utf-8").read())

FURM, SKINM, EYEM = "short-fur", "bare-skin", "cornea"
FUR, WARM, STRIPE, PINK = "yellow-ochre-pale", "burnt-sienna-pale", "burnt-sienna", "alizarin-pale"
LEG = {
    "thigh": [(-0.01, -0.005, 0.006, 0.04, 0.022), (0.04, -0.008, 0.006, 0.04, 0.024), (0.085, -0.006, 0.003, 0.026, 0.02), (0.1, 0, 0, 0.018, 0.016)],
    "shank": [(0, 0, 0, 0.02, 0.016), (0.05, 0.004, 0, 0.016, 0.014), (0.104, 0, 0, 0.011, 0.011)],
    "metatarsus": [(0, 0, 0, 0.011, 0.011), (0.07, 0, 0, 0.01, 0.011)],
    "scapula": [(0, 0, 0, 0.026, 0.012), (0.035, 0, 0, 0.03, 0.014), (0.066, 0, 0, 0.024, 0.014)],
    "humerus": [(0, 0, 0.004, 0.024, 0.014), (0.045, 0, 0.004, 0.022, 0.015), (0.09, 0, 0, 0.016, 0.013)],
    "forearm": [(0, 0, 0, 0.016, 0.013), (0.045, 0, 0, 0.012, 0.012), (0.084, 0, 0, 0.01, 0.011)],
    "metacarpus": [(0, 0, 0, 0.01, 0.011), (0.04, 0, 0, 0.01, 0.012)],
}
PAW = {"h": [(0, 0.004, 0, 0.01, 0.013), (0.02, 0.003, 0, 0.011, 0.015), (0.032, 0, 0, 0.008, 0.012)], "f": [(0, 0.004, 0, 0.01, 0.013), (0.016, 0.003, 0, 0.011, 0.015), (0.027, 0, 0, 0.008, 0.012)]}
body = [
    soft("rump", "pelvis", FURM, FUR, brush([(-0.02, -0.032, 0, 0.06, 0.046), (0.03, -0.04, 0, 0.066, 0.052), (0.06, -0.045, 0, 0.064, 0.052)]), tone=0.85),
    soft("loin", "lumbar", FURM, FUR, brush([(-0.03, -0.052, 0, 0.062, 0.052), (0.03, -0.058, 0, 0.068, 0.06), (0.09, -0.06, 0, 0.07, 0.062), (0.15, -0.062, 0, 0.07, 0.06)]), tone=0.85),
    soft("ribs", "thorax-a", FURM, FUR, brush([(-0.02, -0.056, 0, 0.07, 0.06), (0.04, -0.05, 0, 0.07, 0.06), (0.08, -0.045, 0, 0.066, 0.056)]), tone=0.85),
    soft("chest", "thorax-b", FURM, FUR, brush([(0, -0.045, 0, 0.066, 0.054), (0.04, -0.035, 0, 0.06, 0.05), (0.062, -0.03, 0, 0.05, 0.044)]), tone=0.85),
    soft("neck", "neck", FURM, FUR, brush([(-0.01, 0, 0, 0.05, 0.036), (0.04, 0, 0, 0.042, 0.034), (0.075, 0.002, 0, 0.036, 0.032)]), tone=0.85),
    soft("belly-shade-loin", "lumbar", FURM, WARM, brush([(0, -0.1, 0, 0.028, 0.045), (0.07, -0.103, 0, 0.032, 0.05), (0.14, -0.104, 0, 0.032, 0.048)]), role="texture", tone=0.75),
    soft("belly-shade-ribs", "thorax-a", FURM, WARM, brush([(0, -0.1, 0, 0.032, 0.048), (0.07, -0.088, 0, 0.028, 0.044)]), role="texture", tone=0.75),
    soft("bib", "thorax-b", FURM, "paper", brush([(0.035, -0.075, 0, 0.026, 0.034), (0.078, -0.05, 0, 0.026, 0.03)]), role="texture", tone=0.95),
    soft("head", "head", FURM, FUR, brush([(-0.008, 0.002, 0, 0.03, 0.03), (0.02, 0.004, 0, 0.041, 0.04), (0.05, 0, 0, 0.036, 0.038), (0.075, -0.008, 0, 0.024, 0.026), (0.086, -0.012, 0, 0.014, 0.018)]), tone=0.85),
    soft("muzzle", "head", FURM, "paper", brush([(0.064, -0.019, 0, 0.017, 0.022), (0.09, -0.017, 0, 0.012, 0.016)]), role="texture", tone=0.95),
    blob("nose", "head", SKINM, "alizarin", (0.093, -0.009, 0), (0.005, 0.005, 0.006), role="detail", tone=0.5),
    blob("eye-n", "head", EYEM, "sepia", (0.0535, 0.0167, -0.031), (0.0055, 0.0055, 0.0055), role="detail", tone=0.25),
    blob("eye-f", "head", EYEM, "sepia", (0.0535, 0.0167, 0.031), (0.0055, 0.0055, 0.0055), role="detail", tone=0.25),
    soft("tail-tip", "tail-5", FURM, FUR, brush([(0, 0, 0, 0.013, 0.013), (0.036, 0, 0, 0.011, 0.011), (0.046, 0, 0, 0.008, 0.008)], start=False), tone=0.85),
    soft("tail-ring-0", "tail-2", FURM, STRIPE, [(0.016, 0, 0, 0.008, 0.008), (0.02, 0, 0, 0.0185, 0.0185), (0.04, 0, 0, 0.018, 0.018), (0.044, 0, 0, 0.008, 0.008)], role="texture", tone=0.5),
    soft("tail-ring-1", "tail-4", FURM, STRIPE, [(0.006, 0, 0, 0.007, 0.007), (0.01, 0, 0, 0.0165, 0.0165), (0.03, 0, 0, 0.016, 0.016), (0.034, 0, 0, 0.007, 0.007)], role="texture", tone=0.5),
    soft("tail-ring-2", "tail-5", FURM, STRIPE, [(0.024, 0, 0, 0.006, 0.006), (0.028, 0, 0, 0.0145, 0.0145), (0.04, 0, 0, 0.0128, 0.0128), (0.045, 0, 0, 0.006, 0.006)], role="texture", tone=0.5),
]
for k, (bone, r0, r1, length) in enumerate((("tail-1", 0.019, 0.016, 0.064), ("tail-2", 0.016, 0.015, 0.064), ("tail-3", 0.015, 0.014, 0.063), ("tail-4", 0.014, 0.013, 0.059))):
    body.append(soft(f"tail-{k}", bone, FURM, FUR, brush([(0, 0, 0, r0, r0), (length, 0, 0, r1, r1)]), tone=0.85))
for k, (bone, u, v) in enumerate((("lumbar", 0.005, -0.03), ("lumbar", 0.045, -0.03), ("lumbar", 0.085, -0.03), ("lumbar", 0.125, -0.03), ("thorax-a", 0.03, -0.022))):
    body.append(soft(f"stripe-{k}", bone, FURM, STRIPE, [(u - 0.005, v, 0, 0.02, 0.03), (u, v, 0, 0.046, 0.064), (u + 0.008, v, 0, 0.046, 0.064), (u + 0.013, v, 0, 0.02, 0.03)], role="texture", tone=0.5))
for side, s, swatch, tone in (("f", 1, WARM, 0.75), ("n", -1, FUR, 0.85)):
    for part, end in (("thigh", "h"), ("shank", "h"), ("metatarsus", "h"), ("scapula", "f"), ("humerus", "f"), ("forearm", "f"), ("metacarpus", "f")):
        body.append(soft(f"{part}-{end}{side}", f"{part}-{end}{side}", FURM, swatch, brush([(u, v, w * s, rx, ry) for u, v, w, rx, ry in LEG[part]]), tone=tone))
    for end in ("h", "f"):
        body.append(soft(f"sock-{end}{side}", f"paw-{end}{side}", FURM, "paper", brush(PAW[end]), tone=0.95))
    body += [
        soft(f"ear-{side}", f"ear-{side}", FURM, FUR, brush([(0, 0, 0, 0.014, 0.016), (0.03, 0, 0, 0.008, 0.01), (0.052, 0, 0, 0.002, 0.003)], end=False), tone=0.85),
        soft(f"ear-inner-{side}", f"ear-{side}", SKINM, PINK, brush([(0.008, -0.008, 0, 0.007, 0.009), (0.03, -0.006, 0, 0.003, 0.005)]), role="texture", tone=0.8),
        stroke(f"whisker-{side}-0", "head", FURM, "graphite", (0.08, -0.016, 0.014 * s), (0.094, -0.014, 0.052 * s), 0.002, 0.0015, role="detail", tone=0.3, texture=True),
        stroke(f"whisker-{side}-1", "head", FURM, "graphite", (0.08, -0.02, 0.014 * s), (0.09, -0.028, 0.05 * s), 0.002, 0.0015, role="detail", tone=0.3, texture=True),
    ]
write("🐕️animals/domestic-cat", body, {
    "essence": {"en": "A ginger tabby of soft ochre wash bodies, one per bone and round at both ends like a loaded brush stroke, so every pose keeps its shape. The far legs are in the warmer burnt-sienna wash, a burnt-sienna shadow hangs under the belly, five saddle stripes and three tail rings stand a few millimetres proud of the fur, bib, muzzle and socks are bare paper.", "de": "Ein rot getigerter Kater aus weichen Ocker-Lavierungskörpern, einer je Knochen und an beiden Enden rund wie ein Strich mit vollem Pinsel, sodass jede Pose ihre Form behält. Die abgewandten Beine stehen in der wärmeren Lavierung in gebrannter Siena, ein Siena-Schatten hängt unter dem Bauch, fünf Sattelstreifen und drei Schwanzringe stehen wenige Millimeter aus dem Fell, Latz, Schnauze und Socken sind blankes Papier."},
    "proportions": {"en": "0.76 m long with the tail, 0.35 m to the ear tips, 0.13 m wide, as in the aquarell drawing.", "de": "0,76 m lang mit Schwanz, 0,35 m bis zu den Ohrspitzen, 0,13 m breit, wie in der Aquarellzeichnung."},
    "simplified": {"en": "One body per bone for trunk, legs and tail; the paws are socks; the face is two sepia eyes, an alizarin nose, a paper muzzle and two whiskers a side; the ears are small cones with a pink inside.", "de": "Ein Körper je Knochen für Rumpf, Beine und Schwanz; die Pfoten sind Socken; das Gesicht besteht aus zwei Sepia-Augen, einer Alizarin-Nase, einer Papierschnauze und zwei Schnurrhaaren je Seite; die Ohren sind kleine Kegel mit rosa Innenseite."},
    "omitted": {"en": "Toes, claws, jaw, tongue, skeleton, the graphite contour of the drawing (the bodies carry the outline in 3D); the ground puddles (paint on the paper).", "de": "Zehen, Krallen, Kiefer, Zunge, Skelett, die Graphitkontur der Zeichnung (in 3D tragen die Körper den Umriss); die Bodenpfützen (Farbe auf dem Papier)."},
})
