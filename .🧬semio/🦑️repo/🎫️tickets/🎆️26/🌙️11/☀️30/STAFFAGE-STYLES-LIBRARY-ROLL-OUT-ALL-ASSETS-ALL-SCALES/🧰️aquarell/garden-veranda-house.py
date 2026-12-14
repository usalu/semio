"""🎨 Garden veranda house in aquarell: an L-shaped bungalow floating over its lawn, the bar reaching out as a bridge with a glazed loggia, a larch veranda in the inner corner and one yellow pipe."""
import sys
from h_kit import *

PALETTE = {
    "render": ("render", "paper", 0.95), "shade": ("render", "neutral-tint-pale", 0.75), "cool": ("render", "shadow-blue", 0.7),
    "stone": ("concrete", "neutral-tint-pale", 0.7), "deep": ("concrete", "neutral-tint", 0.45), "roof": ("roof-finish", "neutral-tint-pale", 0.8),
    "glass": ("glass", "ultramarine-pale", 0.75), "glint": ("glass", "ultramarine", 0.5), "plate": ("rail-glass", "ultramarine-pale", 0.9),
    "larch": ("larch", "burnt-sienna-pale", 0.75), "larch-d": ("larch", "burnt-sienna", 0.5), "pipe": ("pipe-steel", "yellow-ochre", 0.6), "pipe-l": ("pipe-steel", "yellow-ochre-pale", 0.85),
    "lawn": ("lawn", "sap-green-pale", 0.8), "lawn-d": ("lawn", "sap-green", 0.55), "soil": ("soil", "burnt-sienna-pale", 0.7), "soil-d": ("soil", "sepia", 0.3), "soil-m": ("soil", "burnt-sienna", 0.5),
    "paving": ("paving", "paper", 0.92), "steel": ("unit-steel", "neutral-tint", 0.45), "alu": ("aluminium", "neutral-tint-pale", 0.7),
}
NOTES = ("Painted by hand for the aquarell style on the rig of the garden veranda house; the realistic model was only read for the site block, the levels, the outline of bar, wing, cantilever and veranda, the openings and the course of the yellow pipe.",
         "Von Hand für den Aquarell-Stil auf dem Rig des Gartenhauses mit Veranda gemalt; das realistische Modell wurde nur für den Geländeblock, die Höhen, den Umriss von Riegel, Flügel, Auskragung und Veranda, die Öffnungen und den Verlauf des gelben Rohrs gelesen.")


def s500():
    p = House("garden-veranda-house", 500, PALETTE)
    # side elevation, from the south
    p.rect(E_, "soil", "site", "soil", -16, -2, 16, 0, ((0.05, -0.04), 0.1, (-0.12, 0.1), 0.12), 14)
    p.touch(E_, "lawn", "site", "lawn-d", [(-16, 0.0, K), (-6, 0.03), (5, -0.02), (16, 0.0, K), (16, -0.3, K), (3, -0.36), (-9, -0.28), (-16, -0.32, K)], 14.1)
    p.wash(E_, "guard", "cantilever", "render", [(4.0, 4.2, K), (4.02, 5.2, K), (6.4, 5.26), (9.0, 5.22, K), (9.0, 4.2, K)], -7.6)
    p.touch(E_, "podium", "site", "stone", [(-11.9, 0.0, K), (-10.4, 1.0, K), (-8.9, 1.02, K), (-8.9, 0.0, K)], -5)
    p.wash(E_, "house", "house", "render", [(-9.0, 0.55, K), (-9.04, 4.65, K), (-3.2, 4.72), (4.0, 4.66, K), (4.0, 0.55, K), (-2.6, 0.5)], -1.5)
    p.wash(E_, "tip", "cantilever", "render", [(4.0, 0.55, K), (4.0, 4.3, K), (6.6, 4.36), (9.0, 4.28, K), (9.05, 0.56, K), (6.3, 0.5)], -1.5)
    p.touch(E_, "plinth", "house", "deep", [(-8.5, 0.0, K), (-8.5, 0.55, K), (3.5, 0.55, K), (3.45, 0.0, K)], -1.6)
    p.rect(E_, "bar-glass", "house", "glass", -1.7, 1.0, 0.85, 3.4, (0.04, 0, -0.03, 0.03), -1.4, "glazing")
    p.rect(E_, "slide-glass", "slider", "glass", 0.85, 1.0, 3.3, 3.4, (-0.03, 0.04, 0.03, 0), -1.4, "glazing")
    p.touch(E_, "drop", "cantilever", "shade", [(4.1, 0.6, K), (8.95, 0.6, K), (8.95, 4.1, K), (7.5, 3.9), (7.3, 1.4), (4.2, 1.2, K)], -1.45)
    for i, x in enumerate((4.85, 5.85, 6.85, 7.85)):
        p.rect(E_, f"eye-{i + 1}", "cantilever", "glint", x - 0.3, 2.45 + 0.03 * (i % 2), x + 0.3, 3.05 + 0.03 * (i % 2), (0.03, 0.02, 0.03, 0.02), -1.3, "glazing")
    p.wash(E_, "deck", "site", "larch", [(-2.5, 0.0, K), (-2.52, 1.0, K), (1.0, 1.05), (4.0, 1.0, K), (5.73, 0.0, K)], 1.5)
    p.rect(E_, "wing-glass", "house", "glass", -7.5, 1.0, -4.0, 3.4, (0.05, 0.03, -0.03, 0.04), 8.01, "glazing")
    p.cast(E_, "ground-dash", "site", [(3.4, 0.0), (6.5, 0.04), (9.9, 0.0), (9.4, -0.2), (5.0, -0.22)])
    # front, from the east
    p.rect(F_, "soil", "site", "soil", -14, -2, 14, 0, ((0.04, -0.05), 0.12, (0.1, -0.1), 0.1), 16)
    p.touch(F_, "lawn", "site", "lawn-d", [(-14, 0.0, K), (-3, 0.03), (6, -0.02), (14, 0.0, K), (14, -0.3, K), (2, -0.35), (-14, -0.3, K)], 16.1)
    p.wash(F_, "wing", "house", "render", [(-8.0, 0.55, K), (-8.03, 4.65, K), (-3.0, 4.72), (1.5, 4.65, K), (1.5, 0.55, K), (-3.5, 0.5)], -2.5)
    p.touch(F_, "plinth", "house", "deep", [(-7.5, 0.0, K), (-7.5, 0.55, K), (7.5, 0.55, K), (7.5, 0.0, K)], -2.6)
    p.rect(F_, "wing-glass-s", "house", "glass", -7.1, 1.0, -4.9, 3.4, (0.03, 0.03, 0, 0.03), -2.4, "glazing")
    p.rect(F_, "wing-glass-n", "house", "glass", -3.5, 1.0, -1.3, 3.4, (0.03, 0, 0.03, 0.03), -2.4, "glazing")
    p.wash(F_, "deck", "site", "larch", [(-9.73, 0.0, K), (-8.0, 1.0, K), (-3.0, 1.05), (1.5, 1.0, K), (1.5, 0.0, K)], 5.7)
    p.wash(F_, "tip", "cantilever", "render", [(1.5, 0.55, K), (1.5, 4.3, K), (4.5, 4.36), (7.6, 4.3, K), (7.6, 5.23, K), (8.0, 5.23, K), (8.03, 0.55, K), (4.6, 0.5)], 9)
    p.rect(F_, "front-glass", "cantilever", "glass", 1.9, 1.0, 7.6, 3.7, (0.05, 0, -0.04, 0.03), 9.1, "glazing")
    p.touch(F_, "drop", "cantilever", "glint", [(5.7, 1.05, K), (7.55, 1.05, K), (7.55, 3.65, K), (6.6, 3.3), (5.9, 1.9)], 9.2)
    p.rect(F_, "guard", "cantilever", "plate", 1.9, 4.3, 7.6, 5.15, (0.04, 0, 0, 0.03), 8.8, "glazing")
    p.cast(F_, "ground-dash", "site", [(1.0, 0.0), (4.5, 0.04), (8.6, 0.0), (8.0, -0.2), (3.0, -0.22)])
    # plan
    p.rect(P_, "lawn", "site", "lawn", -16, -14, 16, 14, ((0.1, -0.12), (-0.1, 0.12), (0.12, -0.1), 0.1), 0)
    p.touch(P_, "lawn-drop", "site", "lawn-d", [(2, -13.6), (15.6, -13.6, K), (15.6, -3), (12.5, -7.5), (8, -11.5)], 0.01)
    p.touch(P_, "path", "site", "paving", [(-16, 5.0, K), (-16, 7.0, K), (-9.0, 7.05, K), (-9.0, 4.95, K)], 0.02)
    p.touch(P_, "podium", "site", "stone", [(-11.9, 5.0, K), (-11.9, 7.0, K), (-9.0, 7.0, K), (-9.0, 5.0, K)], 1.0)
    p.cast(P_, "ground-pool", "site", [(-9.0, -8.0, K), (-2.3, -8.0), (-1.2, -9.4), (1.6, -9.4), (1.9, -2.4), (6.6, -2.3), (10.4, 0.6), (10.5, 7.2), (9.0, 8.0, K), (9.0, 1.5, K), (-2.5, 1.5, K), (-2.5, -8.9), (-8.0, -9.0)])
    p.wash(P_, "deck", "site", "larch", [(-2.5, -9.73, K), (0.5, -9.73, K), (0.55, -1.5, K), (5.73, -1.5, K), (5.73, 1.5, K), (-2.5, 1.5, K)], 1.0)
    p.wash(P_, "house", "house", "render", [(-9.0, -8.0, K), (-2.5, -8.0, K), (-2.45, -3.0), (-2.5, 1.5, K), (4.0, 1.5, K), (4.0, 8.0, K), (-3.0, 8.08), (-9.0, 8.0, K), (-9.07, 0.5)], 4.65)
    p.touch(P_, "roof", "house", "roof", [(-8.4, -7.4, K), (-3.1, -7.4, K), (-3.1, 2.1, K), (3.9, 2.1, K), (3.9, 7.4, K), (-8.4, 7.4, K)], 4.66)
    p.wash(P_, "tip", "cantilever", "render", [(4.0, 1.5, K), (4.0, 8.0, K), (6.6, 8.06), (9.0, 8.0, K), (9.05, 4.6), (9.0, 1.5, K), (6.4, 1.45)], 4.3)
    p.touch(P_, "balcony", "cantilever", "roof", [(4.3, 2.0, K), (4.3, 7.5, K), (8.6, 7.5, K), (8.6, 2.0, K)], 4.31)
    p.rect(P_, "hatch", "hatch-lid", "glass", -0.05, 6.35, 4.05, 7.6, (0.03, 0.03, 0.03, 0.03), 4.87, "glazing")
    # the yellow pipe, one brush line in every view
    p.pipe("pipe", "cantilever", "pipe", [(9.15, 0.0, 0.7, 0.1), (9.15, 1.3, 1.4, 0.11), (9.15, 3.0, 1.7, 0.11), (9.15, 4.5, 1.7, 0.1), (8.9, 5.0, 1.7, 0.1), (8.4, 5.14, 1.7, 0.11), (4.7, 5.14, 1.7, 0.1), (4.15, 5.14, 1.85, 0.1), (4.0, 5.14, 2.4, 0.1), (4.0, 5.14, 5.5, 0.1), (4.0, 4.9, 6.0, 0.1), (4.0, 4.3, 6.15, 0.1)])
    # the model
    p.lump("soil", "site", "soil", (-16, 16), (-2, -0.15), (-14, 14), role="ground", ease=0.12)
    p.lump("lawn", "site", "lawn", (-16, 16), (-0.15, 0), (-14, 14), role="ground", ease=0.04)
    p.lump("plinth-wing", "house", "deep", (-8.5, -3.0), (-0.8, 0.55), (-7.5, 2.0), role="body")
    p.lump("plinth-bar", "house", "deep", (-8.5, 3.5), (-0.8, 0.55), (2.0, 7.5), role="body")
    p.lump("wing", "house", "render", (-9, -2.5), (0.55, 4.65), (-8, 1.5), role="body", ease=0.15, swell=(0.05, 0.04))
    p.lump("bar", "house", "render", (-9, 4), (0.55, 4.65), (1.5, 8), role="body", ease=0.15, swell=(0.05, 0.04))
    p.lump("tip", "cantilever", "render", (4, 9), (0.55, 4.3), (1.5, 8), role="body", ease=0.15, swell=(0.04, 0.03))
    p.lump("guard", "cantilever", "render", (4, 9), (4.3, 5.2), (7.6, 8.0), role="body", ease=0.1)
    p.lump("drop", "cantilever", "shade", (4.15, 8.9), (0.43, 0.55), (1.65, 7.85), ease=0.05)
    p.pane("front-glass", "cantilever", "glass", "e", 1.9, 7.6, 1.0, 3.7, 9.0, proud=0.1, thick=0.2)
    p.pane("guard-plate", "cantilever", "plate", "e", 1.9, 7.6, 4.3, 5.15, 8.9, thick=0.15)
    p.pane("bar-glass", "house", "glass", "s", -1.7, 0.85, 1.0, 3.4, 1.5, proud=0.1, thick=0.2)
    p.pane("slide-glass", "slider", "glass", "s", 0.85, 3.3, 1.0, 3.4, 1.5, proud=0.1, thick=0.2)
    p.pane("wing-glass", "house", "glass", "s", -7.5, -4.0, 1.0, 3.4, -8.0, proud=0.1, thick=0.2)
    p.pane("wing-glass-e", "house", "glass", "e", -7.1, -1.3, 1.0, 3.4, -2.5, proud=0.1, thick=0.2)
    p.lump("deck-bar", "site", "larch", (-2.5, 5.73), (0.3, 1.0), (-1.5, 1.5), role="body", ease=0.1)
    p.lump("deck-wing", "site", "larch", (-2.5, 0.5), (0.3, 1.0), (-9.73, -1.5), role="body", ease=0.1)
    p.lump("podium", "site", "stone", (-11.9, -9.0), (0, 1.0), (5, 7), role="body", ease=0.1)
    p.lid("hatch", "hatch-lid", "glass", (-0.05, 4.05), (6.35, 7.6), 4.65, proud=0.22, thick=0.3, solid="glazing")
    p.finish(
        {"essence": ("A pale paper blot of an L on a dark recessed foot, the bar running out over the lawn; three ultramarine touches of glass, four dots in the bridge wall, one yellow line that rises at the tip and rings the roof, a sienna touch of veranda, on a sienna block of ground with a green edge.", "Ein heller Papierfleck in L-Form auf dunklem, zurückgesetztem Fuss, der Riegel läuft über den Rasen hinaus; drei Ultramarin-Tupfer Glas, vier Punkte in der Brückenwand, eine gelbe Linie, die an der Spitze aufsteigt und das Dach umläuft, ein Siena-Tupfer Veranda, auf einem Siena-Block Boden mit grünem Rand."),
         "proportions": ("Site block 32 x 28 m, 2 m deep; house 18 m long, 4.1 m high over a 0.55 m gap, cantilever 5 m; pipe painted 0.2 m thick, window dots 0.6 m.", "Geländeblock 32 x 28 m, 2 m tief; Haus 18 m lang, 4,1 m hoch über 0,55 m Fuge, Auskragung 5 m; Rohr 0,2 m dick gemalt, Fensterpunkte 0,6 m."),
         "simplified": ("Wing and bar are one wash, veranda and its steps one touch, the loggia one pad of glass with a deep drop, all shade one touch under and beside the cantilever.", "Flügel und Riegel sind eine Lavierung, Veranda und Treppen ein Tupfer, die Loggia ein Glasfeld mit tiefem Tropfen, aller Schatten ein Tupfer unter und neben der Auskragung."),
         "omitted": ("Pencil details, mullions, posts, door, small windows of west and north, heat pump, railing plates of the south and west.", "Bleistiftdetails, Sprossen, Pfosten, Tür, kleine Fenster im Westen und Norden, Wärmepumpe, Brüstungsgläser im Süden und Westen.")},
        {"essence": ("Soft blocks: wing, bar and cantilever in paper white on two dark plinth blocks, glass pads proud of the faces, the pipe as one soft line, the shade as a body under the soffit, the ground as a soft slab with a lawn skin.", "Weiche Blöcke: Flügel, Riegel und Auskragung in Papierweiss auf zwei dunklen Sockelblöcken, Glasfelder vor den Flächen, das Rohr als weiche Linie, der Schatten als Körper unter der Untersicht, der Boden als weiche Platte mit Rasenhaut."),
         "proportions": ("As the drawing of this scale; glass pads 0.2 m thick and 0.1 m proud, shade body 0.12 m under the soffit.", "Wie die Zeichnung dieses Massstabs; Glasfelder 0,2 m dick und 0,1 m vorstehend, Schattenkörper 0,12 m unter der Untersicht."),
         "simplified": ("The loggia is closed by its glass pad at the tip; veranda and steps are two soft slabs.", "Die Loggia ist an der Spitze durch ihr Glasfeld geschlossen; Veranda und Treppen sind zwei weiche Platten."),
         "omitted": ("Tiny windows as bodies, posts, railing plates of the south and west, heat pump, paving.", "Kleinstfenster als Körper, Pfosten, Brüstungsgläser im Süden und Westen, Wärmepumpe, Belag.")},
        NOTES)

