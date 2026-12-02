"""🎨 A brick wall carries twelve centimetres of external insulation."""
from garden import draw

PALETTE = {
    "lime": ("lime-plaster", "paper", .8),
    "brick": ("solid-brick", "burnt-sienna-pale", .8),
    "mortar": ("masonry-mortar", "neutral-tint-pale", .8),
    "wool": ("mineral-wool", "yellow-ochre-pale", .8),
    "coat": ("mineral-render", "paper", .8),
    "glue": ("etics-adhesive", "neutral-tint", .8),
}


def scale50(p):
    p.cloud("lime", "root", "lime", 4, (0.0075, 0, 0, 0.0075, 0.5, 16), (0.0075, 1, 0, 0.0075, 0.5, 16))
    p.cloud("brickwork", "root", "brick", 3, (0.1975, 0, 0, 0.1825, 0.5, 16), (0.1975, 1, 0, 0.1825, 0.5, 16))
    p.cloud("bond-coat", "root", "glue", 4, (0.385, 0, 0, 0.005, 0.5, 16), (0.385, 1, 0, 0.005, 0.5, 16))
    p.cloud("outer-wool", "root", "wool", 4, (0.45, 0, 0, 0.06, 0.5, 16), (0.45, 1, 0, 0.06, 0.5, 16))
    p.cloud("finish", "root", "coat", 5, (0.52, 0, 0, 0.01, 0.5, 16), (0.52, 1, 0, 0.01, 0.5, 16))
    p.cloud("bed78", "root", "mortar", 5, (0.1975, 0.078, 0, 0.1825, 0.502, 16), (0.1975, 0.085, 0, 0.1825, 0.502, 16))
    p.cloud("bed161", "root", "mortar", 5, (0.1975, 0.161, 0, 0.1825, 0.502, 16), (0.1975, 0.168, 0, 0.1825, 0.502, 16))
    p.cloud("bed245", "root", "mortar", 5, (0.1975, 0.245, 0, 0.1825, 0.502, 16), (0.1975, 0.252, 0, 0.1825, 0.502, 16))
    p.cloud("bed329", "root", "mortar", 5, (0.1975, 0.329, 0, 0.1825, 0.502, 16), (0.1975, 0.336, 0, 0.1825, 0.502, 16))
    p.cloud("bed412", "root", "mortar", 5, (0.1975, 0.412, 0, 0.1825, 0.502, 16), (0.1975, 0.419, 0, 0.1825, 0.502, 16))
    p.cloud("bed496", "root", "mortar", 5, (0.1975, 0.496, 0, 0.1825, 0.502, 16), (0.1975, 0.503, 0, 0.1825, 0.502, 16))
    p.cloud("bed580", "root", "mortar", 5, (0.1975, 0.58, 0, 0.1825, 0.502, 16), (0.1975, 0.587, 0, 0.1825, 0.502, 16))
    p.cloud("bed664", "root", "mortar", 5, (0.1975, 0.664, 0, 0.1825, 0.502, 16), (0.1975, 0.671, 0, 0.1825, 0.502, 16))
    p.cloud("bed748", "root", "mortar", 5, (0.1975, 0.748, 0, 0.1825, 0.502, 16), (0.1975, 0.755, 0, 0.1825, 0.502, 16))
    p.cloud("bed832", "root", "mortar", 5, (0.1975, 0.832, 0, 0.1825, 0.502, 16), (0.1975, 0.839, 0, 0.1825, 0.502, 16))
    p.cloud("bed916", "root", "mortar", 5, (0.1975, 0.916, 0, 0.1825, 0.502, 16), (0.1975, 0.923, 0, 0.1825, 0.502, 16))
    p.cloud("joint-a", "root", "mortar", 5, (0.1335, 0.087, 0, 0.0035, 0.502, 16), (0.1335, 0.157, 0, 0.0035, 0.502, 16))
    p.cloud("joint-b", "root", "mortar", 5, (0.2635, 0.255, 0, 0.0035, 0.502, 16), (0.2635, 0.325, 0, 0.0035, 0.502, 16))
    p.cloud("joint-c", "root", "mortar", 5, (0.1335, 0.422, 0, 0.0035, 0.502, 16), (0.1335, 0.492, 0, 0.0035, 0.502, 16))
    p.cloud("joint-d", "root", "mortar", 5, (0.2635, 0.591, 0, 0.0035, 0.502, 16), (0.2635, 0.661, 0, 0.0035, 0.502, 16))
    p.cloud("joint-e", "root", "mortar", 5, (0.1335, 0.758, 0, 0.0035, 0.502, 16), (0.1335, 0.828, 0, 0.0035, 0.502, 16))


