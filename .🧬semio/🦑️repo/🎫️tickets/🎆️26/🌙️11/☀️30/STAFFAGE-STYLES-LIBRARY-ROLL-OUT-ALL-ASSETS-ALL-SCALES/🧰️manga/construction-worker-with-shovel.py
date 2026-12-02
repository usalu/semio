"""👷️ Manga construction worker with a shovel at 1:50, 1:100, 1:200 and 1:500, drawn and modelled by hand: a white hard hat with a spot-black shadow plane, heavy brows and a stubbled jaw, a black shirt with white rim lights, a screentone vest with white reflective bands, screentone trousers with black knee pads, black boots on a white sole, white gloves and a shovel with a white shaft, a black grip and a two-plane blade."""
import os
import sys

exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "b-kit.py")).read())

SLUG = "construction-worker-with-shovel"
SCALES = ["50", "100", "200", "500"]
HX, HY = -0.015, 1.622
NOTES = text(
    "Drawn and modelled by hand for the manga style on the rig of the construction worker: every vertex and every section typed in rest-pose metres or in the frame of its bone; nothing derived from the realistic shapes. Limbs, vest, hard hat and the shovel on its own bone are lofts, so driving, prying, lifting and resting move the one figure in all three views.",
    "Von Hand für den Manga-Stil auf dem Rig des Bauarbeiters gezeichnet und modelliert: jeder Punkt und jeder Schnitt in Metern der Ruhepose oder im System seines Knochens getippt; nichts aus den realistischen Formen abgeleitet. Gliedmaßen, Weste, Helm und die Schaufel auf eigenem Knochen sind Lofts, Einstechen, Hebeln, Heben und Ausruhen bewegen die eine Figur in allen drei Ansichten.",
)

