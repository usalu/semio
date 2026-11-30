"""🎭️ The manga style document: pens, hatches, the closed four-ink palette and the screentone paint."""

STYLE = {
    "id": "manga",
    "title": text("Manga", "Manga"),
    "summary": text(
        "Black-and-white Japanese comic ink: crisp silhouettes in a firm G-pen contour with thin inner lines, tapered pen strokes drawn as filled shapes, pure spot blacks on every shadow plane, two screentone densities and white paper; people have large eyes, a simplified nose and spiky hair masses, cloth folds are a few sharp lines, objects are simplified to hard light and shadow planes.",
        "Schwarz-weiße japanische Comictusche: klare Silhouetten in fester G-Feder-Kontur mit dünnen Binnenlinien, an- und abschwellende Federstriche als gefüllte Formen, reines Schwarz auf jeder Schattenfläche, zwei Rasterfolien-Dichten und weißes Papier; Menschen haben große Augen, eine vereinfachte Nase und stachelige Haarmassen, Stofffalten sind wenige scharfe Linien, Gegenstände sind auf harte Licht- und Schattenflächen vereinfacht.",
    ),
    "rendition": "file",
    "envelope": {"tolerance": 0.05},
    "pens": {"50": {"body": 0.2, "detail": 0.09, "texture": 0.04, "glazing": 0.09, "ground": 0.2}},
    "hatches": [
        {"id": "kake", "title": text("Kake: parallel pen hatching", "Kake: parallele Federschraffur"), "pattern": "lines", "angleDeg": 55, "spacingMm": 0.3, "penMm": 0.05},
        {"id": "kakeami", "title": text("Kakeami: crossed pen hatching", "Kakeami: gekreuzte Federschraffur"), "pattern": "cross", "angleDeg": 35, "spacingMm": 0.34, "penMm": 0.05},
    ],
    "swatches": {
        "black": {"title": text("Spot black (beta)", "Flächenschwarz (Beta)"), "light": "#0e0e0e", "dark": "#f4f2ec", "treated": True},
        "tone-dark": {"title": text("Screentone 50 %", "Rasterfolie 50 %"), "light": "#bcbcbc", "dark": "#bcbcbc", "treated": True},
        "tone-light": {"title": text("Screentone 20 %", "Rasterfolie 20 %"), "light": "#e7e7e7", "dark": "#7c7c7c", "treated": True},
        "white": {"title": text("Paper white", "Papierweiß"), "light": "#ffffff", "dark": "#0e0e0e", "treated": True},
    },
    "ink": {"light": "#0e0e0e", "dark": "#f4f2ec"},
    "paper": {"light": "#ffffff", "dark": "#0e0e0e"},
    "paint": {"fill": {"kind": "tone", "dotMm": 0.22, "spacingMm": 0.3, "angleDeg": 45}, "outline": {"factor": 1, "cap": "round", "join": "miter", "texture": "uniform", "roles": ["body", "detail", "glazing", "ground"]}, "light": {"azimuthDeg": 135}},
}
