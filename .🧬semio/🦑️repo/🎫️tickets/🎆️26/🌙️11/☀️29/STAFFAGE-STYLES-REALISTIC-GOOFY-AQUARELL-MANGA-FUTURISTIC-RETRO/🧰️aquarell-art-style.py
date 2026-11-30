"""🎨 The aquarell style document: palette, pens, hatches and paint."""

def swatch(en, de, light, dark):
    return {"title": text(en, de), "light": light, "dark": dark, "treated": True}

style = {
    "$schema": "../../../🧬️schema/🎭️style/🔣️.json",
    "version": "semio.staffage-style/v1",
    "style": {
        "id": "aquarell",
        "title": text("Aquarell", "Aquarell"),
        "summary": text(
            "Wet watercolour on cold-press paper: a sparse, broken graphite underdrawing, a pale first wash inside the pencil and a stronger second wash laid loosely on the shadow side, pooled darker edges and bare paper left as the light. Soft, slightly wobbling silhouettes; foliage is a cloud of washes.",
            "Nasses Aquarell auf kaltgepresstem Papier: sparsame, unterbrochene Graphit-Vorzeichnung, eine helle erste Lavierung innerhalb des Bleistifts und eine kräftigere zweite, locker auf die Schattenseite gesetzt, dunkel zusammengelaufene Ränder und freigelassenes Papier als Licht. Weiche, leicht schwankende Umrisse; Laub ist eine Wolke aus Lavierungen.",
        ),
        "rendition": "file",
        "envelope": {"tolerance": 0.08},
        "pens": {"50": {"body": 0.2, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.13}},
        "hatches": [
            {"id": "granulation", "title": text("Granulating pigment speckle", "Granulierende Pigmentsprenkel"), "pattern": "stipple", "angleDeg": 0, "spacingMm": 0.7, "penMm": 0.1},
            {"id": "graphite-shade", "title": text("Graphite shading strokes", "Graphit-Schattenstriche"), "pattern": "lines", "angleDeg": 55, "spacingMm": 0.8, "penMm": 0.1},
        ],
        "swatches": {
            "paper": swatch("Bare paper (reserved light)", "Freigelassenes Papier (Licht)", "#f7f3e8", "#d6cfbf"),
            "graphite": swatch("Graphite", "Graphit", "#7a756d", "#aaa498"),
            "shadow-blue": swatch("Ultramarine shadow (cast shadows and the coolest glaze)", "Ultramarin-Schatten (Schlagschatten und kühlste Lasur)", "#b3c0e0", "#2c3760"),
            "ultramarine": swatch("Ultramarine", "Ultramarin", "#3f5aa6", "#4a63b0"),
            "ultramarine-pale": swatch("Ultramarine, first wash", "Ultramarin, erste Lavierung", "#b3c0e0", "#93a5d8"),
            "burnt-sienna": swatch("Burnt sienna", "Gebrannte Siena", "#a5532b", "#a85a34"),
            "burnt-sienna-pale": swatch("Burnt sienna, first wash", "Gebrannte Siena, erste Lavierung", "#e3b99c", "#d9a685"),
            "sap-green": swatch("Sap green", "Saftgrün", "#5f8233", "#5c7d33"),
            "sap-green-pale": swatch("Sap green, first wash", "Saftgrün, erste Lavierung", "#bccf93", "#a9c07a"),
            "yellow-ochre": swatch("Yellow ochre", "Gelber Ocker", "#c7973a", "#b98c34"),
            "yellow-ochre-pale": swatch("Yellow ochre, first wash", "Gelber Ocker, erste Lavierung", "#edddaa", "#e0cc8e"),
            "alizarin": swatch("Alizarin crimson", "Alizarin-Karmesin", "#a8323f", "#a03744"),
            "alizarin-pale": swatch("Alizarin crimson, first wash", "Alizarin-Karmesin, erste Lavierung", "#e6abad", "#d99096"),
            "neutral-tint": swatch("Neutral tint (ultramarine with burnt sienna)", "Neutraltinte (Ultramarin mit gebrannter Siena)", "#5d5a66", "#6a6775"),
            "neutral-tint-pale": swatch("Neutral tint, first wash", "Neutraltinte, erste Lavierung", "#c9c7ce", "#b5b2bd"),
            "sepia": swatch("Sepia (deepest mix)", "Sepia (tiefste Mischung)", "#3d3431", "#5a4e49"),
        },
        "ink": {"light": "#7a756d", "dark": "#aaa498"},
        "paper": {"light": "#f7f3e8", "dark": "#24211d"},
        "paint": {
            "fill": {"kind": "wash", "layers": 4, "opacity": 0.24, "offsetMm": 0.28, "edgeDarken": 0.35},
            "outline": {"factor": 0.8, "cap": "round", "join": "round", "texture": "pencil", "roles": ["body", "detail"], "lineRoles": ["body", "detail"]},
            "light": {"azimuthDeg": 135},
        },
    },
}
folder = os.path.join(CATALOG, "🎭️styles", "aquarell")
os.makedirs(folder, exist_ok=True)
open(os.path.join(folder, "🔣️.json"), "w").write(json.dumps(style, ensure_ascii=False, indent=2) + "\n")
print("style: aquarell")