def scale100(p):
    p.cloud("lime", "root", "lime", 4, (0.0075, 0, 0, 0.0075, 0.5, 16), (0.0075, 1, 0, 0.0075, 0.5, 16))
    p.cloud("brickwork", "root", "brick", 3, (0.1975, 0, 0, 0.1825, 0.5, 16), (0.1975, 1, 0, 0.1825, 0.5, 16))
    p.cloud("bond-coat", "root", "glue", 4, (0.385, 0, 0, 0.005, 0.5, 16), (0.385, 1, 0, 0.005, 0.5, 16))
    p.cloud("outer-wool", "root", "wool", 4, (0.45, 0, 0, 0.06, 0.5, 16), (0.45, 1, 0, 0.06, 0.5, 16))
    p.cloud("finish", "root", "coat", 5, (0.52, 0, 0, 0.01, 0.5, 16), (0.52, 1, 0, 0.01, 0.5, 16))
    p.cloud("bed160", "root", "mortar", 5, (0.1975, 0.16, 0, 0.1825, 0.502, 16), (0.1975, 0.167, 0, 0.1825, 0.502, 16))
    p.cloud("bed330", "root", "mortar", 5, (0.1975, 0.33, 0, 0.1825, 0.502, 16), (0.1975, 0.337, 0, 0.1825, 0.502, 16))
    p.cloud("bed500", "root", "mortar", 5, (0.1975, 0.5, 0, 0.1825, 0.502, 16), (0.1975, 0.507, 0, 0.1825, 0.502, 16))
    p.cloud("bed660", "root", "mortar", 5, (0.1975, 0.66, 0, 0.1825, 0.502, 16), (0.1975, 0.667, 0, 0.1825, 0.502, 16))
    p.cloud("bed830", "root", "mortar", 5, (0.1975, 0.83, 0, 0.1825, 0.502, 16), (0.1975, 0.837, 0, 0.1825, 0.502, 16))
    p.cloud("joint-a", "root", "mortar", 5, (0.1335, 0.087, 0, 0.0035, 0.502, 16), (0.1335, 0.157, 0, 0.0035, 0.502, 16))
    p.cloud("joint-b", "root", "mortar", 5, (0.2635, 0.255, 0, 0.0035, 0.502, 16), (0.2635, 0.325, 0, 0.0035, 0.502, 16))
    p.cloud("joint-c", "root", "mortar", 5, (0.1335, 0.422, 0, 0.0035, 0.502, 16), (0.1335, 0.492, 0, 0.0035, 0.502, 16))
    p.cloud("joint-d", "root", "mortar", 5, (0.2635, 0.591, 0, 0.0035, 0.502, 16), (0.2635, 0.661, 0, 0.0035, 0.502, 16))
    p.cloud("joint-e", "root", "mortar", 5, (0.1335, 0.758, 0, 0.0035, 0.502, 16), (0.1335, 0.828, 0, 0.0035, 0.502, 16))


def scale200(p):
    p.cloud("lime", "root", "lime", 4, (0.0075, 0, 0, 0.0075, 0.5, 16), (0.0075, 1, 0, 0.0075, 0.5, 16))
    p.cloud("brickwork", "root", "brick", 3, (0.1975, 0, 0, 0.1825, 0.5, 16), (0.1975, 1, 0, 0.1825, 0.5, 16))
    p.cloud("bond-coat", "root", "glue", 4, (0.385, 0, 0, 0.005, 0.5, 16), (0.385, 1, 0, 0.005, 0.5, 16))
    p.cloud("outer-wool", "root", "wool", 4, (0.45, 0, 0, 0.06, 0.5, 16), (0.45, 1, 0, 0.06, 0.5, 16))
    p.cloud("finish", "root", "coat", 5, (0.52, 0, 0, 0.01, 0.5, 16), (0.52, 1, 0, 0.01, 0.5, 16))
    p.cloud("bed245", "root", "mortar", 5, (0.1975, 0.245, 0, 0.1825, 0.502, 16), (0.1975, 0.252, 0, 0.1825, 0.502, 16))
    p.cloud("bed500", "root", "mortar", 5, (0.1975, 0.5, 0, 0.1825, 0.502, 16), (0.1975, 0.507, 0, 0.1825, 0.502, 16))
    p.cloud("bed750", "root", "mortar", 5, (0.1975, 0.75, 0, 0.1825, 0.502, 16), (0.1975, 0.757, 0, 0.1825, 0.502, 16))


def scale500(p):
    p.cloud("lime", "root", "lime", 4, (0.0075, 0, 0, 0.0075, 0.5, 16), (0.0075, 1, 0, 0.0075, 0.5, 16))
    p.cloud("brickwork", "root", "brick", 3, (0.1975, 0, 0, 0.1825, 0.5, 16), (0.1975, 1, 0, 0.1825, 0.5, 16))
    p.cloud("bond-coat", "root", "glue", 4, (0.385, 0, 0, 0.005, 0.5, 16), (0.385, 1, 0, 0.005, 0.5, 16))
    p.cloud("outer-wool", "root", "wool", 4, (0.45, 0, 0, 0.06, 0.5, 16), (0.45, 1, 0, 0.06, 0.5, 16))
    p.cloud("finish", "root", "coat", 5, (0.52, 0, 0, 0.01, 0.5, 16), (0.52, 1, 0, 0.01, 0.5, 16))


draw("🧱️components/etics-brick-wall-12", "root", PALETTE, [["A brick wall carries twelve centimetres of external insulation","Eine Ziegelwand trägt zwölf Zentimeter Außendämmung"],["The wool is one third the thickness of the masonry","Die Dämmung ist rund ein Drittel so dick wie das Mauerwerk"]], [
    (50, scale50, [0.265,0,0.265,0.5,0.005], ["Alternating brick cuts","Wechselnde Ziegelschnitte"], ["Aggregate is absorbed into the plaster wash","Die Körnung geht in der Putzlasur auf"]),
    (100, scale100, [0.265,0,0.265,0.5,0.005], ["Five visible bed joints","Fünf sichtbare Lagerfugen"], ["Aggregate is absorbed into the plaster wash","Die Körnung geht in der Putzlasur auf"]),
    (200, scale200, [0.265,0,0.265,0.5,0.005], ["Three masonry bands","Drei Mauerwerksbänder"], ["Aggregate is absorbed into the plaster wash","Die Körnung geht in der Putzlasur auf"]),
    (500, scale500, [0.265,0,0.265,0.5,0.005], ["A single red clay layer","Eine rote Tonschicht"], ["Aggregate is absorbed into the plaster wash","Die Körnung geht in der Putzlasur auf"]),
])
