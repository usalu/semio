"""🧍️ Manga standing adult at 1:100, 1:200 and 1:500, drawn and modelled by hand: the spiky spot-black hair keeps its spikes (nine, six, three), the eyes go from wedge to dash to nothing, the screentone jeans end as black legs under a white hoodie."""

SCALES = ["100", "200", "500"]
NOTES = text("Drawn by hand for the manga style on the rig of the standing adult.", "Von Hand für den Manga-Stil auf dem Rig des stehenden Erwachsenen gezeichnet.")

DECISIONS = {
    "100": {
        "essence": text(
            "The manga adult at 17 mm: spot-black hair of a few big spikes with one white zigzag highlight, a black eye under a heavy lash, pointed nose, white hoodie with black hem band and cuffs and a 20 % shadow plane, 50 % screentone jeans with a black shadow plane, black sneakers on a white sole, mitten hands with a thumb.",
            "Der Manga-Erwachsene mit 17 mm: flächenschwarzes Haar aus wenigen großen Stacheln mit einem weißen Zickzack-Glanz, schwarzes Auge unter schwerer Wimper, spitze Nase, weißer Hoodie mit schwarzem Saumband und Bündchen und einer 20-%-Schattenfläche, Jeans in 50-%-Raster mit schwarzer Schattenfläche, schwarze Sneaker auf weißer Sohle, Fäustlingshände mit Daumen.",
        ),
        "proportions": text("Stature 1.72 m with the hair mass 12 % larger than the skull, 7.4 heads, eye band at 45 % of the face height, shoulder width 0.44 m as measured; arms and legs are revolved on their bones.", "Körpergröße 1,72 m mit einer Haarmasse 12 % größer als der Schädel, 7,4 Kopfhöhen, Augenband auf 45 % der Gesichtshöhe, Schulterbreite 0,44 m wie gemessen; Arme und Beine sind an ihren Knochen gedreht."),
        "simplified": text("Three fingers and the index are one mitten wedge on the middle finger bone; one fold at the knee and one at the waist; the far leg is spot black, the far sleeve white.", "Drei Finger und der Zeigefinger sind ein Fäustlingskeil am Mittelfingerknochen; eine Falte am Knie und eine an der Taille; das ferne Bein ist Flächenschwarz, der ferne Ärmel weiß."),
        "omitted": text("Eye glint, brow, mouth, ear, drawstrings, pocket in the side view, elbow and shoulder folds, shoe glint.", "Augenglanz, Braue, Mund, Ohr, Kordeln, Tasche in der Seitenansicht, Ellbogen- und Schulterfalten, Schuhglanz."),
    },
    "200": {
        "essence": text(
            "The figure at 8.6 mm: black hair of five spikes, the eye as one black dash, white hoodie and hood, 50 % jeans, a white hand wedge and a black shoe wedge.",
            "Die Figur mit 8,6 mm: schwarzes Haar aus fünf Stacheln, das Auge als ein schwarzer Strich, weißer Hoodie mit Kapuze, Jeans in 50-%-Raster, ein weißer Handkeil und ein schwarzer Schuhkeil.",
        ),
        "proportions": text("Stature, head size, shoulder width and limb lengths as measured.", "Körpergröße, Kopfgröße, Schulterbreite und Gliederlängen wie gemessen."),
        "simplified": text("The hoodie is one shape on the torso bone, the hand one wedge on the hand bone, the far leg spot black; no shadow plane (they would be 0.2 mm wide).", "Der Hoodie ist eine Form am Rumpfknochen, die Hand ein Keil am Handknochen, das ferne Bein Flächenschwarz; keine Schattenfläche (sie wäre 0,2 mm breit)."),
        "omitted": text("Nose, lash, hair highlight, hem band, cuffs, folds, sole, fingers and thumb.", "Nase, Wimper, Haarglanz, Saumband, Bündchen, Falten, Sohle, Finger und Daumen."),
    },
    "500": {
        "essence": text(
            "The figure sign at 3.4 mm: a black three-spike hair cap on a white face wedge, white hoodie and arms, black legs and feet; the spikes are what makes the dot a manga head.",
            "Das Figurenzeichen mit 3,4 mm: eine schwarze Haarkappe mit drei Stacheln auf einem weißen Gesichtskeil, weißer Hoodie und Arme, schwarze Beine und Füße; die Stacheln machen den Punkt zum Manga-Kopf.",
        ),
        "proportions": text("Stature, shoulder width and the step of the feet as measured.", "Körpergröße, Schulterbreite und der Stand der Füße wie gemessen."),
        "simplified": text("The jeans turn spot black (a tone would be three dots wide); hood and hoodie are one shape.", "Die Jeans werden Flächenschwarz (ein Raster wäre drei Punkte breit); Kapuze und Hoodie sind eine Form."),
        "omitted": text("Every face detail, the hood, hands as detail, all inner lines.", "Jedes Gesichtsdetail, die Kapuze, Hände als Detail, alle Binnenlinien."),
    },
}