DECISIONS = {
    "50": {
        "essence": text(
            "A manga site worker: a white hard hat with a ridge, a peak and a spot-black shadow plane, black nape spikes under its rim, narrow eyes under heavy slanted brows, a 20 % screentone stubble on a square jaw, a black shirt whose edges towards the upper-left light carry a white rim, a 20 % screentone warning vest with white reflective bands and a 50 % shadow plane, 50 % screentone trousers with a spot-black shadow plane, black knee pads and an outlined cargo pocket, black boots on a white sole, white gloves, and a shovel with a white ash shaft, a black D-grip and socket and a white blade cut by one black plane.",
            "Ein Manga-Bauarbeiter: weißer Schutzhelm mit Grat, Schirm und schwarzer Schattenfläche, schwarze Nackenstacheln unter dem Rand, schmale Augen unter schweren schrägen Brauen, Bartstoppeln in 20-%-Rasterfolie auf kantigem Kiefer, schwarzes Hemd, dessen dem Licht oben links zugewandte Kanten einen weißen Saum tragen, Warnweste in 20-%-Rasterfolie mit weißen Reflexbändern und 50-%-Schattenfläche, Hose in 50-%-Rasterfolie mit schwarzer Schattenfläche, schwarze Knieschoner und umrissene Beintasche, schwarze Stiefel auf weißer Sohle, weiße Handschuhe und eine Schaufel mit weißem Eschenstiel, schwarzem D-Griff und Tülle und weißem Blatt, das eine schwarze Fläche teilt.",
        ),
        "proportions": text(
            "Standing height, joints, limb lengths, helmet size and the shovel of 1.23 m with its 236 mm blade are the measured ones; the head is drawn slightly larger with a pointed chin.",
            "Standhöhe, Gelenke, Gliedmaßenlängen, Helmgröße und die Schaufel von 1,23 m mit ihrem 236-mm-Blatt sind die gemessenen; der Kopf ist etwas größer gezeichnet mit spitzem Kinn.",
        ),
        "simplified": text(
            "Every limb segment is one boxy loft; the gloved hand is a fist with a thumb; the helmet is a stepped dome with rim, peak and ridge; the vest braces run as two white slabs through the chest; folds are single tapered strokes.",
            "Jeder Gliedmaßenabschnitt ist ein kantiger Loft; die behandschuhte Hand ist eine Faust mit Daumen; der Helm ist eine gestufte Kuppel mit Rand, Schirm und Grat; die Westenträger laufen als zwei weiße Platten durch die Brust; Falten sind einzelne auslaufende Striche.",
        ),
        "omitted": text("Fingers, laces, the zip teeth, shirt buttons, the helmet harness and the hatching of the realistic vest.", "Finger, Schnürsenkel, Reißverschlusszähne, Hemdknöpfe, die Helmbänderung und die Schraffur der realistischen Weste."),
    },
    "100": {
        "essence": text(
            "The manga worker at 17 mm on paper: white hard hat with peak and black shadow plane, the eye a black wedge with one glint, a nose point, black shirt with a white rim on the near sleeve, 20 % vest with two white bands and a 50 % shadow band, 50 % trousers with a plain black shadow band and black knee pads, black boots on a white sole, white gloves, the shovel with white shaft, black grip and two-plane blade.",
            "Der Manga-Arbeiter mit 17 mm auf dem Papier: weißer Schutzhelm mit Schirm und schwarzer Schattenfläche, das Auge ein schwarzer Keil mit einem Glanzpunkt, eine Nasenspitze, schwarzes Hemd mit weißem Saum am nahen Ärmel, Weste in 20 % mit zwei weißen Bändern und 50-%-Schattenband, Hose in 50 % mit glattem schwarzem Schattenband und schwarzen Knieschonern, schwarze Stiefel auf weißer Sohle, weiße Handschuhe, die Schaufel mit weißem Stiel, schwarzem Griff und zweiflächigem Blatt.",
        ),
        "proportions": text("Height, joints, helmet and shovel as measured; head and eye band as at 1:50.", "Höhe, Gelenke, Helm und Schaufel wie gemessen; Kopf und Augenband wie bei 1:50."),
        "simplified": text("Two sections per limb loft; the D-grip is a bar on one stem; one fold at the near knee.", "Zwei Schnitte je Gliedmaßen-Loft; der D-Griff ist ein Steg auf einem Stiel; eine Falte am nahen Knie."),
        "omitted": text("Mouth, brows, ears, stubble, helmet ridge, vest braces and zip, cargo pockets, glove cuffs and the rim of the far sleeve.", "Mund, Brauen, Ohren, Bartstoppeln, Helmgrat, Westenträger und Reißverschluss, Beintaschen, Handschuhstulpen und der Saum des fernen Ärmels."),
    },
    "200": {
        "essence": text(
            "The worker at 9 mm: a thin-lined white hard hat with a black shadow plane, the eyes one black dash, black shirt, the vest as the one 20 % screentone plane of the figure, 50 % trousers, black wedge boots, white hands, and the shovel as a black stroke at true width with a black grip and a white blade with a black half.",
            "Der Arbeiter mit 9 mm: dünn umrissener weißer Schutzhelm mit schwarzer Schattenfläche, die Augen ein schwarzer Balken, schwarzes Hemd, die Weste als die eine 20-%-Rasterfläche der Figur, Hose in 50 %, schwarze Keilstiefel, weiße Hände und die Schaufel als schwarzer Strich in wahrer Breite mit schwarzem Griff und weißem Blatt mit schwarzer Hälfte.",
        ),
        "proportions": text("Height, joints, helmet and shovel length and blade as measured; the shaft keeps its 38 mm and is never thickened.", "Höhe, Gelenke, Helm, Schaufellänge und Blatt wie gemessen; der Stiel behält seine 38 mm und wird nie verdickt."),
        "simplified": text("Vest and shirt are one loft each; hand and cuff are one wedge; boot and toe are one wedge each; the shaft is spot black because a white tube with a contour would close up.", "Weste und Hemd sind je ein Loft; Hand und Stulpe sind ein Keil; Stiefel und Zehe sind je ein Keil; der Stiel ist flächenschwarz, weil ein weißes Rohr mit Kontur zuliefe."),
        "omitted": text("Nose, glints, peak as a separate part, reflective bands, knee pads, soles, shadow bands of the legs and all rims.", "Nase, Glanzpunkte, Schirm als eigenes Teil, Reflexbänder, Knieschoner, Sohlen, Schattenbänder der Beine und alle Säume."),
    },
    "500": {
        "essence": text(
            "The worker as a sign of 3.5 mm: a white hard-hat dome with a black front half over a white face wedge, a white vest between black arms, spot-black legs and boots, and the shovel as one black stroke ending in a thin-lined white blade.",
            "Der Arbeiter als Zeichen von 3,5 mm: weiße Helmkuppel mit schwarzer Vorderhälfte über weißem Gesichtskeil, weiße Weste zwischen schwarzen Armen, flächenschwarze Beine und Stiefel und die Schaufel als ein schwarzer Strich, der in einem dünn umrissenen weißen Blatt endet.",
        ),
        "proportions": text("Height, shoulder width, shovel length and blade width as measured; the shaft keeps its true section.", "Höhe, Schulterbreite, Schaufellänge und Blattbreite wie gemessen; der Stiel behält seinen wahren Querschnitt."),
        "simplified": text("One loft per limb segment with the hand merged into the forearm and the boot into the shank's wedge; vest and trousers lose their screentone because it would be three dots wide.", "Ein Loft je Gliedmaßenabschnitt, die Hand ist mit dem Unterarm verschmolzen, der Stiefel ein Keil; Weste und Hose verlieren ihre Rasterfolie, weil sie nur drei Punkte breit wäre."),
        "omitted": text("Every face detail, neck, hands, grip, bands, knee pads and all shadow planes but the helmet's.", "Jedes Gesichtsdetail, Hals, Hände, Griff, Bänder, Knieschoner und alle Schattenflächen außer der des Helms."),
    },
}
VOLUME_DECISIONS = {
    "50": {
        "essence": text("The drawing as a body: a pointed face with inset black eyes under a stepped white helmet dome with rim, peak, ridge and a black corner band, black nape cones, a boxy black shirt with white rim bands, a 20 % vest with proud white band rings and brace slabs and a 50 % corner band, 50 % trousers with black corner bands, black knee pads and pocket plates, black boots on white sole slabs, white glove fists with thumbs, and a shovel of a white shaft, black D-grip and socket and a white blade plate with a black plane.", "Die Zeichnung als Körper: spitzes Gesicht mit eingesetzten schwarzen Augen unter gestufter weißer Helmkuppel mit Rand, Schirm, Grat und schwarzem Eckband, schwarze Nackenkegel, kantiges schwarzes Hemd mit weißen Saumbändern, Weste in 20 % mit vorstehenden weißen Bandringen und Trägerplatten und 50-%-Eckband, Hose in 50 % mit schwarzen Eckbändern, schwarze Knieschoner und Taschenplatten, schwarze Stiefel auf weißen Sohlenplatten, weiße Handschuhfäuste mit Daumen und eine Schaufel aus weißem Stiel, schwarzem D-Griff und Tülle und weißer Blattplatte mit schwarzer Fläche."),
        "proportions": text("All measures as drawn; shadow and rim bands stand 2 to 6 mm proud, the reflective bands 4 mm.", "Alle Maße wie gezeichnet; Schatten- und Saumbänder stehen 2 bis 6 mm vor, die Reflexbänder 4 mm."),
        "simplified": text("One loft per segment overlapping at the joints; shaft and grip are round lofts; spikes and folds are cones.", "Ein Loft je Segment, an den Gelenken überlappend; Stiel und Griff sind runde Lofts; Stacheln und Falten sind Kegel."),
        "omitted": text("Fingers, laces, zip teeth, buttons and the helmet harness.", "Finger, Schnürsenkel, Reißverschlusszähne, Knöpfe und die Helmbänderung."),
    },
    "100": {
        "essence": text("The 1:100 drawing as a body: helmet dome with rim, peak and a black corner band, wedge eyes with a glint, black shirt with a white rim band, 20 % vest with two white band rings and a 50 % corner band, 50 % trousers with black corner bands and knee pads, black boots on white soles, white glove fists, and the shovel with white shaft, black grip and a white blade with a black plane.", "Die Zeichnung 1:100 als Körper: Helmkuppel mit Rand, Schirm und schwarzem Eckband, Keilaugen mit Glanzpunkt, schwarzes Hemd mit weißem Saumband, Weste in 20 % mit zwei weißen Bandringen und 50-%-Eckband, Hose in 50 % mit schwarzen Eckbändern und Knieschonern, schwarze Stiefel auf weißen Sohlen, weiße Handschuhfäuste und die Schaufel mit weißem Stiel, schwarzem Griff und weißem Blatt mit schwarzer Fläche."),
        "proportions": text("All measures as drawn; bands stand 3 to 8 mm proud.", "Alle Maße wie gezeichnet; Bänder stehen 3 bis 8 mm vor."),
        "simplified": text("Two sections per limb loft, three for helmet and face.", "Zwei Schnitte je Gliedmaßen-Loft, drei für Helm und Gesicht."),
        "omitted": text("Mouth, brows, ears, ridge, braces, zip, pockets and cuffs.", "Mund, Brauen, Ohren, Grat, Träger, Reißverschluss, Taschen und Stulpen."),
    },
    "200": {
        "essence": text("The 1:200 drawing as a body: helmet dome with a black corner band, one black band across the face, black shirt, 20 % vest loft, 50 % trousers, black wedge boots, white wedge hands, and the shovel as a black shaft at true section with a black grip bar and a white blade with a black plane.", "Die Zeichnung 1:200 als Körper: Helmkuppel mit schwarzem Eckband, ein schwarzes Band quer über das Gesicht, schwarzes Hemd, Westen-Loft in 20 %, Hose in 50 %, schwarze Keilstiefel, weiße Keilhände und die Schaufel als schwarzer Stiel in wahrem Querschnitt mit schwarzem Griffsteg und weißem Blatt mit schwarzer Fläche."),
        "proportions": text("All measures as drawn; the helmet band stands 8 mm proud so it survives the ink hull.", "Alle Maße wie gezeichnet; das Helmband steht 8 mm vor, damit es die Tuschehülle übersteht."),
        "simplified": text("Two sections per loft, three for helmet, face and vest.", "Zwei Schnitte je Loft, drei für Helm, Gesicht und Weste."),
        "omitted": text("Nose, glints, peak, bands, knee pads, soles and rims.", "Nase, Glanzpunkte, Schirm, Bänder, Knieschoner, Sohlen und Säume."),
    },
    "500": {
        "essence": text("The sign as a body of nineteen solids: white helmet dome with a black front band over a white face loft, white vest, black shirt sleeves, legs and boots, and a shovel of a black shaft and a white blade plate; the ink hull is the shadow.", "Das Zeichen als Körper aus neunzehn Körpern: weiße Helmkuppel mit schwarzem Vorderband über weißem Gesichts-Loft, weiße Weste, Hemdärmel, Beine und Stiefel schwarz und eine Schaufel aus schwarzem Stiel und weißer Blattplatte; die Tuschehülle ist der Schatten."),
        "proportions": text("All measures as drawn; the shaft keeps its true section.", "Alle Maße wie gezeichnet; der Stiel behält seinen wahren Querschnitt."),
        "simplified": text("Two sections per loft, three for vest and face.", "Zwei Schnitte je Loft, drei für Weste und Gesicht."),
        "omitted": text("Eyes, neck, hands, grip, bands and knee pads.", "Augen, Hals, Hände, Griff, Bänder und Knieschoner."),
    },
}