PIPE200 = [(9.15, 0.0, 0.7, 0.085), (9.15, 0.7, 1.14, 0.09), (9.15, 1.8, 1.56, 0.095), (9.15, 3.0, 1.7, 0.09), (9.15, 4.5, 1.7, 0.085), (9.05, 4.9, 1.7, 0.085), (8.7, 5.12, 1.7, 0.09), (8.3, 5.15, 1.7, 0.09), (4.7, 5.15, 1.7, 0.085), (4.2, 5.15, 1.86, 0.085), (4.0, 5.15, 2.4, 0.09), (4.0, 5.15, 5.5, 0.085), (4.0, 5.05, 5.9, 0.085), (4.0, 4.7, 6.13, 0.085), (4.0, 4.2, 6.15, 0.085)]


def s200():
    p = House("garden-veranda-house", 200, PALETTE)
    # side elevation, from the south
    p.rect(E_, "soil", "site", "soil", -16, -2, 16, 0, ((0.03, -0.03, 0.02), 0.06, (-0.08, 0.06, -0.05), 0.07), 14)
    p.touch(E_, "lawn", "site", "lawn-d", [(-16, 0.0, K), (-8, 0.02), (2, -0.01), (10, 0.02), (16, 0.0, K), (16, -0.16, K), (6, -0.2), (-5, -0.15), (-16, -0.18, K)], 14.1)
    p.touch(E_, "soil-drop", "site", "soil-d", [(10, -1.95), (16, -1.95, K), (16, -1.0), (14, -1.4), (12, -1.75)], 14.2)
    p.rect(E_, "guard", "cantilever", "render", 4.0, 4.25, 9.0, 5.23, ((0.03, -0.02), 0.02, 0, 0.02), -7.6)
    p.wash(E_, "podium", "site", "stone", [(-11.9, 0.0, K), (-10.4, 1.0, K), (-8.95, 1.01, K), (-8.95, 0.0, K)], -5)
    p.rect(E_, "bar", "house", "render", -2.6, 0.55, 4.0, 4.65, ((0.03, -0.02), 0, (0.02, -0.02), 0), -1.5)
    p.rect(E_, "tip", "cantilever", "render", 4.0, 0.55, 9.0, 4.3, ((-0.02, 0.03), 0.03, (0.03, -0.02), 0), -1.5)
    p.touch(E_, "plinth", "house", "deep", [(-8.5, 0.0, K), (-8.5, 0.55, K), (-2.0, 0.57), (3.5, 0.55, K), (3.47, 0.0, K)], -1.6)
    p.rect(E_, "bar-glass", "house", "glass", -1.7, 1.0, 0.85, 3.4, (0.02, 0, -0.02, 0.02), -1.4, "glazing")
    p.rect(E_, "slide-glass", "slider", "glass", 0.85, 1.0, 3.3, 3.4, (-0.02, 0.02, 0.02, 0), -1.4, "glazing")
    p.touch(E_, "bar-glint", "house", "glint", [(-0.6, 1.05, K), (0.8, 1.05, K), (0.8, 3.3, K), (0.3, 2.6), (-0.1, 1.6)], -1.39)
    p.line(E_, "mullion", "house", [(0.85, 1.0), (0.87, 2.2), (0.85, 3.4)], -1.38)
    p.touch(E_, "shade-tip", "cantilever", "shade", [(4.05, 0.58, K), (8.97, 0.58, K), (8.97, 4.2, K), (8.1, 4.1), (7.9, 2.2), (7.7, 1.2), (4.1, 1.05, K)], -1.45)
    p.touch(E_, "cool-soffit", "house", "cool", [(3.5, 0.0, K), (3.5, 0.55, K), (5.3, 0.55), (4.4, 0.25)], -1.44)
    for i, x in enumerate((4.85, 5.85, 6.85, 7.85)):
        p.rect(E_, f"eye-{i + 1}", "cantilever", "glint", x - 0.25, 2.5 + 0.02 * (i % 2), x + 0.25, 3.0 + 0.02 * (i % 2), (0.02, 0.01, 0.02, 0.01), -1.3, "glazing")
    p.rect(E_, "rail-plate", "cantilever", "plate", 4.7, 4.3, 8.5, 5.07, (0, 0.02, 0, 0.02), -1.69, "glazing")
    p.rect(E_, "deck", "site", "larch", -2.5, 0.55, 4.0, 1.0, ((0.02, -0.02), 0, 0.02, 0), 1.5)
    p.wash(E_, "steps-east", "site", "larch", [(4.0, 0.0, K), (4.0, 1.0, K), (5.73, 0.0, K)], 1.5)
    p.rect(E_, "wing", "house", "render", -9.0, 0.55, -2.5, 4.65, ((0.03, -0.02), 0.02, (-0.02, 0.02), 0.03), 8)
    p.rect(E_, "wing-glass", "house", "glass", -7.5, 1.0, -4.0, 3.4, (0.03, 0.02, -0.02, 0.02), 8.01, "glazing")
    p.touch(E_, "wing-glint", "house", "glint", [(-5.6, 1.05, K), (-4.05, 1.05, K), (-4.05, 3.3, K), (-4.7, 2.7), (-5.2, 1.7)], 8.02)
    p.touch(E_, "shade-wing", "house", "shade", [(-3.2, 0.58, K), (-2.52, 0.58, K), (-2.52, 4.6, K), (-3.0, 4.5), (-3.1, 2.5)], 8.02)
    p.rect(E_, "steps-south", "site", "larch", -2.5, 0.0, 0.5, 1.0, (0.02, 0.02, 0, 0.02), 9.7)
    p.line(E_, "tread", "site", [(-2.4, 0.5), (-1.0, 0.52), (0.4, 0.5)], 9.71)
    p.cast(E_, "ground-dash", "site", [(3.4, 0.0), (5.5, 0.02), (8.0, 0.0), (9.8, 0.0), (9.4, -0.1), (6.0, -0.11)])
    # front, from the east
    p.rect(F_, "soil", "site", "soil", -14, -2, 14, 0, ((0.03, -0.03, 0.02), 0.07, (0.06, -0.06, 0.05), 0.06), 16)
    p.touch(F_, "lawn", "site", "lawn-d", [(-14, 0.0, K), (-5, 0.02), (4, -0.01), (14, 0.0, K), (14, -0.16, K), (3, -0.2), (-6, -0.15), (-14, -0.17, K)], 16.1)
    p.touch(F_, "soil-drop", "site", "soil-d", [(8.5, -1.95), (14, -1.95, K), (14, -1.0), (12.3, -1.4), (10.4, -1.75)], 16.2)
    p.rect(F_, "wing", "house", "render", -8.0, 0.55, 1.5, 4.65, ((0.03, -0.02), 0, (0.02, -0.02), 0.03), -2.5)
    p.touch(F_, "plinth", "house", "deep", [(-7.5, 0.0, K), (-7.5, 0.55, K), (0.0, 0.57), (7.5, 0.55, K), (7.5, 0.0, K)], -2.6)
    p.rect(F_, "wing-glass-s", "house", "glass", -7.1, 1.0, -4.9, 3.4, (0.02, 0.02, 0, 0.02), -2.4, "glazing")
    p.rect(F_, "wing-glass-n", "house", "glass", -3.5, 1.0, -1.3, 3.4, (0.02, 0, 0.02, 0.02), -2.4, "glazing")
    p.rect(F_, "wing-eye", "house", "glint", 0.0, 2.2, 0.8, 3.0, (0.02, 0.01, 0.02, 0.01), -2.4, "glazing")
    p.touch(F_, "wing-glint", "house", "glint", [(-2.3, 1.05, K), (-1.35, 1.05, K), (-1.35, 3.3, K), (-1.8, 2.5)], -2.39)
    p.rect(F_, "deck-wing", "site", "larch", -8.0, 0.55, -1.5, 1.0, ((0.02, -0.02), 0, 0.02, 0), 0.5)
    p.wash(F_, "steps-south", "site", "larch", [(-9.73, 0.0, K), (-8.0, 1.0, K), (-8.0, 0.0, K)], 0.5)
    p.rect(F_, "steps-east", "site", "larch", -1.5, 0.0, 1.5, 1.0, (0.02, 0.02, 0, 0.02), 5.7)
    p.line(F_, "tread", "site", [(-1.4, 0.5), (0.0, 0.52), (1.4, 0.5)], 5.71)
    p.wash(F_, "tip", "cantilever", "render", [(1.5, 0.55, K), (1.5, 4.3, K), (4.6, 4.33), (7.6, 4.3, K), (7.6, 5.23, K), (8.0, 5.23, K), (8.02, 2.9), (8.0, 0.55, K), (4.7, 0.52)], 9)
    p.rect(F_, "front-glass", "cantilever", "glass", 1.9, 1.0, 7.6, 3.7, (0.03, 0, -0.02, 0.02), 7.5, "glazing")
    p.touch(F_, "loggia-cool", "cantilever", "cool", [(1.9, 3.7, K), (7.6, 3.7, K), (7.6, 1.0, K), (6.9, 1.0), (6.7, 2.7), (5.0, 3.0), (1.9, 3.1, K)], 7.6)
    p.rect(F_, "railing", "cantilever", "plate", 1.9, 1.0, 7.6, 2.1, (0.02, 0, 0, 0), 8.8, "body")
    p.rect(F_, "rail-plate", "cantilever", "plate", 1.9, 4.3, 7.6, 5.2, (0.02, 0, 0, 0.02), 8.8, "glazing")
    p.cast(F_, "ground-dash", "site", [(1.2, 0.0), (3.5, 0.02), (6.0, 0.0), (8.5, 0.0), (8.1, -0.1), (4.0, -0.11)])
    # plan
    p.rect(P_, "lawn", "site", "lawn", -16, -14, 16, 14, ((0.06, -0.06, 0.05), (-0.06, 0.07), (0.07, -0.06, 0.05), (0.06, -0.05)), 0)
    p.touch(P_, "lawn-drop", "site", "lawn-d", [(0, -13.8), (15.8, -13.8, K), (15.8, -2), (13.5, -6), (10, -10), (5, -12.6)], 0.01)
    p.wash(P_, "path", "site", "paving", [(-16, 5.0, K), (-16, 7.0, K), (-12.0, 7.03), (-9.0, 7.0, K), (-9.0, 5.0, K), (-12.5, 4.97)], 0.02)
    p.touch(P_, "podium", "site", "stone", [(-11.9, 5.05, K), (-11.9, 6.95, K), (-9.05, 6.95, K), (-9.05, 5.05, K)], 1.0)
    p.cast(P_, "ground-pool", "site", [(-9.0, -8.0, K), (-2.4, -8.0), (-1.5, -9.2), (1.4, -9.3), (1.7, -2.4), (6.4, -2.2), (9.6, -0.6), (10.3, 0.6), (10.4, 7.0), (9.0, 8.0, K), (9.0, 1.5, K), (-2.5, 1.5, K), (-2.5, -8.8), (-8.2, -8.9)])
    p.wash(P_, "deck", "site", "larch", [(-2.5, -8.0, K), (0.5, -8.0, K), (0.53, -4.5), (0.5, -1.5, K), (4.0, -1.5, K), (4.0, 1.5, K), (-2.5, 1.5, K)], 1.0)
    p.rect(P_, "steps-east", "site", "larch", 4.0, -1.5, 5.73, 1.5, (0, 0.02, 0, 0), 0.9)
    p.rect(P_, "steps-south", "site", "larch", -2.5, -9.73, 0.5, -8.0, (0, 0, 0.02, 0), 0.9)
    p.touch(P_, "deck-shade", "site", "larch-d", [(-2.5, 1.5, K), (4.0, 1.5, K), (4.0, 0.6), (-1.4, 0.5), (-1.6, -7.9), (-2.5, -8.0, K)], 1.01)
    p.wash(P_, "house", "house", "render", [(-9.0, -8.0, K), (-2.5, -8.0, K), (-2.47, -3.0), (-2.5, 1.5, K), (0.8, 1.47), (4.0, 1.5, K), (4.0, 8.0, K), (-2.5, 8.04), (-9.0, 8.0, K), (-9.04, 0.5)], 4.65)
    p.touch(P_, "roof", "house", "roof", [(-8.5, -7.5, K), (-3.0, -7.5, K), (-3.0, 2.0, K), (3.9, 2.0, K), (3.9, 7.5, K), (-8.5, 7.5, K)], 4.66)
    p.touch(P_, "roof-shade", "house", "shade", [(-5.0, -7.4), (-3.1, -7.4, K), (-3.1, 1.9, K), (3.8, 2.1, K), (3.8, 6.0), (3.0, 3.0), (-3.6, 2.6), (-4.0, -4.0)], 4.67)
    p.rect(P_, "tip", "cantilever", "render", 4.0, 1.5, 9.0, 8.0, (0.03, 0.03, (-0.02, 0.02), 0), 4.3)
    p.touch(P_, "balcony", "cantilever", "roof", [(4.2, 1.95, K), (4.2, 7.55, K), (8.6, 7.55, K), (8.6, 1.95, K)], 4.31)
    p.rect(P_, "hatch", "hatch-lid", "glass", -0.05, 6.35, 4.05, 7.6, (0.02, 0.02, 0.02, 0.02), 4.87, "glazing")
    p.pipe("pipe", "cantilever", "pipe", PIPE200)
    # the model
    p.lump("soil", "site", "soil", (-16, 16), (-2, -0.15), (-14, 14), role="ground", ease=0.08)
    p.lump("lawn", "site", "lawn", (-16, 16), (-0.15, 0), (-14, 14), role="ground", ease=0.03)
    p.lid("path", "site", "paving", (-16, -9.0), (5.0, 7.0), 0.0, proud=0.02, thick=0.1, solid="ground")
    p.lump("plinth-wing", "house", "deep", (-8.5, -3.0), (-0.8, 0.55), (-7.5, 2.0), role="body")
    p.lump("plinth-bar", "house", "deep", (-8.5, 3.5), (-0.8, 0.55), (2.0, 7.5), role="body")
    p.lump("wing", "house", "render", (-9, -2.5), (0.55, 4.65), (-8, 1.5), role="body", ease=0.08, swell=(0.03, 0.03))
    p.lump("bar", "house", "render", (-9, 4), (0.55, 4.65), (1.5, 8), role="body", ease=0.08, swell=(0.03, 0.03))
    p.lid("roof-wing", "house", "roof", (-8.5, -3.0), (-7.5, 2.0), 4.65, proud=0.03, thick=0.1)
    p.lid("roof-bar", "house", "roof", (-8.5, 3.9), (2.0, 7.5), 4.65, proud=0.03, thick=0.1)
    p.lump("tip-room", "cantilever", "render", (4, 7.5), (0.55, 4.3), (1.5, 8), role="body", ease=0.08, swell=(0.0, 0.03))
    p.lump("loggia-floor", "cantilever", "render", (7.4, 9), (0.55, 1.0), (1.5, 8), role="body")
    p.lump("loggia-roof", "cantilever", "render", (7.4, 9), (3.7, 4.3), (1.5, 8), role="body")
    p.lump("loggia-south", "cantilever", "render", (7.4, 9), (0.95, 3.75), (1.5, 1.9), role="body")
    p.lump("loggia-north", "cantilever", "render", (7.4, 9), (0.95, 3.75), (7.6, 8.0), role="body")
    p.lump("guard", "cantilever", "render", (4, 9), (4.25, 5.23), (7.6, 8.0), role="body")
    p.lid("balcony", "cantilever", "roof", (4.2, 8.6), (1.95, 7.55), 4.3, proud=0.03, thick=0.1)
    p.lump("shade-soffit", "cantilever", "shade", (4.1, 8.95), (0.5, 0.56), (1.6, 7.9), ease=0.03)
    p.pane("shade-tip", "cantilever", "shade", "s", 7.7, 8.95, 0.6, 4.2, 1.5, proud=0.03, thick=0.08, solid="texture")
    p.pane("shade-wing", "house", "shade", "e", -4.0, 1.4, 0.6, 2.2, -2.5, proud=0.03, thick=0.08, solid="texture")
    p.pane("front-glass", "cantilever", "glass", "e", 1.9, 7.6, 1.0, 3.7, 7.5, proud=0.04, thick=0.12)
    p.pane("railing", "cantilever", "plate", "e", 1.9, 7.6, 1.0, 2.1, 8.8, proud=0.0, thick=0.08)
    p.pane("rail-plate-east", "cantilever", "plate", "e", 1.9, 7.6, 4.3, 5.2, 8.8, proud=0.0, thick=0.08)
    p.pane("rail-plate", "cantilever", "plate", "s", 4.7, 8.5, 4.3, 5.07, 1.7, proud=0.0, thick=0.08)
    p.pane("bar-glass", "house", "glass", "s", -1.7, 0.85, 1.0, 3.4, 1.5, proud=0.05, thick=0.12)
    p.pane("slide-glass", "slider", "glass", "s", 0.85, 3.3, 1.0, 3.4, 1.5, proud=0.05, thick=0.12)
    p.pane("wing-glass", "house", "glass", "s", -7.5, -4.0, 1.0, 3.4, -8.0, proud=0.05, thick=0.12)
    p.pane("wing-glass-s", "house", "glass", "e", -7.1, -4.9, 1.0, 3.4, -2.5, proud=0.05, thick=0.12)
    p.pane("wing-glass-n", "house", "glass", "e", -3.5, -1.3, 1.0, 3.4, -2.5, proud=0.05, thick=0.12)
    for i, x in enumerate((4.85, 5.85, 6.85, 7.85)):
        p.pane(f"eye-{i + 1}", "cantilever", "glint", "s", x - 0.25, x + 0.25, 2.5, 3.0, 1.5, proud=0.04, thick=0.1)
        p.pane(f"eye-n-{i + 1}", "cantilever", "glint", "n", x - 0.25, x + 0.25, 2.5, 3.0, 8.0, proud=0.04, thick=0.1)
    p.lump("deck-bar", "site", "larch", (-2.5, 4.0), (0.55, 1.0), (-1.5, 1.5), role="body")
    p.lump("deck-wing", "site", "larch", (-2.5, 0.5), (0.55, 1.0), (-8.0, -1.5), role="body")
    p.lump("steps-east-low", "site", "larch", (4.0, 5.73), (0, 0.5), (-1.5, 1.5), role="body")
    p.lump("steps-east-high", "site", "larch", (4.0, 4.85), (0.5, 1.0), (-1.5, 1.5), role="body")
    p.lump("steps-south-low", "site", "larch", (-2.5, 0.5), (0, 0.5), (-9.73, -8.0), role="body")
    p.lump("steps-south-high", "site", "larch", (-2.5, 0.5), (0.5, 1.0), (-8.85, -8.0), role="body")
    p.lump("podium", "site", "stone", (-10.4, -9.0), (0, 1.0), (5, 7), role="body")
    p.lump("podium-step", "site", "stone", (-11.9, -10.4), (0, 0.5), (5, 7), role="body")
    p.lid("hatch", "hatch-lid", "glass", (-0.05, 4.05), (6.35, 7.6), 4.65, proud=0.22, thick=0.3, solid="glazing")
    p.finish(
        {"essence": ("Paper-white walls with a thin pencil line on a dark recessed foot: the wing in front, the bar behind it running out as a bridge whose end is a blue loggia; glass as pale ultramarine pads with one deep reflection, the four bridge windows as deep touches, the veranda as a sienna band, the yellow pipe as one brush line, the site as a sienna block with a green lawn edge.", "Papierweisse Wände mit dünner Bleistiftlinie auf dunklem, zurückgesetztem Fuss: vorn der Flügel, dahinter der Riegel, der als Brücke hinausläuft und in einer blauen Loggia endet; Glas als helle Ultramarinfelder mit einer tiefen Spiegelung, die vier Brückenfenster als tiefe Tupfer, die Veranda als Siena-Band, das gelbe Rohr als ein Pinselstrich, das Grundstück als Siena-Block mit grünem Rasenrand."),
         "proportions": ("Site block 32 x 28 x 2 m; walls 0.55 to 4.65 m, cantilever 5 m with the parapet at 4.3 m and the north guard at 5.23 m; pipe 0.17 to 0.19 m thick, bridge windows 0.5 m.", "Geländeblock 32 x 28 x 2 m; Wände 0,55 bis 4,65 m, Auskragung 5 m mit Attika auf 4,3 m und Nordbrüstung auf 5,23 m; Rohr 0,17 bis 0,19 m dick, Brückenfenster 0,5 m."),
         "simplified": ("One second wash for the cantilever (soffit and east end), one for the wing, one cool touch in the corner under the bridge; steps are ramps with one tread line; roof fields are one touch with one shade.", "Eine zweite Lavierung für die Auskragung (Untersicht und Ostende), eine für den Flügel, ein kühler Tupfer in der Ecke unter der Brücke; Treppen sind Rampen mit einer Stufenlinie; Dachflächen sind ein Tupfer mit einem Schatten."),
         "omitted": ("Deck posts and boards, door, west and north windows, heat pump, hatch upstand, pipe plates, mullions except one.", "Deckpfosten und -bretter, Tür, West- und Nordfenster, Wärmepumpe, Lukenaufkantung, Rohrplatten, Sprossen bis auf eine.")},
        {"essence": ("Soft blocks in paper white on two dark plinth blocks; the cantilever is a room block with an open loggia frame, the glass front set back behind the railing plate; roof fields, soffit shade and the shade on the east faces are thin bodies proud of their block; panes stand a little proud of the walls; the pipe is one soft line.", "Weiche Blöcke in Papierweiss auf zwei dunklen Sockelblöcken; die Auskragung ist ein Raumblock mit offenem Loggiarahmen, die Glasfront steht hinter der Brüstungsplatte zurück; Dachflächen, Untersichtschatten und der Schatten der Ostflächen sind dünne Körper vor ihrem Block; Scheiben stehen leicht vor der Wand; das Rohr ist eine weiche Linie."),
         "proportions": ("As the drawing of this scale; panes 0.12 m thick and 0.05 m proud, shade bodies 0.03 to 0.06 m proud.", "Wie die Zeichnung dieses Massstabs; Scheiben 0,12 m dick und 0,05 m vorstehend, Schattenkörper 0,03 bis 0,06 m vorstehend."),
         "simplified": ("Steps are two soft blocks each; the roofs are flat lids without parapet relief.", "Treppen sind je zwei weiche Blöcke; die Dächer sind flache Deckel ohne Attikarelief."),
         "omitted": ("Posts, boards, door, west windows, heat pump, pipe plates.", "Pfosten, Bretter, Tür, Westfenster, Wärmepumpe, Rohrplatten.")},
        NOTES)