VOLUME_DECISIONS = {
    "100": {
        "essence": text("The 1:100 drawing as a body: black hair ellipsoid with nine big cones, three fringe cones and a white highlight ring, pointed face with nose cone, black eyes under lash slabs, boxy white hoodie in hem, belly and chest with 20 % shadow bands, black hem band and cuffs, 50 % jeans with black shadow bands, black slab sneakers on white soles, mitten hands with thumb.", "Die Zeichnung 1:100 als Körper: schwarzes Haarellipsoid mit neun großen Kegeln, drei Ponykegeln und weißem Glanzring, spitzes Gesicht mit Nasenkegel, schwarze Augen unter Wimpernplatten, kantiger weißer Hoodie aus Saum, Bauch und Brust mit 20-%-Schattenbändern, schwarzes Saumband und Bündchen, Jeans in 50 % mit schwarzen Schattenbändern, schwarze Plattensneaker auf weißen Sohlen, Fäustlingshände mit Daumen."),
        "proportions": text("All measures as drawn; shadow bands are the boxier corner lofts of the 1:50 body, 5 mm proud.", "Alle Maße wie gezeichnet; Schattenbänder sind die kantigeren Eck-Lofts des Körpers 1:50, 5 mm vorstehend."),
        "simplified": text("Arms carry no shadow band; fingers are one slab.", "Arme tragen kein Schattenband; die Finger sind eine Platte."),
        "omitted": text("Glints, brows, mouth, ears, drawstrings, pocket and fold spikes.", "Glanzpunkte, Brauen, Mund, Ohren, Kordeln, Tasche und Faltenstacheln."),
    },
    "200": {
        "essence": text("The 1:200 drawing as a body: black hair with six cones, a face wedge with nose and one black eye band, one white hoodie loft with hood, white arms and hand slabs, 50 % jeans and hips, black shoe slabs.", "Die Zeichnung 1:200 als Körper: schwarzes Haar mit sechs Kegeln, Gesichtskeil mit Nase und einem schwarzen Augenband, ein weißer Hoodie-Loft mit Kapuze, weiße Arme und Handplatten, Jeans und Hüfte in 50 %, schwarze Schuhplatten."),
        "proportions": text("All measures as drawn.", "Alle Maße wie gezeichnet."),
        "simplified": text("One loft per limb segment; the eye band is one flat ellipsoid across the face.", "Ein Loft je Gliedsegment; das Augenband ist ein flaches Ellipsoid quer über das Gesicht."),
        "omitted": text("Shadow bands, hem band, cuffs, soles, fingers and highlight ring.", "Schattenbänder, Saumband, Bündchen, Sohlen, Finger und Glanzring."),
    },
    "500": {
        "essence": text("The figure sign as a body: black hair with three cones on a white face wedge, white hoodie loft, arms and hands, black legs, hips and shoes.", "Das Figurenzeichen als Körper: schwarzes Haar mit drei Kegeln auf weißem Gesichtskeil, weißer Hoodie-Loft, Arme und Hände, schwarze Beine, Hüfte und Schuhe."),
        "proportions": text("All measures as drawn; limbs at their true sections.", "Alle Maße wie gezeichnet; Glieder in wahrem Querschnitt."),
        "simplified": text("Nineteen solids, two or three sections per loft.", "Neunzehn Körper, zwei oder drei Schnitte je Loft."),
        "omitted": text("Nose, eyes, hood and every band.", "Nase, Augen, Kapuze und jedes Band."),
    },
}