def band(sections, a=0.6, k=0.38):
    return shade(sections, a, k)


def rim(sections):
    return shade(sections, -0.84, 0.14)


def shovel(k, scale):
    fine, mid = scale == "50", scale in ("50", "100")
    zs = (5.8, 7.0, 1.25)
    k.mat("ash-wood")
    k.limb("shaft", "shovel", "white" if mid else "black", [(0.1, 0, 0, 0.019, 0.019), (0.88, 0, 0, 0.019, 0.019)], e=2, z=zs, turn=False, role="body" if mid else "detail")
    if fine:
        k.limb("shaft-shade", "shovel", "black", [(0.14, 0.011, -0.011, 0.007, 0.007), (0.86, 0.011, -0.011, 0.007, 0.007)], e=6, z=(5.82, 7.02, None), role="texture")
    k.mat("pp-grip")
    if scale != "500":
        k.limb("grip-bar", "shovel", "black", [(0.0, -0.062, 0, 0.017, 0.017), (0.0, 0.062, 0, 0.017, 0.017)], e=2, z=tuple(v - 0.02 for v in zs), turn=False)
    if fine:
        k.limb("grip-leg-a", "shovel", "black", [(0.004, -0.05, 0, 0.011, 0.011), (0.11, -0.01, 0, 0.011, 0.011)], e=2, z=tuple(v - 0.03 for v in zs), turn=False, role="detail")
        k.limb("grip-leg-b", "shovel", "black", [(0.004, 0.05, 0, 0.011, 0.011), (0.11, 0.01, 0, 0.011, 0.011)], e=2, z=tuple(v - 0.03 for v in zs), turn=False, role="detail")
        k.limb("grip-socket", "shovel", "black", [(0.09, 0, 0, 0.022, 0.022), (0.15, 0, 0, 0.021, 0.021)], e=2, z=tuple(v + 0.01 for v in zs), turn=False)
    elif scale != "500":
        k.limb("grip-stem", "shovel", "black", [(0.0, 0, 0, 0.022, 0.022), (0.14, 0, 0, 0.021, 0.021)], e=2, z=tuple(v + 0.01 for v in zs), turn=False)
    k.mat("blade-steel")
    if mid:
        k.limb("blade-socket", "shovel", "black", [(0.86, 0, 0, 0.022, 0.022), (0.965, 0, 0, 0.026, 0.024)], e=2, z=tuple(v + 0.01 for v in zs), turn=False)
    blade = [(0.945, 0, 0, 0.1, 0.006), (0.975, 0, 0, 0.118, 0.006), (1.1, 0, 0, 0.118, 0.006), (1.17, 0, 0, 0.07, 0.006), (1.21, 0, 0, 0.012, 0.005)] if mid else [(0.9, 0, 0, 0.1, 0.012), (1.1, 0, 0, 0.118, 0.012), (1.21, 0, 0, 0.016, 0.01)]
    k.limb("blade", "shovel", "white", blade, e=8, z=(5.7, 6.9, 0.6), role="body" if mid else "detail")
    if scale != "500":
        k.limb("blade-shade", "shovel", "black", [(0.955, 0.062, 0.002, 0.04, 0.006), (1.1, 0.07, 0.002, 0.046, 0.006), (1.2, 0.012, 0.002, 0.008, 0.005)] if mid else [(0.905, 0.06, 0.004, 0.04, 0.012), (1.1, 0.068, 0.004, 0.048, 0.012), (1.2, 0.014, 0.004, 0.008, 0.01)], e=8, z=(5.72, 6.92, 0.62), role="texture")