PIPE50 = [(9.15, 0.0, 0.7, 0.082), (9.15, 0.34, 0.93, 0.086), (9.15, 0.7, 1.14, 0.088), (9.15, 1.1, 1.32, 0.09), (9.15, 1.6, 1.5, 0.09), (9.15, 2.2, 1.64, 0.088), (9.15, 3.0, 1.7, 0.086), (9.15, 3.8, 1.7, 0.084), (9.15, 4.5, 1.7, 0.084), (9.1, 4.78, 1.7, 0.084), (8.95, 5.0, 1.7, 0.086), (8.72, 5.12, 1.7, 0.088), (8.4, 5.15, 1.7, 0.088), (6.6, 5.16, 1.7, 0.086), (4.7, 5.15, 1.7, 0.084), (4.35, 5.15, 1.76, 0.084), (4.1, 5.15, 1.96, 0.084), (4.0, 5.15, 2.4, 0.086), (4.0, 5.16, 4.0, 0.088), (4.0, 5.15, 5.5, 0.086), (4.0, 5.08, 5.84, 0.084), (4.0, 4.88, 6.05, 0.084), (4.0, 4.6, 6.14, 0.084), (4.0, 4.17, 6.15, 0.084)]


def fine(scale):
    """The two rich scales: 1:50 with every wash, 1:100 with the washes that are at least half a millimetre on paper."""
    p = House("garden-veranda-house", scale, PALETTE)
    rich = scale == 50
    sw = lambda a, b: a if rich else b
    hatch = "granulation"
    # ---- side elevation, from the south
    p.rect(E_, "soil", "site", "soil", -16, -2, 16, 0, (sw((0.02, -0.02, 0.015, -0.01, 0.02), (0.02, -0.02, 0.02)), (0.04, -0.03), sw((-0.05, 0.04, -0.04, 0.05, -0.03), (-0.05, 0.05, -0.04)), (0.04, -0.03)), 14, hatch=hatch)
    if rich: p.touch(E_, "soil-deep", "site", "soil-m", [(-16, -1.98, K), (-16, -1.35), (-10, -1.2), (-3, -1.42), (4, -1.25), (11, -1.38), (16, -1.2), (16, -1.98, K)], 14.05)
    p.touch(E_, "lawn", "site", "lawn-d", [(-16, 0.0, K), (-10, 0.012), (-3, -0.008), (4, 0.012), (11, -0.005), (16, 0.0, K), (16, -0.15, K), (9, -0.17), (1, -0.13), (-8, -0.17), (-16, -0.15, K)], 14.1)
    p.rect(E_, "guard", "cantilever", "render", 4.0, 4.25, 9.0, 5.234, (sw((0.015, -0.01, 0.012), (0.015, -0.01)), 0.01, 0, 0.01), -7.6)
    if rich: p.touch(E_, "guard-shade", "cantilever", "shade", [(8.3, 4.32, K), (8.97, 4.32, K), (8.97, 5.2, K), (8.55, 5.15), (8.4, 4.7)], -7.59)
    p.rect(E_, "hatch", "hatch-lid", "glass", -0.05, 4.65, 4.05, 4.87, (0.01, 0.01, 0, 0.01), -6.35, "glazing")
    p.wash(E_, "podium", "site", "stone", [(-11.9, 0.0, K), (-11.9, 0.33, K), (-11.4, 0.34, K), (-11.4, 0.67, K), (-10.9, 0.67, K), (-10.9, 1.0, K), (-9.9, 1.01), (-8.98, 1.0, K), (-8.98, 0.0, K)], -5)
    if rich: p.touch(E_, "podium-shade", "site", "deep", [(-10.85, 0.03, K), (-9.0, 0.03, K), (-9.0, 0.95, K), (-9.5, 0.6), (-10.2, 0.3)], -4.99)
    p.rect(E_, "bar", "house", "render", -2.6, 0.55, 4.0, 4.65, (sw((0.02, -0.015, 0.01), (0.02, -0.015)), 0, sw((0.01, -0.015, 0.01), (0.01, -0.01)), 0), -1.5)
    p.rect(E_, "tip", "cantilever", "render", 4.0, 0.55, 9.0, 4.3, (sw((-0.012, 0.018, -0.01), (-0.012, 0.015)), (0.015, -0.01), sw((0.015, -0.012, 0.01), (0.012, -0.01)), 0), -1.5)
    p.touch(E_, "plinth", "house", "deep", [(-8.5, 0.0, K), (-8.5, 0.55, K), (-4.0, 0.56), (0.0, 0.55), (3.5, 0.55, K), (3.48, 0.0, K)], -2.0)
    p.touch(E_, "plinth-cool", "house", "cool", [(1.6, 0.02), (3.47, 0.02, K), (3.47, 0.53, K), (2.6, 0.5), (2.0, 0.3)], -1.99)
    p.rect(E_, "bar-glass", "house", "glass", -1.7, 1.0, 0.85, 3.4, (0.012, 0, -0.01, 0.01), -1.4, "glazing")
    p.rect(E_, "slide-glass", "slider", "glass", 0.85, 1.0, 3.3, 3.4, (-0.01, 0.012, 0.01, 0), -1.4, "glazing")
    p.touch(E_, "bar-glint", "house", "glint", [(-0.75, 1.04, K), (0.8, 1.04, K), (0.8, 3.3, K), (0.45, 2.75), (0.1, 2.0), (-0.3, 1.4)], -1.39)
    if rich: p.touch(E_, "slide-glint", "slider", "glint", [(2.2, 1.04, K), (3.26, 1.04, K), (3.26, 3.2, K), (2.9, 2.5), (2.55, 1.7)], -1.39)
    if rich: p.wash(E_, "bar-light", "house", "render", [(-1.55, 2.3), (-1.2, 3.25), (-0.95, 3.25), (-1.3, 2.2)], -1.385, role="detail")
    p.line(E_, "mullion", "house", [(0.85, 1.0), (0.862, 2.2), (0.85, 3.4)], -1.38)
    if rich: p.line(E_, "bar-head", "house", [(-1.72, 3.41), (0.8, 3.425), (3.32, 3.41)], -1.38)
    p.touch(E_, "shade-tip", "cantilever", "shade", [(4.03, 0.57, K), (8.98, 0.57, K), (8.98, 4.25, K), (8.35, 4.2), (8.25, 3.0), (8.15, 1.6), (7.9, 1.08), (6.0, 1.0), (4.05, 1.0, K)], -1.45)
    p.touch(E_, "soffit", "cantilever", "deep", [(4.03, 0.56, K), (8.9, 0.56, K), (8.85, 0.7), (6.5, 0.72), (4.05, 0.68, K)], -1.44)
    p.line(E_, "slab-line", "cantilever", [(4.1, 1.0), (6.4, 1.012), (8.2, 1.0)], -1.43)
    for i, x in enumerate((4.85, 5.85, 6.85, 7.85)):
        lift = (0.0, 0.012, -0.008, 0.01)[i]
        p.rect(E_, f"eye-{i + 1}", "cantilever", "glass" if rich else "glint", x - 0.25, 2.5 + lift, x + 0.25, 3.0 + lift, (0.01, 0.008, 0.01, 0.008), -1.3, "glazing")
        if rich: p.touch(E_, f"eye-{i + 1}-deep", "cantilever", "glint", [(x - 0.12, 2.52 + lift), (x + 0.23, 2.52 + lift, K), (x + 0.23, 2.9 + lift), (x + 0.05, 2.7 + lift)], -1.29)
    p.rect(E_, "rail-plate", "cantilever", "plate", 4.7, 4.3, 8.5, 5.07, (0, 0.01, 0, 0.01), -1.69, "glazing")
    p.rect(E_, "deck", "site", "larch", -2.5, 0.59, 4.0, 1.0, (sw((0.01, -0.01, 0.008), (0.01, -0.01)), 0, 0.01, 0), 1.5)
    p.touch(E_, "deck-shade", "site", "larch-d", [(-2.48, 0.6, K), (3.98, 0.6, K), (3.98, 0.8, K), (1.0, 0.77), (-2.48, 0.79, K)], 1.51)
    for name, x in (("post-a", 0.74), ("post-b", 3.84)) if rich else ():
        p.rect(E_, name, "site", "larch-d", x, 0.0, x + 0.12, 0.59, (0, 0.005, 0, 0.005), 1.2, "texture")
    p.wash(E_, "steps-east", "site", "larch", [(4.0, 0.0, K), (4.0, 0.98, K), (4.28, 0.98, K), (4.28, 0.82, K), (4.57, 0.82, K), (4.57, 0.66, K), (4.86, 0.65, K), (4.86, 0.49, K), (5.15, 0.49, K), (5.15, 0.33, K), (5.44, 0.33, K), (5.44, 0.16, K), (5.73, 0.16, K), (5.73, 0.0, K)], 1.5, curve=False)
    if rich: p.rect(E_, "heat-pump", "site", "steel", -9.55, 0.1, -9.1, 1.05, (0.008, 0, 0, 0.008), 1.1, "texture")
    p.touch(E_, "wing-plinth", "house", "deep", [(-8.5, 0.0, K), (-8.5, 0.55, K), (-5.6, 0.56), (-3.0, 0.55, K), (-3.0, 0.0, K)], 7.5)
    p.rect(E_, "wing", "house", "render", -9.0, 0.55, -2.5, 4.65, (sw((0.02, -0.012, 0.015), (0.02, -0.012)), (0.01, -0.01), sw((-0.01, 0.012, -0.01), (-0.01, 0.01)), (0.012, -0.01)), 8)
    p.rect(E_, "wing-glass", "house", "glass", -7.5, 1.0, -4.0, 3.4, (0.015, 0.01, -0.01, 0.01), 8.01, "glazing")
    p.touch(E_, "wing-glint", "house", "glint", [(-5.9, 1.04, K), (-4.04, 1.04, K), (-4.04, 3.3, K), (-4.5, 2.8), (-5.0, 2.0), (-5.5, 1.4)], 8.02)
    p.wash(E_, "wing-light", "house", "render", [(-7.3, 2.2), (-6.9, 3.25), (-6.6, 3.25), (-7.0, 2.1)], 8.03, role="detail")
    p.line(E_, "wing-mullion", "house", [(-5.75, 1.0), (-5.74, 2.3), (-5.75, 3.4)], 8.04)
    p.touch(E_, "shade-wing", "house", "shade", [(-3.25, 0.57, K), (-2.52, 0.57, K), (-2.52, 4.62, K), (-2.95, 4.55), (-3.05, 3.0), (-3.15, 1.5)], 8.02)
    p.line(E_, "floor-line", "house", [(-8.95, 1.0), (-7.6, 1.01)], 8.04)
    p.rect(E_, "steps-south", "site", "larch", -2.5, 0.0, 0.5, 0.98, (0.01, 0.01, 0, 0.01), 9.7)
    for i, y in enumerate((0.33, 0.66) if not rich else (0.16, 0.33, 0.49, 0.66, 0.82)):
        p.line(E_, f"tread-{i + 1}", "site", [(-2.45, y), (-1.0, y + 0.008), (0.45, y)], 9.71)
    if rich: p.touch(E_, "steps-shade", "site", "larch-d", [(-0.3, 0.02), (0.48, 0.02, K), (0.48, 0.95, K), (0.2, 0.6)], 9.72)
    p.cast(E_, "ground-dash", "site", [(3.4, 0.0), (5.0, 0.012), (7.0, 0.0), (9.0, 0.01), (9.8, 0.0), (9.5, -0.045), (7.0, -0.05), (4.4, -0.045)])
    if rich:
        p.touch(E_, "soil-drop", "site", "soil-d", [(10.5, -1.97), (16, -1.97, K), (16, -1.0), (14.6, -1.3), (12.6, -1.7)], 14.2)
        p.line(E_, "lawn-blade-a", "site", [(-13.2, 0.0), (-13.12, 0.12)], 14.3)
        p.line(E_, "lawn-blade-b", "site", [(11.6, 0.0), (11.7, 0.13)], 14.3)
        p.line(E_, "lawn-blade-c", "site", [(13.0, 0.0), (12.94, 0.1)], 14.3)
        p.wash(E_, "slide-light", "slider", "render", [(1.0, 2.4), (1.3, 3.25), (1.5, 3.25), (1.2, 2.3)], -1.385, role="detail")
        p.line(E_, "wing-mullion-b", "house", [(-6.62, 1.0), (-6.61, 2.1), (-6.62, 3.4)], 8.04)
        p.line(E_, "wing-mullion-c", "house", [(-4.88, 1.0), (-4.87, 2.4), (-4.88, 3.4)], 8.04)
        p.rect(E_, "post-c", "site", "larch-d", -2.4, 0.0, -2.28, 0.59, (0, 0.005, 0, 0.005), 1.2, "texture")
        p.line(E_, "parapet-line", "house", [(-2.4, 4.16), (0.5, 4.172), (3.9, 4.16)], -1.38)
        p.touch(E_, "pipe-foot", "site", "deep", [(8.97, 0.0, K), (8.97, 0.04, K), (9.33, 0.04, K), (9.33, 0.0, K)], -0.5)
        p.cast(E_, "ground-step", "site", [(-2.7, 0.0), (-1.0, 0.01), (0.7, 0.0), (0.4, -0.04), (-2.3, -0.04)])
    # ---- front, from the east
    p.rect(F_, "soil", "site", "soil", -14, -2, 14, 0, (sw((0.02, -0.02, 0.015, -0.01), (0.02, -0.02)), (0.04, -0.03), sw((0.04, -0.05, 0.04, -0.03), (0.05, -0.04)), (0.03, -0.04)), 16, hatch=hatch)
    if rich: p.touch(F_, "soil-deep", "site", "soil-m", [(-14, -1.98, K), (-14, -1.3), (-8, -1.42), (-1, -1.22), (6, -1.4), (14, -1.25), (14, -1.98, K)], 16.05)
    p.touch(F_, "lawn", "site", "lawn-d", [(-14, 0.0, K), (-7, 0.012), (0, -0.008), (7, 0.01), (14, 0.0, K), (14, -0.15, K), (6, -0.17), (-3, -0.13), (-14, -0.16, K)], 16.1)
    p.touch(F_, "wing-plinth", "house", "deep", [(-7.5, 0.0, K), (-7.5, 0.55, K), (-3.0, 0.56), (2.0, 0.55, K), (2.0, 0.0, K)], -3.0)
    p.rect(F_, "wing", "house", "render", -8.0, 0.55, 1.5, 4.65, (sw((0.02, -0.015, 0.012), (0.02, -0.012)), 0, sw((0.012, -0.01, 0.01), (0.01, -0.01)), (0.012, -0.01)), -2.5)
    for name, z0, z1, mid in (("wing-glass-s", -7.1, -4.9, -6.0), ("wing-glass-n", -3.5, -1.3, -2.4)):
        p.rect(F_, name, "house", "glass", z0, 1.0, z1, 3.4, (0.012, 0.01, -0.008, 0.01), -2.4, "glazing")
        p.touch(F_, name + "-glint", "house", "glint", [(mid - 0.2, 1.04, K), (z1 - 0.04, 1.04, K), (z1 - 0.04, 3.3, K), (z1 - 0.4, 2.6), (mid + 0.2, 1.8)], -2.39)
        if rich: p.line(F_, name + "-mullion", "house", [(mid, 1.0), (mid + 0.01, 2.2), (mid, 3.4)], -2.38)
    p.rect(F_, "wing-eye", "house", "glass", 0.0, 2.2, 0.8, 3.0, (0.01, 0.008, 0.01, 0.008), -2.4, "glazing")
    if rich: p.touch(F_, "wing-eye-deep", "house", "glint", [(0.25, 2.23), (0.77, 2.23, K), (0.77, 2.85), (0.5, 2.5)], -2.39)
    p.touch(F_, "shade-wing", "house", "shade", [(-8.0, 0.57, K), (1.48, 0.57, K), (1.48, 4.6, K), (1.05, 4.5), (0.95, 3.2), (0.9, 1.2), (-3.0, 1.02), (-8.0, 1.0, K)], -2.45)
    p.rect(F_, "deck-wing", "site", "larch", -8.0, 0.59, -1.5, 1.0, (sw((0.01, -0.01, 0.008), (0.01, -0.01)), 0, 0.01, 0), 0.5)
    p.touch(F_, "deck-shade", "site", "larch-d", [(-7.98, 0.6, K), (-1.52, 0.6, K), (-1.52, 0.8, K), (-4.5, 0.77), (-7.98, 0.79, K)], 0.51)
    for name, z in (("post-a", -7.95), ("post-b", -5.75), ("post-c", -3.55)) if rich else ():
        p.rect(F_, name, "site", "larch-d", z, 0.0, z + 0.12, 0.59, (0, 0.005, 0, 0.005), 0.2, "texture")
    p.wash(F_, "steps-south", "site", "larch", [(-8.0, 0.0, K), (-8.0, 0.98, K), (-8.28, 0.98, K), (-8.28, 0.82, K), (-8.57, 0.82, K), (-8.57, 0.66, K), (-8.86, 0.65, K), (-8.86, 0.49, K), (-9.15, 0.49, K), (-9.15, 0.33, K), (-9.44, 0.33, K), (-9.44, 0.16, K), (-9.73, 0.16, K), (-9.73, 0.0, K)], 0.5, curve=False)
    p.touch(F_, "bar-plinth", "house", "deep", [(2.0, 0.0, K), (2.0, 0.55, K), (4.8, 0.56), (7.5, 0.55, K), (7.5, 0.0, K)], 3.5)
    if rich: p.touch(F_, "plinth-cool", "house", "cool", [(4.5, 0.02), (7.48, 0.02, K), (7.48, 0.53, K), (6.2, 0.5), (5.2, 0.3)], 3.51)
    p.rect(F_, "steps-east", "site", "larch", -1.5, 0.0, 1.5, 0.98, (0.01, 0.01, 0, 0.01), 5.7)
    for i, y in enumerate((0.33, 0.66) if not rich else (0.16, 0.33, 0.49, 0.66, 0.82)):
        p.line(F_, f"tread-{i + 1}", "site", [(-1.45, y), (0.0, y + 0.008), (1.45, y)], 5.71)
    if rich: p.touch(F_, "steps-shade", "site", "larch-d", [(0.7, 0.02), (1.48, 0.02, K), (1.48, 0.95, K), (1.2, 0.6)], 5.72)
    p.rect(F_, "hatch", "hatch-lid", "glass", 6.35, 4.65, 7.6, 4.87, (0.008, 0.008, 0, 0.008), 4.05, "glazing")
    p.rect(F_, "front-glass", "cantilever", "glass", 1.9, 1.0, 7.6, 3.7, (0.012, 0, -0.01, 0.01), 7.5, "glazing")
    for i, z in enumerate((1.9, 3.8, 5.7)):
        p.touch(F_, f"front-glint-{i + 1}", "cantilever", "glint", [(z + 0.9, 1.04, K), (z + 1.86, 1.04, K), (z + 1.86, 2.9, K), (z + 1.6, 2.3), (z + 1.25, 1.6)], 7.51)
    p.line(F_, "front-mullion-a", "cantilever", [(3.8, 1.0), (3.81, 2.4), (3.8, 3.7)], 7.52)
    p.line(F_, "front-mullion-b", "cantilever", [(5.7, 1.0), (5.71, 2.2), (5.7, 3.7)], 7.52)
    p.touch(F_, "loggia-cool", "cantilever", "cool", [(1.9, 3.7, K), (7.6, 3.7, K), (7.6, 3.0), (5.0, 2.9), (2.9, 2.75), (2.7, 1.0, K), (1.9, 1.0, K)], 7.6)
    p.rect(F_, "railing", "cantilever", "plate", 1.9, 1.0, 7.6, 2.1, (sw((0.01, -0.008), 0.01), 0, 0, 0), 8.8, "body")
    p.wash(F_, "tip", "cantilever", "render", [(1.5, 0.55, K), (1.5, 2.4), (1.5, 4.3, K), (3.6, 4.312), (5.6, 4.295), (7.6, 4.3, K), (7.6, 5.234, K), (8.0, 5.234, K), (8.012, 3.0), (8.0, 0.55, K), (6.0, 0.54), (3.5, 0.56)], 9, holes=([(1.9, 1.0, K), (4.6, 1.01), (7.6, 1.0, K), (7.6, 3.7, K), (4.8, 3.69), (1.9, 3.7, K)],))
    p.touch(F_, "shade-tip", "cantilever", "shade", [(1.52, 0.57, K), (7.98, 0.57, K), (7.98, 5.2, K), (7.65, 5.15), (7.62, 1.0, K), (1.52, 0.98, K)], 9.01)
    p.touch(F_, "soffit", "cantilever", "deep", [(1.55, 0.56, K), (7.95, 0.56, K), (7.9, 0.7), (4.6, 0.72), (1.6, 0.68, K)], 9.02)
    p.rect(F_, "rail-plate", "cantilever", "plate", 1.9, 4.3, 7.6, 5.2, (0.01, 0, 0, 0.01), 8.8, "glazing")
    if rich: p.line(F_, "rail-top", "cantilever", [(1.9, 5.2), (4.6, 5.212), (7.6, 5.2)], 8.81)
    p.cast(F_, "ground-dash", "site", [(1.2, 0.0), (3.0, 0.012), (5.5, 0.0), (8.5, 0.0), (8.2, -0.045), (5.0, -0.05), (2.2, -0.045)])
    if rich:
        p.touch(F_, "soil-drop", "site", "soil-d", [(9, -1.97), (14, -1.97, K), (14, -1.0), (12.7, -1.3), (10.9, -1.7)], 16.2)
        p.line(F_, "lawn-blade-a", "site", [(-11.4, 0.0), (-11.32, 0.12)], 16.3)
        p.line(F_, "lawn-blade-b", "site", [(11.0, 0.0), (11.08, 0.13)], 16.3)
        p.wash(F_, "front-light", "cantilever", "render", [(2.1, 1.5), (2.45, 2.6), (2.65, 2.6), (2.3, 1.4)], 7.515, role="detail")
        p.wash(F_, "wing-light", "house", "render", [(-6.95, 2.2), (-6.6, 3.25), (-6.4, 3.25), (-6.75, 2.1)], -2.385, role="detail")
        p.line(F_, "floor-line", "house", [(-7.95, 1.0), (-4.0, 1.012), (1.4, 1.0)], -2.38)
        p.cast(F_, "ground-step", "site", [(-1.7, 0.0), (0.0, 0.01), (1.7, 0.0), (1.4, -0.04), (-1.3, -0.04)])
    # ---- plan
    p.rect(P_, "lawn", "site", "lawn", -16, -14, 16, 14, (sw((0.04, -0.04, 0.03, -0.03, 0.04), (0.04, -0.04, 0.03)), sw((-0.04, 0.04, -0.03, 0.04), (-0.04, 0.04)), sw((0.04, -0.04, 0.04, -0.03, 0.03), (0.04, -0.04, 0.03)), sw((0.04, -0.03, 0.04, -0.03), (0.04, -0.03))), 0)
    p.touch(P_, "lawn-drop", "site", "lawn-d", [(-2, -13.9), (15.9, -13.9, K), (15.9, 0), (14.6, -4), (12.5, -8), (9, -11), (4, -12.9)], 0.01)
    if rich: p.touch(P_, "lawn-north", "site", "lawn-d", [(-13.5, 11.2), (-9.5, 12.9), (-4.0, 12.4), (-5.5, 10.6), (-10.0, 10.2)], 0.01)
    p.wash(P_, "path", "site", "paving", [(-16, 5.0, K), (-16, 7.0, K), (-13.0, 7.02), (-10.4, 7.0, K), (-10.4, 5.0, K), (-13.5, 4.98)], 0.02, hatch=hatch)
    p.rect(P_, "podium", "site", "stone", -11.9, 5.0, -9.0, 7.0, (0.01, 0, 0.01, 0.01), 1.0)
    for i, x in enumerate((-11.4, -10.9, -10.4)):
        p.line(P_, f"podium-tread-{i + 1}", "site", [(x, 5.05), (x + 0.008, 6.0), (x, 6.95)], 1.01)
    p.cast(P_, "ground-pool", "site", [(-9.0, -8.0, K), (-2.4, -8.0), (-2.3, -9.9), (0.9, -10.0), (1.3, -9.2), (1.5, -2.5), (5.9, -2.4), (6.6, -1.6), (9.3, -0.3), (10.1, 0.7), (10.2, 4.0), (10.1, 7.2), (9.0, 8.0, K), (9.0, 1.5, K), (-2.5, 1.5, K), (-2.5, -8.7), (-5.5, -8.8), (-8.4, -8.75)])
    if rich: p.rect(P_, "heat-pump", "site", "steel", -9.55, -1.1, -9.1, 0.0, (0.006, 0, 0.006, 0.006), 1.05, "texture")
    p.wash(P_, "deck", "site", "larch", [(-2.5, -8.0, K), (-1.0, -8.01), (0.5, -8.0, K), (0.512, -4.8), (0.5, -1.5, K), (2.2, -1.51), (4.0, -1.5, K), (4.01, 0.0), (4.0, 1.5, K), (-2.5, 1.5, K)], 1.0)
    p.touch(P_, "deck-shade", "site", "larch-d", [(-2.5, 1.5, K), (4.0, 1.5, K), (3.98, 1.05), (0.5, 0.95), (-1.85, 0.85), (-1.95, -3.0), (-2.0, -7.95), (-2.5, -8.0, K)], 1.01)
    for i, z in enumerate((-0.9, 0.0, 0.9) if not rich else (-1.15, -0.72, -0.29, 0.14, 0.57, 1.0)):
        p.line(P_, f"board-bar-{i + 1}", "site", [(0.6 if z < -0.5 else -2.4, z), (2.0, z + 0.008), (3.95, z)], 1.02)
    for i, x in enumerate((-1.5, -0.5) if not rich else (-2.07, -1.64, -1.21, -0.78, -0.35, 0.08)):
        p.line(P_, f"board-wing-{i + 1}", "site", [(x, -7.95), (x + 0.008, -5.0), (x, -1.6)], 1.02)
    p.rect(P_, "steps-east", "site", "larch", 4.0, -1.5, 5.73, 1.5, (0, 0.01, 0, 0), 0.9)
    p.rect(P_, "steps-south", "site", "larch", -2.5, -9.73, 0.5, -8.0, (0, 0, 0.01, 0), 0.9)
    for i, d in enumerate((0.58, 1.16) if not rich else (0.29, 0.58, 0.87, 1.16, 1.45)):
        p.line(P_, f"tread-east-{i + 1}", "site", [(4.0 + d, -1.45), (4.008 + d, 0.0), (4.0 + d, 1.45)], 0.91)
        p.line(P_, f"tread-south-{i + 1}", "site", [(-2.45, -8.0 - d), (-1.0, -8.008 - d), (0.45, -8.0 - d)], 0.91)
    p.wash(P_, "house", "house", "render", [(-9.0, -8.0, K), (-5.8, -8.012), (-2.5, -8.0, K), (-2.488, -3.2), (-2.5, 1.5, K), (0.7, 1.488), (4.0, 1.5, K), (4.0, 8.0, K), (-0.5, 8.015), (-5.0, 7.99), (-9.0, 8.0, K), (-9.015, 3.0), (-8.99, -3.0)], 4.65)
    p.touch(P_, "roof", "house", "roof", [(-8.5, -7.5, K), (-3.0, -7.5, K), (-3.0, 2.0, K), (3.92, 2.0, K), (3.92, 7.5, K), (-8.5, 7.5, K)], 4.66, hatch=hatch)
    p.touch(P_, "roof-shade", "house", "shade", [(-5.2, -7.45), (-3.05, -7.45, K), (-3.05, 1.95, K), (3.87, 2.05, K), (3.87, 6.2), (3.2, 3.6), (0.5, 2.9), (-3.5, 2.7), (-3.9, -1.0), (-4.3, -5.0)], 4.67)
    if rich: p.wash(P_, "roof-light", "house", "render", [(-7.9, 4.6), (-6.6, 6.9), (-3.4, 7.0), (-4.5, 5.2), (-6.6, 4.3)], 4.68, role="detail")
    p.line(P_, "parapet-line", "house", [(-8.5, -7.5), (-8.51, 0.0), (-8.5, 7.5, K), (-2.0, 7.51), (3.9, 7.5)], 4.69)
    p.rect(P_, "hatch-upstand", "house", "alu", -0.05, 6.35, 4.05, 7.6, (0.01, 0.008, 0.01, 0.008), 4.7)
    p.rect(P_, "hatch", "hatch-lid", "glass", 0.03, 6.43, 3.97, 7.52, (0.008, 0.008, 0.008, 0.008), 4.87, "glazing")
    if rich: p.touch(P_, "hatch-glint", "hatch-lid", "glint", [(2.2, 6.46), (3.94, 6.46, K), (3.94, 7.3), (3.2, 6.8)], 4.88)
    p.rect(P_, "tip", "cantilever", "render", 4.0, 1.5, 9.0, 8.0, (sw((0.015, -0.01), 0.015), sw((0.015, -0.01), 0.012), sw((-0.01, 0.012), -0.01), 0), 4.3)
    p.touch(P_, "balcony", "cantilever", "roof", [(4.15, 1.95, K), (4.15, 7.55, K), (8.6, 7.55, K), (8.6, 1.95, K)], 4.31, hatch=hatch)
    if rich: p.touch(P_, "balcony-shade", "cantilever", "shade", [(5.6, 2.0), (8.55, 2.0, K), (8.55, 6.4), (8.0, 4.0), (7.0, 2.7)], 4.32)
    p.rect(P_, "rail-plate-east", "cantilever", "glint", 8.76, 1.9, 8.84, 7.6, (0, 0.004, 0, 0.004), 5.2, "glazing")
    p.rect(P_, "rail-plate-west", "cantilever", "glint", 3.96, 1.92, 4.04, 5.55, (0, 0.004, 0, 0.004), 5.07, "glazing")
    p.rect(P_, "rail-plate", "cantilever", "glint", 4.7, 1.66, 8.5, 1.74, (0.004, 0, 0.004, 0), 5.07, "glazing")
    if rich:
        p.touch(P_, "lawn-west", "site", "lawn-d", [(-15.2, -6.0), (-12.4, -3.2), (-11.0, -6.8), (-13.0, -9.5)], 0.01)
        p.touch(P_, "lawn-east", "site", "lawn-d", [(11.6, 9.0), (14.4, 11.6), (13.6, 6.2)], 0.01)
        p.line(P_, "path-joint-a", "site", [(-14.0, 5.05), (-13.99, 6.95)], 0.03)
        p.line(P_, "path-joint-b", "site", [(-12.0, 5.05), (-12.01, 6.95)], 0.03)
        p.wash(P_, "balcony-light", "cantilever", "render", [(4.5, 5.6), (5.3, 7.2), (6.8, 7.2), (5.9, 5.4)], 4.33, role="detail")
        p.touch(P_, "pipe-foot", "site", "deep", [(8.97, 0.52, K), (8.97, 0.88, K), (9.33, 0.88, K), (9.33, 0.52, K)], 0.03)
    p.pipe("pipe", "cantilever", "pipe", PIPE50 if rich else PIPE200)
    # ---- the model
    p.lump("soil", "site", "soil", (-16, 16), (-2, -0.15), (-14, 14), role="ground", ease=0.05)
    p.lump("lawn", "site", "lawn", (-16, 16), (-0.15, 0), (-14, 14), role="ground", ease=0.02)
    p.lid("path", "site", "paving", (-16, -10.4), (5.0, 7.0), 0.0, proud=0.015, thick=0.08, solid="ground")
    p.lump("plinth-wing", "house", "deep", (-8.5, -3.0), (-0.8, 0.55), (-7.5, 2.0), role="body")
    p.lump("plinth-bar", "house", "deep", (-8.5, 3.5), (-0.8, 0.55), (2.0, 7.5), role="body")
    p.lump("wing", "house", "render", (-9, -2.5), (0.55, 4.65), (-8, 1.5), role="body", ease=0.05, swell=(0.02, 0.02))
    p.lump("bar", "house", "render", (-9, 4), (0.55, 4.65), (1.5, 8), role="body", ease=0.05, swell=(0.02, 0.02))
    p.lid("roof-wing", "house", "roof", (-8.5, -3.0), (-7.5, 2.0), 4.65, proud=0.02, thick=0.08)
    p.lid("roof-bar", "house", "roof", (-8.5, 3.92), (2.0, 7.5), 4.65, proud=0.02, thick=0.08)
    p.lid("roof-shade", "house", "shade", (-4.6, -3.05), (-7.45, 1.95), 4.67, proud=0.02, thick=0.06)
    p.lump("tip-room", "cantilever", "render", (4, 7.5), (0.55, 4.3), (1.5, 8), role="body", ease=0.05, swell=(0.0, 0.02))
    p.lump("loggia-floor", "cantilever", "render", (7.45, 9), (0.55, 1.0), (1.5, 8), role="body", ease=0.03)
    p.lump("loggia-roof", "cantilever", "render", (7.45, 9), (3.7, 4.3), (1.5, 8), role="body", ease=0.03)
    p.lump("loggia-south", "cantilever", "render", (7.45, 9), (0.97, 3.73), (1.5, 1.9), role="body", ease=0.03)
    p.lump("loggia-north", "cantilever", "render", (7.45, 9), (0.97, 3.73), (7.6, 8.0), role="body", ease=0.03)
    p.lump("guard", "cantilever", "render", (4, 9), (4.25, 5.234), (7.6, 8.0), role="body", ease=0.03)
    p.lid("balcony", "cantilever", "roof", (4.15, 8.6), (1.95, 7.55), 4.3, proud=0.02, thick=0.08)
    if rich: p.lid("balcony-shade", "cantilever", "shade", (6.6, 8.55), (2.0, 4.6), 4.32, proud=0.02, thick=0.06)
    p.lump("soffit", "cantilever", "deep", (4.06, 8.95), (0.51, 0.56), (1.56, 7.94), ease=0.02)
    p.pane("shade-tip", "cantilever", "shade", "s", 8.2, 8.97, 0.58, 4.25, 1.5, proud=0.02, thick=0.06, solid="texture")
    p.pane("shade-wing", "house", "shade", "s", -3.2, -2.52, 0.58, 4.6, -8.0, proud=0.02, thick=0.06, solid="texture")
    p.pane("shade-wing-east", "house", "shade", "e", 0.9, 1.47, 0.58, 4.6, -2.5, proud=0.02, thick=0.06, solid="texture")
    p.pane("shade-tip-north", "cantilever", "shade", "e", 7.62, 7.98, 0.58, 5.2, 9.0, proud=0.02, thick=0.06, solid="texture")
    for i, z in enumerate((1.9, 3.8, 5.7)):
        p.pane(f"front-glass-{i + 1}", "cantilever", "glass", "e", z + 0.02, z + 1.88, 1.0, 3.7, 7.5, proud=0.03, thick=0.08)
        if rich: p.pane(f"front-glint-{i + 1}", "cantilever", "glint", "e", z + 1.0, z + 1.84, 1.05, 2.6, 7.53, proud=0.02, thick=0.04, solid="texture")
    p.pane("railing", "cantilever", "plate", "e", 1.9, 7.6, 1.0, 2.1, 8.8, proud=0.0, thick=0.05)
    p.pane("rail-plate-east", "cantilever", "plate", "e", 1.9, 7.6, 4.3, 5.2, 8.8, proud=0.0, thick=0.05)
    p.pane("rail-plate-west", "cantilever", "plate", "w", 1.92, 5.55, 4.3, 5.07, 4.0, proud=0.0, thick=0.05)
    p.pane("rail-plate", "cantilever", "plate", "s", 4.7, 8.5, 4.3, 5.07, 1.7, proud=0.0, thick=0.05)
    p.pane("bar-glass", "house", "glass", "s", -1.7, 0.85, 1.0, 3.4, 1.5, proud=0.03, thick=0.08)
    p.pane("bar-glint", "house", "glint", "s", -0.5, 0.8, 1.05, 2.9, 1.47, proud=0.02, thick=0.04, solid="texture")
    p.pane("slide-glass", "slider", "glass", "s", 0.85, 3.3, 1.0, 3.4, 1.5, proud=0.05, thick=0.08)
    if rich: p.pane("slide-glint", "slider", "glint", "s", 2.3, 3.25, 1.05, 2.8, 1.45, proud=0.02, thick=0.04, solid="texture")
    p.pane("wing-glass", "house", "glass", "s", -7.5, -4.0, 1.0, 3.4, -8.0, proud=0.03, thick=0.08)
    p.pane("wing-glint", "house", "glint", "s", -5.7, -4.05, 1.05, 2.9, -8.03, proud=0.02, thick=0.04, solid="texture")
    p.pane("wing-glass-s", "house", "glass", "e", -7.1, -4.9, 1.0, 3.4, -2.5, proud=0.03, thick=0.08)
    p.pane("wing-glass-n", "house", "glass", "e", -3.5, -1.3, 1.0, 3.4, -2.5, proud=0.03, thick=0.08)
    p.pane("wing-eye", "house", "glass", "e", 0.0, 0.8, 2.2, 3.0, -2.5, proud=0.03, thick=0.08)
    for i, x in enumerate((4.85, 5.85, 6.85, 7.85)):
        p.pane(f"eye-{i + 1}", "cantilever", "glint", "s", x - 0.25, x + 0.25, 2.5, 3.0, 1.5, proud=0.03, thick=0.08)
        p.pane(f"eye-n-{i + 1}", "cantilever", "glint", "n", x - 0.25, x + 0.25, 2.5, 3.0, 8.0, proud=0.03, thick=0.08)
    p.pane("north-glass", "house", "glass", "n", -8.0, -6.5, 2.5, 3.0, 8.0, proud=0.03, thick=0.08)
    p.pane("north-eye", "house", "glint", "n", -2.0, -1.5, 2.5, 3.0, 8.0, proud=0.03, thick=0.08)
    p.pane("west-glass-a", "house", "glass", "w", -7.0, -5.4, 1.9, 3.4, -9.0, proud=0.03, thick=0.08)
    p.pane("west-glass-b", "house", "glass", "w", -3.5, -1.5, 2.4, 3.0, -9.0, proud=0.03, thick=0.08)
    p.pane("west-glass-c", "house", "glass", "w", -0.1, 0.9, 2.4, 3.0, -9.0, proud=0.03, thick=0.08)
    p.pane("door", "house", "larch", "w", 5.5, 6.6, 1.0, 3.2, -9.0, proud=0.03, thick=0.08, solid="body")
    p.lump("deck-bar", "site", "larch", (-2.5, 4.0), (0.59, 1.0), (-1.5, 1.5), role="body", ease=0.03)
    p.lump("deck-wing", "site", "larch", (-2.5, 0.5), (0.59, 1.0), (-8.0, -1.5), role="body", ease=0.03)
    p.lid("deck-shade-bar", "site", "larch-d", (-1.9, 3.98), (0.95, 1.47), 1.0, proud=0.012, thick=0.05)
    p.lid("deck-shade-wing", "site", "larch-d", (-2.47, -1.95), (-7.95, 0.95), 1.0, proud=0.012, thick=0.05)
    for name, x, z in (("post-a", 0.8, -1.15), ("post-b", 3.9, -1.15), ("post-c", -2.34, -1.15), ("post-d", 0.15, -7.89), ("post-e", 0.15, -5.69), ("post-f", 0.15, -3.49))[:6 if rich else 0]:
        p.lump(name, "site", "larch-d", (x - 0.06, x + 0.06), (0, 0.6), (z - 0.06, z + 0.06), role="body", ease=0.02)
    treads = ((0.0, 0.33, 1.73), (0.33, 0.66, 1.15), (0.66, 0.98, 0.57)) if not rich else ((0.0, 0.16, 1.73), (0.16, 0.33, 1.44), (0.33, 0.49, 1.15), (0.49, 0.66, 0.86), (0.66, 0.82, 0.57), (0.82, 0.98, 0.28))
    for i, (y0, y1, run) in enumerate(treads):
        p.lump(f"step-east-{i + 1}", "site", "larch", (4.0, 4.0 + run), (y0, y1), (-1.5, 1.5), role="body", ease=0.02)
        p.lump(f"step-south-{i + 1}", "site", "larch", (-2.5, 0.5), (y0, y1), (-8.0 - run, -8.0), role="body", ease=0.02)
    p.lump("podium", "site", "stone", (-10.9, -9.0), (0, 1.0), (5, 7), role="body", ease=0.03)
    p.lump("podium-step-a", "site", "stone", (-11.4, -10.9), (0, 0.67), (5, 7), role="body", ease=0.03)
    p.lump("podium-step-b", "site", "stone", (-11.9, -11.4), (0, 0.33), (5, 7), role="body", ease=0.03)
    if rich: p.lump("heat-pump", "site", "steel", (-9.55, -9.1), (0.1, 1.05), (-1.1, 0.0), role="body", ease=0.04)
    p.lump("hatch-upstand", "house", "alu", (-0.05, 4.05), (4.6, 4.7), (6.35, 7.6), role="body", ease=0.02)
    p.lid("hatch", "hatch-lid", "glass", (0.0, 4.0), (6.4, 7.55), 4.7, proud=0.17, thick=0.17, solid="glazing")
    if rich:
        p.lump("pipe-foot", "site", "deep", (8.97, 9.33), (0, 0.04), (0.52, 0.88), role="body", ease=0.01)
        p.lid("hatch-glint", "hatch-lid", "glint", (2.3, 3.94), (6.46, 7.2), 4.87, proud=0.02, thick=0.04)
        p.lid("roof-light", "house", "render", (-7.6, -4.2), (4.6, 6.9), 4.67, proud=0.02, thick=0.05, solid="detail")
    words = lambda a, b: a if rich else b
    if not rich: p.leave({"model": "wing-glint bar-glint"})
    p.finish(
        {"essence": ("A white house in watercolour: walls are bare paper inside a light, wavering pencil line, their east ends and the soffit of the bridge carry a grey second wash, the recessed plinth is a dark neutral band with a cool blue touch where the bridge leaves it. Glass is a pale ultramarine pad with a deep reflection low on the right and a slip of paper as the light; the four small windows of the bridge wall are deep blue touches. The loggia at the tip is a blue field behind its glass plate, shaded cool under its roof. The veranda and its steps are sienna, the pipe is one stroke of yellow ochre that rises in an arc at the tip and rings the roof balcony; the site is a granulated sienna block with a darker stratum and a green lawn edge.", "Ein weisses Haus im Aquarell: die Wände sind blankes Papier in einer leichten, schwankenden Bleistiftlinie, ihre Ostenden und die Untersicht der Brücke tragen eine graue zweite Lavierung, der zurückgesetzte Sockel ist ein dunkles neutrales Band mit einem kühlen blauen Tupfer, wo die Brücke ihn verlässt. Glas ist ein helles Ultramarinfeld mit einer tiefen Spiegelung unten rechts und einem Streifen Papier als Licht; die vier kleinen Fenster der Brückenwand sind tiefblaue Tupfer. Die Loggia an der Spitze ist ein blaues Feld hinter ihrer Glasplatte, unter ihrem Dach kühl verschattet. Veranda und Treppen sind Siena, das Rohr ist ein Strich gelber Ocker, der an der Spitze im Bogen aufsteigt und den Dachbalkon umläuft; das Grundstück ist ein granulierter Siena-Block mit dunklerer Schicht und grünem Rasenrand."),
         "proportions": ("Site block 32 x 28 x 2 m; floor at 1.0 m, walls to 4.65 m, cantilever 5 m long with its parapet at 4.3 m and the north guard at 5.23 m; glass front 5.7 x 2.7 m set back 1.5 m; pipe 0.17 m thick; edges sway by 8 to 20 mm.", "Geländeblock 32 x 28 x 2 m; Boden auf 1,0 m, Wände bis 4,65 m, Auskragung 5 m lang mit Attika auf 4,3 m und Nordbrüstung auf 5,23 m; Glasfront 5,7 x 2,7 m, 1,5 m zurückgesetzt; Rohr 0,17 m dick; Kanten schwanken um 8 bis 20 mm."),
         "simplified": (words("Wall build-ups are one wash; frames are single pencil strokes; deck boards and treads are a few graphite lines; the roof is one granulated field with one shade and one paper light.", "As 1:50 with fewer strokes: two tread lines per stair, three board lines, one mullion per pane, reflections only on the large panes."), words("Wandaufbauten sind eine Lavierung; Rahmen sind einzelne Bleistiftstriche; Deckbretter und Stufen sind wenige Graphitlinien; das Dach ist ein granuliertes Feld mit einem Schatten und einem Papierlicht.", "Wie 1:50 mit weniger Strichen: zwei Stufenlinien je Treppe, drei Brettlinien, eine Sprosse je Scheibe, Spiegelungen nur auf den grossen Scheiben.")),
         "omitted": (words("Joists and beams of the deck, glazing beads, door (west), west and north windows (not seen in these views), pipe fin plate.", "Deck joists, beams and posts, heat pump, blades of grass, paper lights of the small panes, pipe plates, door and windows of west and north."), words("Balken und Träger des Decks, Glasleisten, Tür (West), West- und Nordfenster (in diesen Ansichten nicht sichtbar), Rohrlasche.", "Balken, Träger und Pfosten des Decks, Wärmepumpe, Grashalme, Papierlichter der kleinen Scheiben, Rohrplatten, Tür und Fenster in West und Nord."))},
        {"essence": ("Soft blocks: wing and bar in paper white on two dark plinth blocks, the cantilever as a room block with an open loggia frame at its end, the glass front set back behind the railing plate. Second washes are thin bodies proud of their first wash: grey on the east ends, on the lower right of the roofs and under the soffit, sienna on the deck along the walls. Panes stand 30 mm proud with a deep reflection body on the large ones; the bridge windows are deep blue pads on both bridge walls. The pipe is one soft line; steps are soft treads.", "Weiche Blöcke: Flügel und Riegel in Papierweiss auf zwei dunklen Sockelblöcken, die Auskragung als Raumblock mit offenem Loggiarahmen am Ende, die Glasfront hinter der Brüstungsplatte zurückgesetzt. Zweite Lavierungen sind dünne Körper vor ihrer ersten: grau an den Ostenden, rechts unten auf den Dächern und unter der Untersicht, Siena auf dem Deck entlang der Wände. Scheiben stehen 30 mm vor, die grossen mit einem tiefen Spiegelkörper; die Brückenfenster sind tiefblaue Felder auf beiden Brückenwänden. Das Rohr ist eine weiche Linie; Treppen sind weiche Stufen."),
         "proportions": ("As the drawing of this scale; panes 80 mm thick and 30 mm proud, second-wash bodies 12 to 20 mm proud, block edges eased by 20 to 50 mm.", "Wie die Zeichnung dieses Massstabs; Scheiben 80 mm dick und 30 mm vorstehend, Körper der zweiten Lavierung 12 bis 20 mm vorstehend, Blockkanten um 20 bis 50 mm gerundet."),
         "simplified": (words("Six soft treads per stair; roofs are lids without parapet relief; the loggia frame is four soft bars.", "Three soft treads per stair; roofs are lids without parapet relief; the loggia frame is four soft bars."), words("Sechs weiche Stufen je Treppe; Dächer sind Deckel ohne Attikarelief; der Loggiarahmen besteht aus vier weichen Balken.", "Drei weiche Stufen je Treppe; Dächer sind Deckel ohne Attikarelief; der Loggiarahmen besteht aus vier weichen Balken.")),
         "omitted": ("Graphite strokes as bodies, deck joists, glazing frames, pipe fin plate.", "Graphitstriche als Körper, Deckbalken, Verglasungsrahmen, Rohrlasche.")},
        NOTES)


def s50(): fine(50)


def s100(): fine(100)


if __name__ == "__main__":
    wanted = sys.argv[1:] or ["50", "100", "200", "500"]
    for scale in wanted: globals()["s" + scale]()