SPIN = lambda bone: {"kind": "revolved", "axisBone": bone, "axis": "u", "axisX": 0, "axisZ": 0, "mirror": True}
HALF = lambda bone: {"kind": "revolved", "axisBone": bone, "axis": "u", "axisX": 0, "axisZ": 0}
THIGH = [(-0.092, 0.965), (0.09, 0.965), (0.064, 0.47), (-0.058, 0.47)]
SHANK = [(-0.058, 0.51), (0.064, 0.51), (0.05, 0.068), (-0.05, 0.068)]
SHOE = [(-0.062, 0.0), (0.2, 0.0), (0.213, 0.02), (0.19, 0.052), (0.09, 0.088), (0.052, 0.118), (-0.046, 0.118), (-0.066, 0.06)]
PALM = [(-0.034, 0.843), (0.036, 0.843), (0.042, 0.79), (0.038, 0.738), (-0.034, 0.738), (-0.04, 0.79)]
MITTEN = [(-0.034, 0.75), (0.038, 0.752), (0.036, 0.69), (0.0, 0.656), (-0.03, 0.69)]
THUMB = [(0.026, 0.83), (0.054, 0.802), (0.058, 0.768), (0.046, 0.748), (0.034, 0.776)]
HAND = [(-0.036, 0.845), (0.04, 0.845), (0.046, 0.78), (0.02, 0.68), (0.0, 0.656), (-0.03, 0.7)]
HAIR = {
    "100": {
        "elevation": [(0.1, 1.64), (0.082, 1.612), (0.05, 1.645), (0.01, 1.57), (-0.03, 1.6), (-0.06, 1.535), (-0.085, 1.59), (-0.136, 1.585), (-0.11, 1.645), (-0.14, 1.69), (-0.08, 1.7), (-0.06, 1.744), (0.0, 1.715), (0.05, 1.742), (0.08, 1.698), (0.116, 1.7)],
        "front": [(-0.088, 1.558), (-0.08, 1.61), (-0.118, 1.6), (-0.1, 1.66), (-0.13, 1.69), (-0.085, 1.7), (-0.06, 1.744), (-0.01, 1.712), (0.04, 1.745), (0.085, 1.7), (0.128, 1.685), (0.1, 1.65), (0.118, 1.6), (0.082, 1.61), (0.088, 1.558), (0.06, 1.645), (0.03, 1.612), (0.0, 1.652), (-0.035, 1.615), (-0.06, 1.648)],
        "plan": [(0.07, 0), (0.045, 0.04), (0.07, 0.085), (0.02, 0.085), (0.0, 0.126), (-0.05, 0.09), (-0.108, 0.07), (-0.085, 0.03), (-0.122, 0), (-0.085, -0.03), (-0.108, -0.07), (-0.05, -0.09), (0.0, -0.126), (0.02, -0.085), (0.07, -0.085), (0.045, -0.04)],
    },
    "200": {
        "elevation": [(0.1, 1.64), (0.07, 1.6), (0.0, 1.575), (-0.06, 1.54), (-0.136, 1.59), (-0.105, 1.66), (-0.14, 1.7), (-0.04, 1.744), (0.03, 1.712), (0.116, 1.705)],
        "front": [(-0.088, 1.56), (-0.085, 1.62), (-0.125, 1.63), (-0.09, 1.7), (-0.04, 1.744), (0.0, 1.71), (0.04, 1.744), (0.09, 1.7), (0.125, 1.63), (0.085, 1.62), (0.088, 1.56), (0.05, 1.64), (0.0, 1.615), (-0.05, 1.64)],
        "plan": [(0.07, 0), (0.04, 0.06), (0.06, 0.1), (0.0, 0.095), (-0.03, 0.126), (-0.08, 0.075), (-0.122, 0.04), (-0.1, 0), (-0.122, -0.04), (-0.08, -0.075), (-0.03, -0.126), (0.0, -0.095), (0.06, -0.1), (0.04, -0.06)],
    },
    "500": {
        "elevation": [(0.116, 1.7), (0.09, 1.62), (0.0, 1.6), (-0.07, 1.53), (-0.14, 1.62), (-0.12, 1.7), (-0.05, 1.744), (0.03, 1.71)],
        "front": [(-0.09, 1.56), (-0.125, 1.66), (-0.07, 1.72), (-0.03, 1.744), (0.0, 1.705), (0.04, 1.744), (0.08, 1.71), (0.125, 1.66), (0.09, 1.56), (0.06, 1.64), (-0.06, 1.64)],
        "plan": [(0.07, 0), (0.05, 0.09), (-0.02, 0.126), (-0.07, 0.08), (-0.122, 0), (-0.07, -0.08), (-0.02, -0.126), (0.05, -0.09)],
    },
}
CROWN = (-0.02, 1.662, 0)
SPIKES = {
    "100": [((0.05, 1.742, 0), 0.042), ((-0.06, 1.746, 0), 0.042), ((-0.142, 1.69, 0), 0.05), ((-0.138, 1.585, 0), 0.045), ((-0.01, 1.69, 0.132), 0.045), ((-0.01, 1.69, -0.132), 0.045), ((-0.03, 1.6, 0.118), 0.04), ((-0.03, 1.6, -0.118), 0.04), ((0.118, 1.702, 0), 0.04)],
    "200": [((-0.04, 1.746, 0), 0.042), ((-0.142, 1.7, 0), 0.055), ((-0.138, 1.59, 0), 0.05), ((-0.02, 1.64, 0.127), 0.055), ((-0.02, 1.64, -0.127), 0.055), ((0.116, 1.705, 0), 0.045)],
    "500": [((-0.04, 1.746, 0), 0.042), ((-0.15, 1.63, 0), 0.07), ((0.116, 1.7, 0), 0.05)],
}