def body(k, scale):
    fine, mid = scale == "50", scale in ("50", "100")
    sign = scale == "500"
    two = lambda sections: sections if fine else [sections[0], sections[-1]]
    skin = "body" if mid else "detail"
    cloth = "black" if sign else "tone-dark"
    for sfx, s, ze in (("l", 1, 1.0), ("r", -1, 3.0)):
        near = s < 0
        z = 0.094 * s
        k.mat("cotton-clothing")
        thigh = two([(0, 0.97, z, 0.108, 0.09), (0.004, 0.75, z, 0.09, 0.082), (0.002, 0.5, z, 0.07, 0.066)])
        shank = two([(0.002, 0.54, z, 0.072, 0.064), (0, 0.33, z, 0.066, 0.058), (0, 0.1, z, 0.052, 0.05)])
        if sign:
            k.loft(f"thigh-{sfx}", f"thigh-{sfx}", cloth, "y", thigh, z=(ze, 1.0, 0.7))
            k.loft(f"shank-{sfx}", f"shank-{sfx}", cloth, "y", shank, z=(ze + 0.01, 1.01, 0.69))
        else:
            k.loft(f"thigh-{sfx}", f"thigh-{sfx}", cloth if near else "black", "y", thigh, z=(ze, None, None), region="trousers", d3=False)
            k.loft(f"shank-{sfx}", f"shank-{sfx}", cloth if near else "black", "y", shank, z=(ze + 0.01, None, None), region="trousers", d3=False)
            k.loft(f"thigh-{sfx}", f"thigh-{sfx}", cloth, "y", thigh, z=(None, 1.0, 0.7), region="trousers")
            k.loft(f"shank-{sfx}", f"shank-{sfx}", cloth, "y", shank, z=(None, 1.01, 0.69), region="trousers")
        if mid:
            k.loft(f"thigh-shade-{sfx}", f"thigh-{sfx}", "black", "y", band(thigh), e=8, z=(ze + 0.1 if near else None, 1.1, None), role="texture")
            k.loft(f"shank-shade-{sfx}", f"shank-{sfx}", "black", "y", band(shank), e=8, z=(ze + 0.11 if near else None, 1.11, None), role="texture")
            k.loft(f"knee-pad-{sfx}", f"shank-{sfx}", "black", "y", two([(0.05, 0.58, z, 0.03, 0.05), (0.064, 0.5, z, 0.03, 0.054), (0.05, 0.41, z, 0.026, 0.046)]), e=5, z=(ze + 0.14, 1.14, None))
        if fine:
            k.loft(f"cargo-pocket-{sfx}", f"thigh-{sfx}", cloth, "y", [(0.004, 0.79, z + 0.088 * s, 0.056, 0.008), (0.004, 0.625, z + 0.082 * s, 0.056, 0.008)], e=8, z=(ze + 0.12 if near else None, 1.12, None), role="detail")
            k.cone(f"pocket-flap-{sfx}", f"thigh-{sfx}", "black", (-0.05, 0.756, z + 0.097 * s), (0.058, 0.752, z + 0.097 * s), 0.004, 0.002, z=(ze + 0.13 if near else None, None, None))
            k.cone(f"hem-fold-{sfx}", f"shank-{sfx}", "black", (-0.05, 0.21, z - 0.05 * s), (0.02, 0.18, z - 0.054 * s), 0.006, z=(ze + 0.15 if near else None, None, None), d3=False)
        k.mat("leather-shoe")
        if mid:
            k.loft(f"boot-shaft-{sfx}", f"foot-{sfx}", "black", "y", [(0.0, 0.176, z, 0.05, 0.048), (0.0, 0.06, z, 0.056, 0.052)], e=3, z=(ze + 0.19, 1.19, None), region=f"boot-{sfx}")
            k.loft(f"boot-{sfx}", f"foot-{sfx}", "black", "x", two([(-0.08, 0.05, z, 0.05, 0.046), (0.0, 0.06, z, 0.06, 0.052), (0.136, 0.045, z, 0.045, 0.054)]), e=3, z=(ze + 0.2, 1.2, 0.5), region=f"boot-{sfx}")
            k.loft(f"toe-cap-{sfx}", f"toe-{sfx}", "black", "x", two([(0.12, 0.045, z, 0.045, 0.054), (0.19, 0.04, z, 0.04, 0.052), (0.218, 0.026, z, 0.026, 0.04)]), e=3, z=(ze + 0.21, 1.22, 0.51), region=f"boot-{sfx}")
            k.loft(f"sole-{sfx}", f"foot-{sfx}", "white", "x", [(-0.083, 0.012, z, 0.012, 0.05), (0.136, 0.012, z, 0.012, 0.056)], e=6, z=(ze + 0.25, 1.25, 0.49))
            k.loft(f"toe-sole-{sfx}", f"toe-{sfx}", "white", "x", [(0.12, 0.012, z, 0.012, 0.056), (0.219, 0.012, z, 0.012, 0.042)], e=6, z=(ze + 0.26, 1.26, 0.495))
        else:
            k.loft(f"boot-{sfx}", f"foot-{sfx}", "black", "x", [(-0.083, 0.07, z, 0.07, 0.05), (0.136, 0.045, z, 0.045, 0.056)], e=3, z=(ze + 0.2, 1.2, 0.5))
            k.loft(f"toe-cap-{sfx}", f"toe-{sfx}", "black", "x", [(0.12, 0.045, z, 0.045, 0.056), (0.219, 0.03, z, 0.03, 0.044)], e=3, z=(ze + 0.21, 1.22, 0.51))
        if fine:
            k.cone(f"toe-glint-{sfx}", f"toe-{sfx}", "white", (0.15, 0.07, z - 0.04 * s), (0.2, 0.05, z - 0.046 * s), 0.006, 0.002, z=(ze + 0.3 if near else None, None, None))
        z = 0.183 * s
        za = 6.0 if near else 0.5
        k.mat("cotton-clothing")
        upper = two([(-0.01, 1.485, z, 0.04, 0.04), (-0.012, 1.435, z, 0.062, 0.068), (-0.012, 1.3, z, 0.062, 0.07), (-0.01, 1.11, z, 0.05, 0.05)]) if fine else [(-0.012, 1.47, z, 0.06, 0.056), (-0.01, 1.11, z, 0.05, 0.044)]
        fore = two([(-0.01, 1.15, z, 0.052, 0.05), (-0.008, 1.06, z, 0.052, 0.048), (-0.008, 0.9, z, 0.04, 0.038)]) if not sign else [(-0.01, 1.15, z, 0.052, 0.05), (-0.008, 0.79, z, 0.042, 0.036)]
        k.loft(f"upper-arm-{sfx}", f"upper-arm-{sfx}", "black", "y", upper, z=(za, 4.6, 1.4), region=f"sleeve-{sfx}")
        k.loft(f"forearm-{sfx}", f"forearm-{sfx}", "black", "y", fore, z=(za + 0.01, 6.0, 1.2), region=f"sleeve-{sfx}")
        if mid:
            k.loft(f"upper-arm-rim-{sfx}", f"upper-arm-{sfx}", "white", "y", rim(upper[1:] if fine else upper), e=8, z=(za + 0.1 if near else None, 4.7, None), role="texture")
        if fine:
            k.loft(f"forearm-rim-{sfx}", f"forearm-{sfx}", "white", "y", rim(fore), e=8, z=(za + 0.11 if near else None, 6.1, None), role="texture")
            k.cone(f"elbow-fold-{sfx}", f"forearm-{sfx}", "white", (-0.05, 1.146, z - 0.05 * s), (0.03, 1.11, z - 0.051 * s), 0.006, z=(za + 0.15 if near else None, None, None))
        k.mat("glove")
        zh = (za + 0.3, 7.2, 1.3)
        if fine:
            k.loft(f"glove-cuff-{sfx}", f"forearm-{sfx}", "white", "y", [(-0.01, 0.932, z, 0.044, 0.042), (-0.01, 0.85, z, 0.04, 0.04)], z=(za + 0.2, 6.15, 1.25))
            k.loft(f"cuff-line-{sfx}", f"forearm-{sfx}", "black", "y", [(-0.01, 0.868, z, 0.042, 0.042), (-0.01, 0.856, z, 0.042, 0.042)], z=(za + 0.22, 6.17, None), role="texture")
        if not sign:
            k.loft(f"fist-{sfx}", f"hand-{sfx}", "white", "y", two([(-0.01, 0.875, z, 0.03, 0.024), (-0.006, 0.82, z, 0.046, 0.027), (-0.006, 0.772, z, 0.042, 0.024)]) if mid else [(-0.01, 0.93, z, 0.04, 0.036), (-0.006, 0.772, z, 0.044, 0.028)], e=4, z=zh, role=skin)
        if mid:
            k.cone(f"thumb-{sfx}", f"hand-{sfx}", "white", (0.012, 0.862, z - 0.006 * s), (0.05, 0.792, z - 0.012 * s), 0.015, 0.01, z=tuple(v + 0.03 for v in zh), role="detail")
    k.mat("cotton-clothing")
    if not sign:
        k.loft("seat", "pelvis", cloth, "y", [(-0.008, 0.83, 0, 0.132, 0.187), (-0.008, 1.03, 0, 0.13, 0.186)], e=4, z=(3.6, 0.9, None), region="trousers")
    k.mat("hi-vis-polyester")
    vest_ink = "white" if sign else "tone-light"
    if mid:
        hem = [(-0.005, 0.92, 0, 0.14, 0.193), (-0.005, 1.06, 0, 0.14, 0.19)]
        vest = two([(-0.006, 1.02, 0, 0.142, 0.188), (-0.004, 1.3, 0, 0.142, 0.186), (-0.006, 1.47, 0, 0.13, 0.18)])
        k.loft("vest-hem", "pelvis", vest_ink, "y", hem, e=4, z=(4.0, 4.0, 1.9), region="vest")
        k.loft("vest", "torso", vest_ink, "y", vest, e=4, z=(4.01, 4.01, 1.95), region="vest")
        k.loft("vest-hem-shade", "pelvis", "tone-dark", "y", band(hem), e=8, z=(4.05, 4.05, None), role="texture")
        k.loft("vest-shade", "torso", "tone-dark", "y", band(vest), e=8, z=(4.06, 4.06, None), role="texture")
        k.mat("retroreflective")
        k.loft("vest-band-low", "torso", "white", "y", [(-0.005, 1.045, 0, 0.146, 0.192), (-0.005, 1.092, 0, 0.146, 0.192)], e=4, z=(4.1, 4.1, None), role="detail")
        k.loft("vest-band-high", "torso", "white", "y", [(-0.004, 1.172, 0, 0.146, 0.19), (-0.004, 1.22, 0, 0.146, 0.19)], e=4, z=(4.11, 4.11, None), role="detail")
        if fine:
            for sfx, s in (("l", 1), ("r", -1)):
                k.loft(f"vest-brace-{sfx}", "torso", "white", "y", [(-0.004, 1.22, 0.103 * s, 0.146, 0.025), (-0.006, 1.474, 0.103 * s, 0.134, 0.025)], e=6, z=(None, 4.12, 1.97), role="detail")
            k.mat("hi-vis-polyester")
            k.loft("vest-zip", "torso", "black", "y", [(0.137, 1.03, 0, 0.005, 0.006), (0.133, 1.42, 0, 0.005, 0.006)], e=6, z=(None, 4.3, None), role="texture")
    else:
        vest = [(-0.005, 0.92 if not sign else 0.86, 0, 0.14, 0.193), (-0.004, 1.3, 0, 0.142, 0.188), (-0.006, 1.47, 0, 0.13, 0.18)]
        k.loft("vest", "torso", vest_ink, "y", vest, e=4, z=(4.01, 4.01, 1.95))
    k.mat("cotton-clothing")
    k.loft("yoke", "torso", "black", "y", [(-0.006, 1.44, 0, 0.128, 0.196), (-0.004, 1.5, 0, 0.11, 0.17), (-0.01, 1.535, 0, 0.06, 0.085)], e=4, z=(3.95, 3.95, 2.0), region="shirt")
    if mid:
        k.loft("yoke-rim", "torso", "white", "y", [(-0.122, 1.44, -0.17, 0.012, 0.014), (-0.104, 1.5, -0.146, 0.012, 0.014)], e=8, z=(3.97, None, None), role="texture")
    k.mat("skin")
    if not sign:
        k.loft("neck", "neck", "white", "y", [(-0.03, 1.5, 0, 0.05, 0.048), (-0.012, 1.63, 0, 0.048, 0.046)], e=2.5, z=(3.8, 3.8, None), region="face-skin", role=skin)


def helmet(k, scale):
    fine, mid = scale == "50", scale in ("50", "100")
    role = "body" if mid else "detail"
    k.mat("hdpe-shell")
    shell = [(-0.005, HY + 0.044, 0, 0.128, 0.109), (-0.005, HY + 0.1, 0, 0.118, 0.102), (-0.004, HY + 0.15, 0, 0.08, 0.07), (-0.004, HY + 0.172, 0, 0.03, 0.026)]
    k.loft("helmet", "head", "white", "y", shell if mid else [shell[0], shell[1], (-0.004, HY + 0.172, 0, 0.05, 0.044)], e=2.5, z=(5.5, 5.5, 3.5), role=role)
    k.loft("helmet-shade", "head", "black", "y", [(0.068, HY + 0.05, 0.06, 0.05, 0.044), (0.062, HY + 0.1, 0.056, 0.046, 0.042), (0.036, HY + 0.15, 0.032, 0.034, 0.03)] if scale != "500" else [(0.066, HY + 0.044, 0.05, 0.056, 0.056), (0.03, HY + 0.172, 0.02, 0.026, 0.026)], e=8, z=(5.6, 5.6, None), role="texture")
    k.pl("helmet-shade", "head", P([(0.123, 0.0), (0.104, -0.066), (0.04, -0.106), (-0.03, -0.106), (0.02, -0.078), (0.074, -0.034)]), "black", role="texture", z=3.6)
    if mid:
        k.loft("helmet-rim", "head", "white", "y", [(-0.005, HY + 0.03, 0, 0.134, 0.114), (-0.005, HY + 0.052, 0, 0.134, 0.114)], e=2.5, z=(5.52, 5.52, 3.45), role="detail")
        k.loft("helmet-peak", "head", "white", "x", [(0.09, HY + 0.036, 0, 0.01, 0.098), (0.15, HY + 0.034, 0, 0.008, 0.085), (0.186, HY + 0.03, 0, 0.006, 0.05)], e=4, z=(5.54, 5.54, 3.4), role="detail")
    if fine:
        k.loft("helmet-ridge", "head", "white", "x", [(-0.118, HY + 0.138, 0, 0.022, 0.017), (-0.004, HY + 0.172, 0, 0.012, 0.017), (0.1, HY + 0.14, 0, 0.022, 0.017)], e=4, z=(None, 5.56, 3.55), role="detail")
        k.el("helmet-ridge", "head", K([(-0.11, HY + 0.13), (-0.02, HY + 0.162), (0.09, HY + 0.136)], 0.008, peak=0.5), "black", role="texture", z=5.7)