def draw(a, scale):
    fine, sign = scale == "100", scale == "500"
    side = lambda points, s: points if s > 0 else mx(points)
    jeans = "black" if sign else "tone-dark"
    upper_arm = R([(-0.03, 0), (-0.03, 0.044), (0.0, 0.062), (0.08, 0.064), (0.335, 0.052), (0.335, 0)]) if fine else R([(-0.03, 0), (-0.03, 0.05), (0.02, 0.064), (0.335, 0.052), (0.335, 0)])
    forearm = R([(-0.02, 0), (-0.02, 0.052), (0.03, 0.054), (0.236, 0.043), (0.236, 0)]) if fine else R([(-0.02, 0), (-0.02, 0.053), (0.236, 0.043), (0.236, 0)])
    for sfx, s, z in (("l", 1, 0.5), ("r", -1, 6.0)):
        thick = {"kind": "extruded", "sweep": "w", "z0": min(s * 0.137, s * 0.169), "z1": max(s * 0.137, s * 0.169)}
        for view, base in (("elevation", z), ("front", 4.5), ("plan", 1.0)):
            plan = view == "plan"
            a.add(view, f"upper-arm-{sfx}", f"arm-{sfx}", upper_arm, "white", z=base + (0.4 if plan else 0), region="hoodie", solid=SPIN(f"arm-{sfx}"))
            a.add(view, f"forearm-{sfx}", f"forearm-{sfx}", forearm, "white", z=base + (0.2 if plan else 0.01), region="hoodie", solid=SPIN(f"forearm-{sfx}"))
            low = base - (0.2 if plan else 0)
            if fine:
                if not plan:
                    a.add(view, f"cuff-{sfx}", f"forearm-{sfx}", R([(0.2, 0), (0.2, 0.048), (0.252, 0.046), (0.252, 0)]), "black", z=base + 0.3, solid=SPIN(f"forearm-{sfx}"))
                    a.add(view, f"thumb-{sfx}", f"thumb-metacarpal-{sfx}", P(THUMB), "white", z=low + 0.23, region="hand-skin", solid=thick)
                a.add(view, f"palm-{sfx}", f"hand-{sfx}", P(PALM), "white", z=low + 0.2, region="hand-skin", solid=thick)
                a.add(view, f"fingers-{sfx}", f"middle-proximal-{sfx}", P(MITTEN), "white", z=low + 0.21, region="hand-skin", solid=thick)
            else:
                a.add(view, f"hand-{sfx}", f"hand-{sfx}", P(HAND), "white", z=low + 0.2, solid=thick)
        near = s < 0
        cloth = jeans if near else "black"
        lz = 3.0 if near else 1.0
        a.el(f"thigh-{sfx}", f"thigh-{sfx}", P(THIGH), cloth, z=lz, region="jeans")
        a.el(f"shank-{sfx}", f"shank-{sfx}", P(SHANK), cloth, z=lz + 0.01, region="jeans")
        a.el(f"shoe-{sfx}", f"foot-{sfx}", P(SHOE), "black", z=lz + 0.2)
        for view, base in (("front", 1.0), ("plan", 0.7)):
            a.add(view, f"thigh-{sfx}", f"thigh-{sfx}", R([(-0.06, 0), (-0.06, 0.07), (0.05, 0.078), (0.4133, 0.057), (0.4133, 0)]), jeans, z=base + (0.1 if view == "plan" else 0), region="jeans", solid=SPIN(f"thigh-{sfx}"))
            a.add(view, f"shank-{sfx}", f"shank-{sfx}", R([(-0.03, 0), (-0.03, 0.055), (0.05, 0.057), (0.42, 0.042), (0.42, 0)]), jeans, z=base + 0.01, region="jeans", solid=SPIN(f"shank-{sfx}"))
        a.fr(f"shoe-{sfx}", f"foot-{sfx}", P(side([(0.04, 0.0), (0.134, 0.0), (0.142, 0.035), (0.126, 0.088), (0.05, 0.088), (0.033, 0.035)], s)), "black", z=1.2)
        foot = [(-0.062, 0.045), (0.16, 0.04), (0.2, 0.058), (0.213, 0.09), (0.195, 0.125), (0.15, 0.136), (-0.05, 0.128), (-0.066, 0.09)]
        a.pl(f"shoe-{sfx}", f"foot-{sfx}", P(foot if s > 0 else my(foot)), "black", z=0.5)
        if fine:
            a.el(f"sole-{sfx}", f"foot-{sfx}", P([(-0.06, 0.004), (0.203, 0.004), (0.208, 0.026), (-0.063, 0.026)]), "white", role="texture", z=lz + 0.25)
            a.fr(f"sole-{sfx}", f"foot-{sfx}", P(side([(0.04, 0.004), (0.135, 0.004), (0.137, 0.026), (0.038, 0.026)], s)), "white", role="texture", z=1.25)
            a.pl(f"toe-cap-{sfx}", f"foot-{sfx}", P([(0.15, s * 0.06), (0.19, s * 0.07), (0.2, s * 0.09), (0.186, s * 0.114), (0.15, s * 0.118)][:: s]), "white", role="texture", z=0.6)
            a.fr(f"thigh-shade-{sfx}", f"thigh-{sfx}", R([(-0.06, 0.025), (-0.06, 0.07), (0.05, 0.078), (0.4133, 0.057), (0.4133, 0.02)]), "black", role="texture", z=1.1, solid=HALF(f"thigh-{sfx}"))
            a.fr(f"shank-shade-{sfx}", f"shank-{sfx}", R([(-0.03, 0.02), (-0.03, 0.055), (0.05, 0.057), (0.42, 0.042), (0.42, 0.014)]), "black", role="texture", z=1.11, solid=HALF(f"shank-{sfx}"))
            a.fr(f"lash-{sfx}", "head", K([(s * 0.068, 1.586), (s * 0.04, 1.606), (s * 0.012, 1.588)], 0.016, peak=0.5), "black", role="texture", z=5.2)
            a.fr(f"iris-{sfx}", "head", E(s * 0.04, 1.576, 0.016, 0.022), "black", role="texture", z=5.2)
            if near:
                a.el("thigh-shade", f"thigh-{sfx}", P([(0.04, 0.965), (0.09, 0.965), (0.064, 0.47), (0.024, 0.47)]), "black", role="texture", z=lz + 0.1)
                a.el("shank-shade", f"shank-{sfx}", P([(0.024, 0.51), (0.064, 0.51), (0.05, 0.068), (0.018, 0.068)]), "black", role="texture", z=lz + 0.11)
                a.el("knee-fold", f"shank-{sfx}", K([(-0.056, 0.502), (-0.02, 0.48), (0.022, 0.492)], 0.02, peak=0.3), "black", role="texture", z=lz + 0.15)
        elif not sign:
            a.fr(f"eye-{sfx}", "head", P(side([(0.018, 1.568), (0.064, 1.572), (0.062, 1.598), (0.018, 1.59)], s)), "black", role="texture", z=5.2)
    a.el("hips", "pelvis", P([(-0.1, 0.86), (0.095, 0.86), (0.098, 0.97), (-0.105, 0.97)]), jeans, z=2)
    a.fr("hips", "pelvis", P([(-0.14, 0.86), (0.14, 0.86), (0.142, 0.97), (-0.142, 0.97)]), jeans, z=0.9)
    a.el("neck", "neck", P([(-0.052, 1.45), (0.04, 1.45), (0.058, 1.5), (-0.03, 1.545)]), "white", z=3.8, region="face-skin")
    a.fr("neck", "neck", P([(-0.04, 1.43), (0.04, 1.43), (0.038, 1.505), (-0.038, 1.505)]), "white", z=3.8, region="face-skin")
    if fine:
        a.el("hood", "torso", G([(-0.075, 1.455), (-0.025, 1.495, "s"), (-0.06, 1.525, "s"), (-0.125, 1.5, "s"), (-0.154, 1.44, "s"), (-0.135, 1.38)]), "white", z=3.9)
        a.el("hood-inside", "torso", P([(-0.072, 1.468), (-0.03, 1.496), (-0.062, 1.516), (-0.104, 1.49)]), "black", role="texture", z=3.95)
        a.el("hem", "pelvis", P([(-0.116, 0.925), (0.106, 0.925), (0.106, 1.02), (-0.116, 1.02)]), "white", z=4.0, region="hoodie")
        a.el("belly", "lumbar", P([(-0.116, 0.99), (0.106, 0.99), (0.104, 1.19), (-0.118, 1.19)]), "white", z=4.01, region="hoodie")
        a.el("chest", "torso", G([(-0.118, 1.16), (0.104, 1.16), (0.116, 1.3, "s"), (0.098, 1.42), (0.05, 1.468), (-0.065, 1.475), (-0.12, 1.42, "s"), (-0.132, 1.3, "s")]), "white", z=4.02, region="hoodie")
        a.el("chest-shade", "torso", G([(0.04, 1.16), (0.104, 1.16), (0.116, 1.3, "s"), (0.098, 1.42), (0.058, 1.455), (0.06, 1.3, "s")]), "tone-light", role="texture", z=4.1)
        a.el("belly-shade", "lumbar", P([(0.04, 0.99), (0.106, 0.99), (0.104, 1.19), (0.04, 1.19)]), "tone-light", role="texture", z=4.1)
        a.el("hem-band", "pelvis", P([(-0.116, 0.925), (0.106, 0.925), (0.106, 0.962), (-0.116, 0.962)]), "black", z=4.2)
        a.el("waist-fold", "lumbar", K([(-0.114, 1.11), (-0.07, 1.058), (-0.01, 1.04)], 0.02, peak=0.3), "black", role="texture", z=4.3)
        a.el("chin-shadow", "neck", P([(-0.005, 1.505), (0.07, 1.482), (0.052, 1.456), (0.0, 1.47)]), "black", role="texture", z=4.4)
        a.el("face", "head", G([(0.074, 1.478), (0.0, 1.502), (-0.03, 1.53), (-0.085, 1.6, "s"), (-0.05, 1.688, "s"), (0.02, 1.705, "s"), (0.09, 1.66, "s"), (0.106, 1.6), (0.128, 1.564), (0.108, 1.55), (0.108, 1.512), (0.1, 1.49, "s")]), "white", z=5, region="face-skin")
        a.el("lash", "head", K([(0.052, 1.594), (0.078, 1.608), (0.103, 1.594)], 0.016, peak=0.45), "black", role="texture", z=5.2)
        a.el("iris", "head", E(0.084, 1.58, 0.013, 0.021), "black", role="texture", z=5.2)
        a.el("hair-glint", "head", P([(-0.07, 1.668), (-0.03, 1.694), (0.0, 1.672), (0.04, 1.692), (0.02, 1.662), (-0.01, 1.68), (-0.04, 1.654)]), "white", role="texture", z=5.6)
        a.fr("hood", "torso", P([(-0.105, 1.43), (-0.08, 1.5), (0, 1.522), (0.08, 1.5), (0.105, 1.43)]), "white", z=3.5)
        a.fr("hood-inside", "torso", P([(-0.072, 1.44), (-0.058, 1.49), (0, 1.505), (0.058, 1.49), (0.072, 1.44)]), "black", role="texture", z=3.6)
        a.fr("hem", "pelvis", P([(-0.142, 0.925), (0.142, 0.925), (0.14, 1.02), (-0.14, 1.02)]), "white", z=4.0, region="hoodie")
        a.fr("belly", "lumbar", P([(-0.14, 0.99), (0.14, 0.99), (0.142, 1.19), (-0.142, 1.19)]), "white", z=4.01, region="hoodie")
        a.fr("chest", "torso", G([(-0.142, 1.16), (0.142, 1.16), (0.152, 1.41), (0.07, 1.458), (0, 1.445, "s"), (-0.07, 1.458), (-0.152, 1.41)]), "white", z=4.02, region="hoodie")
        a.fr("body-shade", "torso", P([(0.062, 1.458), (0.152, 1.41), (0.142, 1.16), (0.072, 1.16), (0.086, 1.34)]), "tone-light", role="texture", z=4.1)
        a.fr("belly-shade", "lumbar", P([(0.072, 0.99), (0.14, 0.99), (0.142, 1.19), (0.072, 1.19)]), "tone-light", role="texture", z=4.1)
        a.fr("hem-band", "pelvis", P([(-0.142, 0.925), (0.142, 0.925), (0.141, 0.962), (-0.141, 0.962)]), "black", z=4.2)
        a.fr("pocket", "lumbar", P([(-0.085, 0.975), (-0.06, 1.1), (0.06, 1.1), (0.085, 0.975)], closed=False), "black", role="detail", z=4.3)
        a.fr("chin-shadow", "neck", P([(-0.038, 1.505), (0, 1.478), (0.038, 1.505), (0.039, 1.462), (0, 1.45), (-0.024, 1.47)]), "black", role="texture", z=3.85)
        a.fr("nose", "head", P([(0.0, 1.554), (0.012, 1.53), (-0.002, 1.534)]), "black", role="texture", z=5.2)
        a.fr("hair-glint", "head", P([(-0.07, 1.676), (-0.035, 1.698), (0, 1.676), (0.035, 1.698), (0.07, 1.676), (0.035, 1.67), (0, 1.652), (-0.035, 1.67)]), "white", role="texture", z=5.6)
        a.pl("shoulders", "torso", G([(-0.118, 0, "s"), (-0.1, 0.11, "s"), (-0.03, 0.165, "s"), (0.05, 0.16, "s"), (0.108, 0.09, "s"), (0.116, 0, "s"), (0.108, -0.09, "s"), (0.05, -0.16, "s"), (-0.03, -0.165, "s"), (-0.1, -0.11, "s")]), "white", z=2, region="hoodie")
        a.pl("shoulders-shade", "torso", G([(0.116, 0, "s"), (0.108, -0.09, "s"), (0.05, -0.16, "s"), (-0.03, -0.165, "s"), (-0.1, -0.11, "s"), (-0.04, -0.09, "s"), (0.03, -0.085, "s"), (0.06, -0.04, "s")]), "tone-light", role="texture", z=2.1)
        a.pl("hood", "torso", G([(-0.06, -0.1), (-0.12, -0.085, "s"), (-0.154, 0, "s"), (-0.12, 0.085, "s"), (-0.06, 0.1), (-0.08, 0, "s")]), "tone-light", z=2.2)
    else:
        torso = [(-0.116, 0.925), (0.106, 0.925), (0.106, 1.16), (0.116, 1.3), (0.098, 1.42), (0.05, 1.468), (-0.065, 1.475), (-0.12, 1.42), (-0.132, 1.3), (-0.118, 1.16)]
        if sign:
            torso = torso[:6] + [(-0.075, 1.5), (-0.154, 1.44), (-0.132, 1.3), (-0.118, 1.16)]
        else:
            a.el("hood", "torso", P([(-0.075, 1.455), (-0.04, 1.51), (-0.125, 1.5), (-0.154, 1.44), (-0.13, 1.38)]), "white", z=3.9)
            a.fr("hood", "torso", P([(-0.105, 1.43), (-0.08, 1.5), (0.08, 1.5), (0.105, 1.43)]), "white", z=3.5)
            a.pl("hood", "torso", P([(-0.06, -0.1), (-0.12, -0.085), (-0.154, 0), (-0.12, 0.085), (-0.06, 0.1), (-0.08, 0)]), "white", z=2.2)
            a.el("eye", "head", P([(0.066, 1.572), (0.104, 1.568), (0.106, 1.59), (0.07, 1.598)]), "black", role="texture", z=5.2)
        a.el("torso", "torso", P(torso), "white", z=4.02, region="hoodie")
        a.fr("torso", "torso", P([(-0.142, 0.925), (0.142, 0.925), (0.142, 1.16), (0.152, 1.41), (0.07, 1.458), (-0.07, 1.458), (-0.152, 1.41), (-0.142, 1.16)]), "white", z=4.02, region="hoodie")
        a.pl("shoulders", "torso", P([(-0.118, 0), (-0.1, 0.11), (-0.03, 0.165), (0.05, 0.16), (0.108, 0.09), (0.116, 0), (0.108, -0.09), (0.05, -0.16), (-0.03, -0.165), (-0.1, -0.11)] if not sign else [(-0.154, 0), (-0.1, 0.11), (-0.03, 0.165), (0.05, 0.16), (0.108, 0.09), (0.116, 0), (0.108, -0.09), (0.05, -0.16), (-0.03, -0.165), (-0.1, -0.11)]), "white", z=2, region="hoodie")
        a.el("face", "head", P([(0.074, 1.478), (-0.03, 1.52), (-0.08, 1.6), (-0.05, 1.69), (0.03, 1.705), (0.095, 1.66), (0.128, 1.564), (0.105, 1.5)]), "white", z=5, region="face-skin")
    a.fr("face", "head", P([(0, 1.478), (0.055, 1.508), (0.084, 1.58), (0.08, 1.66), (0.04, 1.705), (-0.04, 1.705), (-0.08, 1.66), (-0.084, 1.58), (-0.055, 1.508)]), "white", z=5, region="face-skin")
    a.pl("face", "head", P([(0.04, -0.078), (0.1, -0.045), (0.128, 0), (0.1, 0.045), (0.04, 0.078)]), "white", z=3, region="face-skin")
    for view in ("elevation", "front", "plan"):
        a.add(view, "hair", "head", P(HAIR[scale][view]), "black", z=3.5 if view == "plan" else 5.5, region="hair")