def head50(k):
    e, f = (lambda pts: at(pts, HX, HY)), (lambda pts: at(pts, 0, HY))
    k.el("face", "head", G(e([(0.075, -0.115), (0.0, -0.09), (-0.03, -0.05), (-0.085, 0.0, "s"), (-0.07, 0.06), (0.1, 0.06), (0.105, 0.028), (0.128, -0.012), (0.108, -0.022), (0.111, -0.04), (0.103, -0.05), (0.107, -0.064), (0.1, -0.095, "s")])), "white", z=5, region="face-skin")
    k.el("stubble", "head", P(e([(0.016, -0.086), (0.072, -0.108), (0.098, -0.086), (0.094, -0.066), (0.06, -0.064), (0.02, -0.05)])), "tone-light", role="texture", z=5.1)
    k.el("mouth", "head", K(e([(0.08, -0.062), (0.096, -0.064), (0.106, -0.058)]), 0.005, peak=0.7), "black", role="texture", z=5.2)
    k.el("lash", "head", K(e([(0.058, 0.02), (0.084, 0.024), (0.108, 0.01)]), 0.011, peak=0.45), "black", role="texture", z=5.2)
    k.el("iris", "head", E(HX + 0.09, HY + 0.002, 0.01, 0.014), "black", role="texture", z=5.2)
    k.el("eye-glint", "head", E(HX + 0.087, HY + 0.007, 0.004, 0.0045), "white", role="texture", z=5.3)
    k.el("brow", "head", K(e([(0.058, 0.044), (0.09, 0.042), (0.113, 0.026)]), 0.011, peak=0.4), "black", role="texture", z=5.2)
    k.el("ear", "head", G(e([(-0.014, 0.022), (0.004, 0.032, "s"), (0.013, 0.008, "s"), (0.003, -0.026), (-0.012, -0.016)])), "white", role="detail", z=5.35)
    k.el("hair-nape", "head", P(e([(-0.09, 0.05), (-0.094, -0.01), (-0.07, 0.0), (-0.074, -0.05), (-0.046, -0.024), (-0.036, -0.06), (-0.02, -0.006), (-0.024, 0.036), (0.0, 0.044), (0.014, 0.012), (0.028, 0.05)])), "black", z=5.3, region="hair")
    k.fr("face", "head", G(f([(0, -0.118), (0.054, -0.085), (0.082, -0.03, "s"), (0.086, 0.03, "s"), (0.08, 0.07), (-0.08, 0.07), (-0.086, 0.03, "s"), (-0.082, -0.03, "s"), (-0.054, -0.085)])), "white", z=5, region="face-skin")
    k.fr("stubble", "head", P(f([(-0.052, -0.084), (0, -0.116), (0.052, -0.084), (0.044, -0.058), (0.022, -0.082), (-0.022, -0.082), (-0.044, -0.058)])), "tone-light", role="texture", z=5.1)
    k.fr("nose", "head", P(f([(0.0, -0.02), (0.011, -0.042), (-0.002, -0.038)])), "black", role="texture", z=5.2)
    k.fr("mouth", "head", K(f([(-0.024, -0.07), (0, -0.073), (0.024, -0.068)]), 0.005, peak=0.5), "black", role="texture", z=5.2)
    for sfx, s in (("l", 1), ("r", -1)):
        k.fr(f"ear-{sfx}", "head", G(f([(s * 0.084, 0.024), (s * 0.102, 0.03, "s"), (s * 0.106, -0.004, "s"), (s * 0.088, -0.03)])), "white", role="detail", z=4.95)
        k.fr(f"lash-{sfx}", "head", K(f([(s * 0.072, 0.018), (s * 0.044, 0.024), (s * 0.016, 0.01)]), 0.011, peak=0.5), "black", role="texture", z=5.2)
        k.fr(f"iris-{sfx}", "head", E(s * 0.042, HY + 0.002, 0.012, 0.015), "black", role="texture", z=5.2)
        k.fr(f"eye-glint-{sfx}", "head", E(s * 0.042 - 0.004, HY + 0.007, 0.0045, 0.005), "white", role="texture", z=5.3)
        k.fr(f"brow-{sfx}", "head", K(f([(s * 0.078, 0.044), (s * 0.044, 0.046), (s * 0.014, 0.026)]), 0.011, peak=0.5), "black", role="texture", z=5.2)
        k.fr(f"sideburn-{sfx}", "head", P(f([(s * 0.084, 0.056), (s * 0.09, -0.03), (s * 0.07, 0.01)])), "black", z=5.3, region="hair")
    k.mat("skin")
    k.loft("face", "head", "white", "y", [(HX + 0.068, HY - 0.112, 0, 0.02, 0.016), (HX + 0.05, HY - 0.085, 0, 0.05, 0.052), (HX + 0.014, HY - 0.03, 0, 0.094, 0.082), (HX + 0.006, HY + 0.03, 0, 0.094, 0.086), (HX + 0.004, HY + 0.07, 0, 0.08, 0.078)], e=2.3, z=None)
    k.cap("nose", "head", "white", (HX + 0.098, HY - 0.008, 0), (HX + 0.128, HY - 0.012, 0), 0.012, 0, role="detail")
    k.ball("mouth", "head", "black", (HX + 0.096, HY - 0.07, 0), (0.007, 0.003, 0.024), role="texture")
    k.ball("stubble", "head", "tone-light", (HX + 0.058, HY - 0.086, 0), (0.046, 0.024, 0.056), role="texture")
    for sfx, s in (("l", 1), ("r", -1)):
        k.ball(f"ear-{sfx}", "head", "white", (HX - 0.002, HY, 0.088 * s), (0.015, 0.03, 0.01), role="detail")
        k.ball(f"iris-{sfx}", "head", "black", (HX + 0.096, HY + 0.003, 0.042 * s), (0.008, 0.015, 0.012), rot=[("y", -22 * s)], role="detail")
        k.ball(f"eye-glint-{sfx}", "head", "white", (HX + 0.1025, HY + 0.008, 0.042 * s - 0.004), (0.004, 0.005, 0.0045), role="texture")
        k.ball(f"lash-{sfx}", "head", "black", (HX + 0.096, HY + 0.019, 0.044 * s), (0.011, 0.006, 0.03), rot=[("y", -22 * s), ("x", 12 * s)], role="texture")
        k.cap(f"brow-{sfx}", "head", "black", (HX + 0.106, HY + 0.028, 0.014 * s), (HX + 0.09, HY + 0.046, 0.078 * s), 0.006, 0.003, role="texture")
    k.mat("hair")
    k.ball("hair-nape", "head", "black", (HX - 0.05, HY + 0.01, 0), (0.046, 0.05, 0.082))
    for i, tip in enumerate([(-0.094, -0.012, 0.03), (-0.076, -0.05, -0.02), (-0.04, -0.06, 0.07), (-0.04, -0.06, -0.07), (0.014, 0.012, 0.09), (0.014, 0.012, -0.09)]):
        k.cap(f"hair-spike-{i + 1}", "head", "black", (HX - 0.04, HY + 0.02, tip[2] * 0.8), (HX + tip[0], HY + tip[1], tip[2]), 0.022, 0)