def model(m, scale):
    fine, sign = scale == "100", scale == "500"
    jeans = "black" if sign else "tone-dark"
    shade = lambda sections, a, k: [(x + a * rx, y, z + a * rz, rx * k, rz * k) for x, y, z, rx, rz in sections]
    for sfx, s in (("l", 1), ("r", -1)):
        z = 0.085 * s
        m.material = "denim"
        thigh = [(0, 0.96, z, 0.09, 0.075), (0.005, 0.75, z, 0.078, 0.07), (0.003, 0.49, z, 0.06, 0.058)]
        shank = [(0.003, 0.52, z, 0.061, 0.057), (0, 0.3, z, 0.055, 0.05), (0, 0.07, z, 0.05, 0.043)]
        if not fine:
            thigh, shank = [thigh[0], thigh[2]], [shank[0], shank[2]]
        m.loft(f"thigh-{sfx}", f"thigh-{sfx}", jeans, "y", thigh, exponent=3)
        m.loft(f"shank-{sfx}", f"shank-{sfx}", jeans, "y", shank, exponent=3)
        m.material = "canvas-sneaker"
        a, b = (0.04, 0.134) if s > 0 else (-0.134, -0.04)
        m.ext(f"shoe-{sfx}", f"foot-{sfx}", "black", "side", SHOE, a, b)
        z = 0.153 * s
        m.material = "fleece-sweatshirt"
        upper = [(0, 1.43, z, 0.044, 0.04), (0, 1.398, z, 0.062, 0.055), (0, 1.318, z, 0.064, 0.055), (0, 1.063, z, 0.052, 0.047)]
        fore = [(0, 1.104, z, 0.052, 0.046), (0, 1.054, z, 0.054, 0.047), (0, 0.848, z, 0.043, 0.04)]
        if not fine:
            upper, fore = [upper[0], upper[1], upper[3]], [fore[0], fore[2]]
        m.loft(f"upper-arm-{sfx}", f"arm-{sfx}", "white", "y", upper, exponent=3)
        m.loft(f"forearm-{sfx}", f"forearm-{sfx}", "white", "y", fore, exponent=3)
        m.material = "skin"
        a, b = (0.137, 0.169) if s > 0 else (-0.169, -0.137)
        if fine:
            m.ext(f"palm-{sfx}", f"hand-{sfx}", "white", "side", PALM, a, b)
            m.ext(f"fingers-{sfx}", f"middle-proximal-{sfx}", "white", "side", MITTEN, a + 0.002, b - 0.002)
            m.ext(f"thumb-{sfx}", f"thumb-metacarpal-{sfx}", "white", "side", THUMB, a, b - 0.004)
            m.ball(f"iris-{sfx}", "head", "black", (0.094, 1.577, 0.04 * s), (0.009, 0.022, 0.016), rot=[("y", -22 * s)], role="detail")
            m.ball(f"lash-{sfx}", "head", "black", (0.094, 1.6, 0.04 * s), (0.012, 0.008, 0.03), rot=[("y", -22 * s)], role="texture")
            m.material = "denim"
            z = 0.085 * s
            m.loft(f"thigh-shade-{sfx}", f"thigh-{sfx}", "black", "y", shade(thigh, 0.17, 0.8), exponent=8, role="texture")
            m.loft(f"shank-shade-{sfx}", f"shank-{sfx}", "black", "y", shade(shank, 0.17, 0.8), exponent=8, role="texture")
            m.material = "canvas-sneaker"
            a, b = (0.04, 0.134) if s > 0 else (-0.134, -0.04)
            m.ext(f"sole-{sfx}", f"foot-{sfx}", "white", "side", [(-0.066, 0.0), (0.208, 0.0), (0.213, 0.026), (-0.068, 0.026)], a - 0.005, b + 0.005, role="detail")
            m.material = "fleece-sweatshirt"
            m.loft(f"cuff-{sfx}", f"forearm-{sfx}", "black", "y", [(0, 0.884, 0.153 * s, 0.049, 0.045), (0, 0.832, 0.153 * s, 0.047, 0.044)], exponent=3)
        else:
            m.ext(f"hand-{sfx}", f"hand-{sfx}", "white", "side", HAND, a, b)
    m.material = "denim"
    m.loft("hips", "pelvis", jeans, "y", [(-0.003, 0.86, 0, 0.097, 0.14), (-0.003, 0.97, 0, 0.1, 0.142)], exponent=4)
    m.material = "fleece-sweatshirt"
    if fine:
        belly = [(-0.005, 0.99, 0, 0.111, 0.14), (-0.007, 1.19, 0, 0.111, 0.142)]
        chest = [(-0.007, 1.16, 0, 0.111, 0.142), (-0.008, 1.3, 0, 0.124, 0.15), (-0.011, 1.41, 0, 0.109, 0.152), (-0.008, 1.458, 0, 0.06, 0.08)]
        m.loft("hem", "pelvis", "white", "y", [(-0.005, 0.925, 0, 0.111, 0.142), (-0.005, 1.02, 0, 0.111, 0.14)], exponent=4)
        m.loft("hem-band", "pelvis", "black", "y", [(-0.005, 0.925, 0, 0.115, 0.146), (-0.005, 0.962, 0, 0.115, 0.146)], exponent=4)
        m.loft("belly", "lumbar", "white", "y", belly, exponent=4)
        m.loft("chest", "torso", "white", "y", chest, exponent=4)
        m.loft("belly-shade", "lumbar", "tone-light", "y", shade(belly, 0.16, 0.85), exponent=12, role="texture")
        m.loft("chest-shade", "torso", "tone-light", "y", shade(chest[:3], 0.16, 0.85), exponent=12, role="texture")
        m.ball("hood-inside", "torso", "black", (-0.068, 1.492, 0), (0.042, 0.022, 0.07), rot=[("z", 25)], role="texture")
    else:
        m.loft("torso", "torso", "white", "y", [(-0.005, 0.925, 0, 0.111, 0.142), (-0.007, 1.16, 0, 0.111, 0.142), (-0.008, 1.3, 0, 0.124, 0.15), (-0.011, 1.41, 0, 0.109, 0.152), (-0.008, 1.458, 0, 0.06, 0.08)], exponent=4)
    if not sign:
        m.ball("hood", "torso", "white", (-0.09, 1.455, 0), (0.065, 0.06, 0.1), rot=[("z", 25)])
    m.material = "skin"
    m.loft("neck", "neck", "white", "y", [(-0.01, 1.44, 0, 0.046, 0.04), (0.012, 1.53, 0, 0.044, 0.038)])
    face = [(0.07, 1.482, 0, 0.02, 0.015), (0.05, 1.508, 0, 0.052, 0.052), (0.012, 1.565, 0, 0.095, 0.08), (0.003, 1.63, 0, 0.092, 0.086), (-0.005, 1.69, 0, 0.06, 0.06), (-0.01, 1.705, 0, 0.02, 0.02)]
    m.loft("face", "head", "white", "y", face if fine else [face[0], face[2], face[3], face[5]], exponent=2.3)
    if not sign:
        m.cap("nose", "head", "white", (0.1, 1.566, 0), (0.128, 1.562, 0), 0.014, 0, role="detail")
    if scale == "200":
        m.ball("eye-band", "head", "black", (0.096, 1.582, 0), (0.012, 0.013, 0.064), role="texture")
    m.material = "hair"
    m.ball("hair", "head", "black", (-0.02, 1.655, 0), (0.1, 0.075, 0.097))
    if fine:
        m.ball("hair-glint", "head", "white", (-0.03, 1.655, 0), (0.016, 0.079, 0.087), role="texture")
        for i, tip in enumerate(((0.106, 1.612, 0.05), (0.108, 1.608, 0), (0.106, 1.612, -0.05))):
            m.cap(f"hair-fringe-{i + 1}", "head", "black", (0.07, 1.675, tip[2] * 0.85), tip, 0.034, 0)
    for i, (tip, r) in enumerate(SPIKES[scale]):
        m.cap(f"hair-spike-{i + 1}", "head", "black", tuple(CROWN[k] + (tip[k] - CROWN[k]) * 0.45 for k in range(3)), tip, r, 0)