def head_small(k, scale):
    e, f = (lambda pts: at(pts, HX, HY)), (lambda pts: at(pts, 0, HY))
    mid = scale == "100"
    role = "body" if mid else "detail"
    if scale == "500":
        k.el("face", "head", P(e([(0.075, -0.115), (-0.03, -0.08), (-0.06, 0.05), (0.1, 0.05), (0.128, -0.012)])), "white", z=5, role="detail")
        k.fr("face", "head", P(f([(0, -0.118), (0.07, -0.06), (0.086, 0.05), (-0.086, 0.05), (-0.07, -0.06)])), "white", z=5, role="detail")
        k.mat("skin")
        k.loft("face", "head", "white", "y", [(HX + 0.06, HY - 0.11, 0, 0.03, 0.03), (HX + 0.016, HY - 0.03, 0, 0.1, 0.086), (HX + 0.004, HY + 0.05, 0, 0.09, 0.08)], e=2.5, z=None)
        return
    k.el("face", "head", P(e([(0.075, -0.115), (0.0, -0.09), (-0.03, -0.05), (-0.085, 0.0), (-0.07, 0.06), (0.1, 0.06), (0.106, 0.026), (0.128, -0.012), (0.108, -0.026), (0.104, -0.07)])), "white", z=5, region="face-skin", role=role)
    k.fr("face", "head", P(f([(0, -0.118), (0.056, -0.084), (0.084, -0.03), (0.086, 0.06), (-0.086, 0.06), (-0.084, -0.03), (-0.056, -0.084)])), "white", z=5, region="face-skin", role=role)
    if mid:
        k.el("eye", "head", P(e([(0.054, 0.036), (0.112, 0.022), (0.1, -0.012), (0.076, -0.01)])), "black", role="texture", z=5.2)
        k.el("eye-glint", "head", E(HX + 0.086, HY + 0.01, 0.006, 0.006), "white", role="texture", z=5.3)
        k.el("hair-nape", "head", P(e([(-0.09, 0.05), (-0.094, -0.01), (-0.07, 0.0), (-0.072, -0.056), (-0.03, -0.02), (0.0, 0.04), (0.028, 0.05)])), "black", z=5.3, region="hair")
        k.fr("nose", "head", P(f([(0.0, -0.018), (0.012, -0.044), (-0.003, -0.038)])), "black", role="texture", z=5.2)
        for sfx, s in (("l", 1), ("r", -1)):
            k.fr(f"eye-{sfx}", "head", P(f([(s * 0.078, 0.036), (s * 0.014, 0.02), (s * 0.026, -0.014), (s * 0.058, -0.012)])), "black", role="texture", z=5.2)
            k.fr(f"eye-glint-{sfx}", "head", E(s * 0.042 - 0.006, HY + 0.012, 0.006, 0.006), "white", role="texture", z=5.3)
    else:
        k.el("eye", "head", P(e([(0.05, 0.03), (0.112, 0.03), (0.114, -0.004), (0.06, -0.004)])), "black", role="texture", z=5.2)
        k.fr("eye", "head", P(f([(-0.076, 0.03), (0.076, 0.03), (0.072, -0.006), (0.02, -0.006), (0, 0.01), (-0.02, -0.006), (-0.072, -0.006)])), "black", role="texture", z=5.2)
    k.mat("skin")
    k.loft("face", "head", "white", "y", [(HX + 0.068, HY - 0.112, 0, 0.02, 0.016), (HX + 0.014, HY - 0.03, 0, 0.094, 0.082), (HX + 0.004, HY + 0.07, 0, 0.08, 0.078)], e=2.3, z=None)
    if mid:
        k.cap("nose", "head", "white", (HX + 0.096, HY - 0.006, 0), (HX + 0.128, HY - 0.012, 0), 0.015, 0, role="detail")
        for sfx, s in (("l", 1), ("r", -1)):
            k.ball(f"eye-{sfx}", "head", "black", (HX + 0.094, HY + 0.012, 0.044 * s), (0.009, 0.022, 0.032), rot=[("y", -22 * s), ("x", 12 * s)], role="detail")
            k.ball(f"eye-glint-{sfx}", "head", "white", (HX + 0.102, HY + 0.013, 0.042 * s - 0.006), (0.005, 0.006, 0.006), role="texture")
        k.mat("hair")
        k.ball("hair-nape", "head", "black", (HX - 0.05, HY + 0.01, 0), (0.046, 0.05, 0.082))
        k.cap("hair-spike-1", "head", "black", (HX - 0.04, HY + 0.02, 0), (HX - 0.074, HY - 0.056, 0), 0.03, 0)
    else:
        k.box("eye", "head", "black", (HX + 0.092, HY + 0.012, 0), (0.03, 0.036, 0.15), role="texture")


def figure(k, scale):
    body(k, scale)
    if scale == "50":
        head50(k)
    else:
        head_small(k, scale)
    helmet(k, scale)
    shovel(k, scale)


draw = lambda a, scale: figure(Kit(SLUG, a, None), scale)
model = lambda m, scale: figure(Kit(SLUG, None, m), scale)
