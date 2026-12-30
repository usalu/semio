"""🪟 Aquarell sheets of the reclaimed insulating glass on its A-frame (🧱️components/reclaimed-glazing-rack): four scales, each drawn for itself."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, cut, text
from garden import Garden

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/reclaimed-glazing-rack", "rack"
STEEL, GLASS, SEAL, SILICONE, RUBBER, PINE, BLOCK, STRAP = "rack-steel", "float-glass", "edge-seal", "sealant-remnant", "epdm-rubber", "frame-timber", "setting-block", "strap-polyester"
INK = {
    "paint": (STEEL, "sap-green-pale", .88), "paint2": (STEEL, "sap-green", .66), "rust": (STEEL, "burnt-sienna", .65), "pit": (STEEL, "sepia", .5), "bare": (STEEL, "paper", .95),
    "rubber": (RUBBER, "neutral-tint", .5),
    "stack": (GLASS, "ultramarine-pale", .72), "pane": (GLASS, "paper", .95), "sky": (GLASS, "ultramarine-pale", .75), "deep": (GLASS, "ultramarine", .6), "cool": (GLASS, "shadow-blue", .7), "dirt": (GLASS, "yellow-ochre-pale", .9),
    "seal": (SEAL, "neutral-tint", .55), "silicone": (SILICONE, "neutral-tint", .6), "pencil": (GLASS, "graphite", .35),
    "pine": (PINE, "yellow-ochre-pale", .88), "pine2": (PINE, "yellow-ochre", .66), "primer": (PINE, "paper", .95), "pencil-pine": (PINE, "graphite", .35),
    "block": (BLOCK, "sepia", .5), "strap": (STRAP, "alizarin", .62),
}
NOTES = text(
    "Ten reclaimed insulating glass units on a steel A-frame, painted wet: the rack is chipped green paint with sienna rust, the strapped packs are a pale ultramarine wash ruled by the dark brush lines of the edge seals, "
    "the loose tenth unit is bare paper with a slim reflection, its silicone remnant, dirt lines and label trace, two faded red straps hold each side, and the pine frame it will go into lies in ochre on the ground.",
    "Zehn wiederverwendete Isolierglaseinheiten auf einem Glasbock aus Stahl, nass gemalt: der Bock trägt abgeplatzten grünen Lack mit Rost in Siena, die verzurrten Pakete sind eine helle Lavierung in Ultramarin "
    "mit den dunklen Pinsellinien der Randverbünde, die lose zehnte Einheit ist blankes Papier mit schmaler Spiegelung, Silikonrest, Schmutzlinien und Etikettenspur, zwei ausgeblichene rote Gurte halten jede Seite, "
    "und der Kiefernrahmen, in den sie kommt, liegt ockerfarben am Boden.")


def loft(p, id, bone, ink, z, sections, **more):
    """🫧 A soft body along its bone (u, v, w, half depth, half width[, exponent]) in an ink of the palette, the same in drawing and model."""
    material, swatch, tone = INK[ink]
    p.soft(id, bone, sections, swatch, material, tone, z, **{"flow": 2, "cap": (0.003, 0.003), **more})


def touch(p, id, bone, ink, z, sections, **more):
    """🌊 A second wash without a line, lying as a flat lens on the form."""
    loft(p, id, bone, ink, z, sections, line=False, **more)


def line(p, id, bone, ink, z, points, role="body", **more):
    """🖌️ One brush line, board or pencil stroke through bone-frame points (u, v, w, half extents across the path[, exponent])."""
    material, swatch, tone = INK[ink]
    p.tube(id, bone, points, swatch, material, tone, z, role=role, tips=False, **more)


def hide(p, view, *ids):
    """🙈 Takes bodies out of the one view in which another part covers them completely in every pose."""
    p.s.views[view] = [shape for shape in p.s.views[view] if shape["id"] not in ids]


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.12, 0.0), (0.5, 0.004), (1.2, 0.0), (2.3, 0.005), (3.3, 0.0), (3.42, -0.018), (2.5, -0.032), (1.5, -0.026), (0.5, -0.034), (-0.06, -0.02)])
    s.ground(F_, "ground", ROOT, [(-0.74, 0.0), (-0.2, 0.005), (0.4, 0.004), (0.76, 0.0), (0.86, -0.018), (0.4, -0.032), (-0.3, -0.028), (-0.7, -0.02)])
    s.ground(P_, "ground", ROOT, [(0.1, -0.635), (0.46, -0.642), (0.8, -0.636), (0.97, -0.645), (0.9, -0.692), (0.66, -0.728), (0.36, -0.72), (0.17, -0.695)])
    s.ground(P_, "ground-foot", "frame-travel", [(1.035, -0.69), (1.25, -0.694), (1.55, -0.69), (1.84, -0.7), (1.66, -0.732), (1.36, -0.766), (1.14, -0.758), (1.05, -0.73)])
    s.ground(P_, "ground-frame", "frame", [(3.262, -0.655), (3.268, -0.2), (3.274, 0.36), (3.3, 0.05), (3.322, -0.36), (3.31, -0.6)])
    for side, w in (("right", -0.6), ("left", 0.6)):
        d = -1 if w < 0 else 1
        loft(p, f"runner-{side}", "rack", "paint", (4, 1.5, 1), [(0.0, 0.0495, w, 0.0495, 0.025, 8), (0.2, 0.041, w + 0.001, 0.041, 0.0255, 8), (0.55, 0.0405, w - 0.001, 0.0405, 0.025, 8), (0.9, 0.041, w + 0.001, 0.041, 0.0255, 8), (1.1, 0.0495, w, 0.0495, 0.025, 8)])
        p.cloud(f"post-front-{side}", "rack", "paint", (4.2, 2, 3.4), (0.927, 0.084, w, 0.0255, 0.024, 7), (0.886, 0.55, w + 0.002, 0.0245, 0.025, 7), (0.836, 1.1, w - 0.001, 0.0255, 0.0245, 7), (0.7645, 1.942, w, 0.025, 0.024, 7))
        p.cloud(f"post-back-{side}", "rack", "paint", (4.2, 1.8, 3.4), (0.173, 0.084, w, 0.0255, 0.024, 7), (0.2155, 0.55, w - 0.001, 0.025, 0.025, 7), (0.2625, 1.1, w + 0.002, 0.0245, 0.0245, 7), (0.3355, 1.942, w, 0.025, 0.024, 7))
        p.cloud(f"post-rubber-front-{side}", "rack", "rubber", (4.3, 2.2, 3.5), (0.9545, 0.152, w, 0.0075, 0.0245, 5), (0.912, 0.62, w, 0.0085, 0.025, 5), (0.8685, 1.12, w, 0.0075, 0.0245, 5), (0.797, 1.944, w, 0.0075, 0.0245, 5))
        p.cloud(f"post-rubber-back-{side}", "rack", "rubber", (4.3, 1.7, 3.5), (0.1455, 0.152, w, 0.0075, 0.0245, 5), (0.188, 0.62, w, 0.0075, 0.025, 5), (0.2315, 1.12, w, 0.0085, 0.0245, 5), (0.303, 1.944, w, 0.0075, 0.0245, 5))
        loft(p, f"mid-tie-{side}", "rack", "paint", (4.1, 1.6, 3.2), [(0.29, 1.068, w, 0.0245, 0.0245, 7), (0.55, 1.064, w + 0.001, 0.0245, 0.025, 7), (0.81, 1.068, w, 0.0245, 0.0245, 7)])
        loft(p, f"head-tie-{side}", "rack", "paint", (4.1, 1.6, 4.2), [(0.36, 1.915, w, 0.0245, 0.0245, 7), (0.55, 1.912, w - 0.001, 0.0245, 0.025, 7), (0.74, 1.915, w, 0.0245, 0.0245, 7)])
        o = w + d * 0.0245
        touch(p, f"runner-shade-{side}", "rack", "paint2", (4.5, 1.55, 1.1), [(0.5, 0.012, o, 0.007, 0.003), (0.72, 0.018, o, 0.013, 0.004), (0.93, 0.024, o, 0.019, 0.004), (1.06, 0.03, o, 0.021, 0.003)])
        touch(p, f"runner-rust-{side}", "rack", "rust", (4.6, 1.6, 1.2), [(0.012, 0.03, o, 0.016, 0.003), (0.04, 0.036, o, 0.026, 0.004), (0.09, 0.022, o, 0.015, 0.004), (0.15, 0.014, o, 0.006, 0.003)])
        p.cloud(f"post-front-shade-{side}", "rack", "paint2", (4.5, 2.1, 3.45), (0.932, 0.14, o, 0.013, 0.003), (0.91, 0.4, o, 0.014, 0.004), (0.878, 0.76, o, 0.012, 0.004), (0.852, 1.04, o, 0.006, 0.003))
        p.cloud(f"post-back-shade-{side}", "rack", "paint2", (4.5, 1.9, 3.45), (0.185, 0.1, o, 0.01, 0.003), (0.21, 0.3, o, 0.013, 0.004), (0.234, 0.6, o, 0.009, 0.004), (0.25, 0.78, o, 0.005, 0.003))
        touch(p, f"head-tie-rust-{side}", "rack", "rust", (4.6, 1.65, 4.25), [(0.6, 1.91, o, 0.008, 0.003), (0.65, 1.913, o, 0.017, 0.004), (0.7, 1.908, o, 0.013, 0.004), (0.72, 1.9, o, 0.006, 0.003)])
        touch(p, f"mid-tie-rust-{side}", "rack", "rust", (4.6, 1.65, 3.25), [(0.32, 1.06, o, 0.012, 0.003), (0.36, 1.062, o, 0.017, 0.004), (0.43, 1.055, o, 0.008, 0.003)])
        p.cloud(f"post-chip-{side}", "rack", "bare", (4.6, 2.12, 3.46), (0.2405, 0.86, o, 0.005, 0.003), (0.2465, 0.9, o, 0.0125, 0.004), (0.253, 0.95, o, 0.009, 0.004), (0.255, 0.975, o, 0.004, 0.003))
    touch(p, "runner-pit", "rack", "pit", (4.7, 1.62, 1.25), [(0.03, 0.02, -0.6265, 0.007, 0.003), (0.05, 0.022, -0.6265, 0.011, 0.003), (0.074, 0.017, -0.6265, 0.006, 0.003)])
    line(p, "base-tube", "rack", "paint", (1, 1.2, 0.9), [(0.55, 0.03, -0.575, 0.029, 0.029, 7), (0.552, 0.03, 0.1, 0.03, 0.03, 7), (0.55, 0.03, 0.575, 0.029, 0.029, 7)])
    line(p, "base-shade", "rack", "paint2", (1.1, 1.25, 0.95), [(0.565, 0.034, -0.3, 0.007, 0.024), (0.572, 0.033, 0.15, 0.011, 0.026), (0.566, 0.034, 0.54, 0.007, 0.024)], line=False)
    line(p, "top-tube", "rack", "paint", (1, 1.2, 4), [(0.55, 1.915, -0.575, 0.0245, 0.0245, 7), (0.548, 1.912, 0.0, 0.025, 0.025, 7), (0.55, 1.915, 0.575, 0.0245, 0.0245, 7)])
    line(p, "top-tube-shade", "rack", "paint2", (1.1, 1.25, 4.05), [(0.561, 1.917, -0.5, 0.008, 0.0235), (0.564, 1.915, -0.25, 0.0105, 0.0245), (0.562, 1.917, 0.02, 0.006, 0.0235)], line=False)
    line(p, "top-tube-rust", "rack", "rust", (1.1, 1.25, 4.1), [(0.545, 1.921, 0.2, 0.008, 0.0195), (0.551, 1.921, 0.26, 0.016, 0.0205), (0.547, 1.921, 0.35, 0.01, 0.0195)], line=False)
    for name, x in (("front", 1.0245), ("back", 0.0755)):
        z = (4.05, 3.6, 2) if name == "front" else (4.05, 1, 2)
        out = 1 if name == "front" else -1
        line(p, f"seat-{name}", "rack", "paint", z, [(x, 0.117, -0.625, 0.075, 0.025, 8), (x + 0.0015, 0.1165, 0.0, 0.0755, 0.0255, 8), (x, 0.117, 0.625, 0.075, 0.025, 8)])
        line(p, f"seat-rubber-{name}", "rack", "rubber", (z[0] + 0.02, z[1] + 0.02, 2.1), [(x + out * 0.004, 0.15, -0.624, 0.067, 0.0085, 5), (x + out * 0.004, 0.151, 0.1, 0.068, 0.009, 5), (x + out * 0.004, 0.15, 0.624, 0.067, 0.0085, 5)])
        line(p, f"seat-shade-{name}", "rack", "paint2", (z[0] - 0.02, z[1] + 0.05, 2.05), [(x + out * 0.0745, 0.103, -0.05, 0.003, 0.006), (x + out * 0.0745, 0.106, 0.25, 0.004, 0.012), (x + out * 0.0745, 0.108, 0.6, 0.003, 0.014)], line=False)
        line(p, f"seat-rust-{name}", "rack", "rust", (z[0] - 0.02, z[1] + 0.06, 2.06), [(x + out * 0.075, 0.1, 0.17, 0.003, 0.006), (x + out * 0.075, 0.107, 0.22, 0.004, 0.014), (x + out * 0.075, 0.102, 0.3, 0.003, 0.007)], line=False)
        line(p, f"seat-chip-{name}", "rack", "bare", (z[0] - 0.02, z[1] + 0.06, 2.06), [(x + out * 0.075, 0.127, -0.43, 0.003, 0.005), (x + out * 0.075, 0.124, -0.36, 0.004, 0.011), (x + out * 0.075, 0.128, -0.28, 0.003, 0.005)], line=False)
        for level, y, xr in (("low", 0.647, 0.8822), ("high", 1.643, 0.7952)):
            x_ = xr if name == "front" else 1.1 - xr
            line(p, f"rail-{level}-{name}", "rack", "paint", (1, 1, 3.1), [(x_, y, -0.575, 0.0195, 0.0195, 7), (x_, y - 0.003, 0.0, 0.02, 0.02, 7), (x_, y, 0.575, 0.0195, 0.0195, 7)])
    hide(p, E_, *[f"{part}-left" for part in ("runner", "post-front", "post-back", "post-rubber-front", "post-rubber-back", "mid-tie", "head-tie", "runner-shade", "runner-rust", "post-front-shade", "post-back-shade", "head-tie-rust", "mid-tie-rust", "post-chip")],
         "base-tube", "base-shade", "top-tube", "top-tube-shade", "top-tube-rust", *[f"rail-{level}-{name}" for level in ("low", "high") for name in ("front", "back")], *[f"seat-{t}-{name}" for t in ("shade", "rust", "chip") for name in ("front", "back")])
    hide(p, F_, *[f"{part}-{side}" for side in ("left", "right") for part in ("post-back", "post-rubber-back", "mid-tie", "head-tie", "runner-shade", "post-front-shade", "post-back-shade", "head-tie-rust", "mid-tie-rust", "post-chip", "runner-rust")],
         "runner-pit", "top-tube", "top-tube-shade", "top-tube-rust", "seat-back", "seat-rubber-back", "seat-shade-back", "seat-rust-back", "seat-chip-back", *[f"rail-{level}-{name}" for level in ("low", "high") for name in ("front", "back")])
    hide(p, P_, "post-rubber-front-right", "post-rubber-front-left", "post-rubber-back-right", "post-rubber-back-left", "mid-tie-rust-left", "mid-tie-rust-right", "base-tube", "base-shade")
    s.pencil(E_, "weld-front", "rack", [(0.898, 0.092), (0.915, 0.088), (0.945, 0.094)], 4.8)
    s.pencil(E_, "weld-back", "rack", [(0.155, 0.094), (0.18, 0.088), (0.203, 0.092)], 4.8)
    s.pencil(E_, "post-dent", "rack", [(0.826, 1.42), (0.812, 1.46), (0.82, 1.51)], 4.8)

    loft(p, "pack-front", "pack-front", "stack", (3, 3, 5), [(0.0, -0.051, 0.0, 0.051, 0.6, 14), (0.7, -0.0515, 0.001, 0.0515, 0.5995, 14), (1.4, -0.0505, -0.001, 0.051, 0.6, 14), (2.0, -0.051, 0.0, 0.051, 0.599, 14)])
    loft(p, "pack-back", "pack-back", "stack", (3, 1.1, 5), [(0.0, 0.064, 0.0, 0.064, 0.6, 14), (0.6, 0.0645, -0.001, 0.0645, 0.5995, 14), (1.3, 0.0635, 0.001, 0.064, 0.6, 14), (2.0, 0.064, 0.0, 0.064, 0.599, 14)])
    for k, (v, bow) in enumerate(((-0.013, 0.001), (-0.039, -0.001), (-0.065, 0.0012), (-0.091, -0.0008))):
        touch(p, f"seal-front-{k}", "pack-front", "seal", (3.2, 3, 5), [(0.001, v, 0.0, 0.0065, 0.602, 14), (0.9, v + bow, 0.0, 0.0072, 0.6025, 14), (2.001, v, 0.0, 0.0065, 0.602, 14)], views=(E_,))
        line(p, f"seal-top-front-{k}", "pack-front", "seal", 5.2, [(1.998, v, -0.598, 0.004, 0.0065), (1.999, v + bow, 0.1, 0.004, 0.0075), (1.998, v, 0.598, 0.004, 0.0065)], line=False, solid=False, views=(P_,))
    for k, (v, bow) in enumerate(((0.013, -0.001), (0.039, 0.0012), (0.064, -0.0008), (0.09, 0.001), (0.116, -0.001))):
        touch(p, f"seal-back-{k}", "pack-back", "seal", (3.2, 1.1, 5), [(0.001, v, 0.0, 0.0065, 0.602, 14), (1.1, v + bow, 0.0, 0.0072, 0.6025, 14), (2.001, v, 0.0, 0.0065, 0.602, 14)], views=(E_,))
        line(p, f"seal-top-back-{k}", "pack-back", "seal", 5.2, [(1.998, v, -0.598, 0.004, 0.0065), (1.999, v + bow, -0.1, 0.004, 0.0075), (1.998, v, 0.598, 0.004, 0.0065)], line=False, solid=False, views=(P_,))
    touch(p, "pack-front-light", "pack-front", "pane", (2.9, 3.2, 5.1), [(0.5, -0.102, -0.32, 0.003, 0.02), (0.85, -0.103, -0.2, 0.003, 0.075), (1.3, -0.103, 0.0, 0.003, 0.09), (1.72, -0.102, 0.26, 0.003, 0.03)], views=(F_, P_))
    touch(p, "pack-front-deep", "pack-front", "deep", (2.9, 3.3, 5.1), [(0.16, -0.102, 0.2, 0.003, 0.01), (0.34, -0.103, 0.32, 0.003, 0.03), (0.62, -0.103, 0.45, 0.003, 0.034), (0.98, -0.102, 0.53, 0.003, 0.012)], views=(F_, P_))
    touch(p, "pack-back-light", "pack-back", "pane", (2.9, 1, 5.1), [(0.36, 0.129, 0.36, 0.003, 0.024), (0.8, 0.13, 0.22, 0.003, 0.08), (1.2, 0.13, 0.02, 0.003, 0.075), (1.66, 0.129, -0.28, 0.003, 0.022)], views=(P_,))
    touch(p, "pack-back-deep", "pack-back", "deep", (2.9, 1, 5.1), [(0.12, 0.129, -0.18, 0.003, 0.01), (0.36, 0.13, -0.34, 0.003, 0.034), (0.7, 0.13, -0.46, 0.003, 0.03), (1.02, 0.129, -0.52, 0.003, 0.012)], views=(P_,))

    for bone, near, far, z in (("strap-front", 0.066, -0.1035, 4), ("strap-back", -0.066, 0.131, 1.2)):
        for k, (u, sag) in enumerate(((0.75, -0.006), (1.45, 0.005))):
            line(p, f"{bone}-out-{k}", bone, "strap", (6, z, 5.4), [(u, far, -0.628, 0.024, 0.003, 5), (u + sag, far, 0.05, 0.025, 0.003, 5), (u, far, 0.628, 0.024, 0.003, 5)], line=False, views=(F_, P_))
            line(p, f"{bone}-in-{k}", bone, "strap", (6, 1, 3), [(u, near, -0.628, 0.024, 0.003, 5), (u, near, 0.628, 0.024, 0.003, 5)], line=False, views=())
            for side, w in (("right", -0.628), ("left", 0.628)):
                line(p, f"{bone}-{side}-{k}", bone, "strap", (6, z, 5.3), [(u, near, w, 0.024, 0.004, 5), (u + sag * 0.6, (near + far) / 2, w, 0.0255, 0.004, 5), (u, far, w, 0.024, 0.004, 5)], line=False, views=(E_,) if w < 0 else ())
    s.pencil(E_, "ratchet-front", "strap-front", [(0.862, 0.912), (0.89, 0.918), (0.915, 0.908)], 6.4)
    s.pencil(E_, "ratchet-back", "strap-back", [(0.17, 1.588), (0.2, 1.6), (0.23, 1.594)], 6.4)

    for name in ("unit-paper", "unit-paper-2"):
        loft(p, name, "unit", "pane", 5.9, [(0.0, -0.012, 0.0, 0.012, 0.599, 14), (1.0, -0.012, 0.0, 0.012, 0.6, 14), (2.0, -0.012, 0.0, 0.012, 0.599, 14)], line=False, solid=False, views=(F_,))
    loft(p, "unit", "unit", "pane", (6.5, 6, 6), [(0.0, -0.012, 0.0, 0.012, 0.6, 14), (0.65, -0.0122, 0.001, 0.012, 0.5995, 14), (1.35, -0.0118, -0.001, 0.012, 0.6, 14), (2.0, -0.012, 0.0, 0.012, 0.599, 14)])
    touch(p, "unit-seal", "unit", "seal", (6.6, 6, 6), [(0.001, -0.012, 0.0, 0.007, 0.602, 14), (1.1, -0.0115, 0.0, 0.0075, 0.6025, 14), (2.001, -0.012, 0.0, 0.007, 0.602, 14)], views=(E_,))
    line(p, "unit-seal-top", "unit", "seal", 6.6, [(1.998, -0.012, -0.598, 0.004, 0.007), (1.999, -0.0115, 0.0, 0.004, 0.008), (1.998, -0.012, 0.598, 0.004, 0.007)], line=False, solid=False, views=(P_,))
    touch(p, "unit-sky", "unit", "sky", (6.4, 6.2, 6.1), [(0.4, -0.0245, -0.365, 0.003, 0.004), (0.5, -0.025, -0.335, 0.003, 0.026), (0.72, -0.025, -0.25, 0.003, 0.052), (1.08, -0.025, -0.08, 0.003, 0.07), (1.44, -0.025, 0.14, 0.003, 0.046), (1.64, -0.025, 0.275, 0.003, 0.02), (1.75, -0.0245, 0.35, 0.003, 0.003)], views=(F_, P_))
    touch(p, "unit-deep", "unit", "deep", (6.4, 6.3, 6.1), [(0.98, -0.0265, -0.03, 0.003, 0.008), (1.18, -0.027, 0.07, 0.003, 0.024), (1.42, -0.0265, 0.21, 0.003, 0.008)], views=(F_, P_))
    touch(p, "unit-cool", "unit", "cool", (6.4, 6.2, 6.1), [(0.05, -0.0245, 0.44, 0.003, 0.02), (0.075, -0.025, 0.45, 0.003, 0.095), (0.14, -0.025, 0.492, 0.003, 0.074), (0.27, -0.025, 0.528, 0.003, 0.043), (0.5, -0.025, 0.55, 0.003, 0.022), (0.86, -0.0245, 0.564, 0.003, 0.005)], views=(F_, P_))
    touch(p, "silicone-edge", "unit", "silicone", (6.7, 6.5, 6.2), [(0.35, -0.027, -0.588, 0.004, 0.006), (0.6, -0.028, -0.587, 0.004, 0.011), (0.95, -0.028, -0.589, 0.004, 0.008), (1.3, -0.028, -0.587, 0.004, 0.011), (1.55, -0.027, -0.588, 0.004, 0.006)])
    line(p, "silicone-top", "unit", "silicone", (6.7, 6.5, 6.2), [(1.986, -0.027, -0.5, 0.006, 0.004), (1.984, -0.028, -0.3, 0.01, 0.004), (1.987, -0.028, -0.1, 0.007, 0.004), (1.986, -0.027, 0.1, 0.005, 0.004)], line=False, views=(F_, P_))
    touch(p, "dirt-left", "unit", "dirt", (6.4, 6.4, 6.1), [(0.05, -0.0245, -0.56, 0.003, 0.012), (0.7, -0.025, -0.563, 0.003, 0.008), (1.5, -0.025, -0.56, 0.003, 0.011), (1.93, -0.0245, -0.562, 0.003, 0.006)], views=(F_,))
    line(p, "dirt-bottom", "unit", "dirt", (6.4, 6.4, 6.1), [(0.032, -0.0245, -0.55, 0.014, 0.003), (0.03, -0.025, -0.1, 0.009, 0.003), (0.034, -0.0245, 0.34, 0.013, 0.003)], line=False, views=(F_,))
    line(p, "label-trace", "unit", "dirt", (6.4, 6.4, 6.1), [(0.14, -0.0245, -0.5, 0.038, 0.003, 6), (0.142, -0.025, -0.44, 0.04, 0.003, 6), (0.14, -0.0245, -0.38, 0.037, 0.003, 6)], line=False, views=(F_,))
    for name, points in (("label-line-low", ((0.098, -0.505), (0.101, -0.44), (0.099, -0.374))), ("label-line-side", ((0.099, -0.376), (0.14, -0.379), (0.176, -0.377))),
                         ("pad-mark", ((0.94, -0.36), (0.93, -0.31), (0.965, -0.27), (1.02, -0.26))), ("pad-mark-2", ((1.075, -0.29), (1.09, -0.33), (1.07, -0.37))),
                         ("scratch", ((1.33, 0.32), (1.27, 0.4), (1.22, 0.51))), ("spacer-right", ((0.06, 0.583), (0.9, 0.585), (1.94, 0.582))), ("spacer-top", ((1.955, 0.14), (1.957, 0.36), (1.954, 0.57)))):
        line(p, name, "unit", "pencil", (6.4, 6.6, 6.1), [(u, -0.0255, w, 0.0025, 0.0025) for u, w in points], role="detail", views=(F_,))

    for name in ("jamb-paper", "jamb-paper-2"):
        loft(p, name, "frame", "primer", 7.9, [(0.0, 0.035, -0.6425, 0.034, 0.037, 8), (2.16, 0.035, -0.6425, 0.034, 0.037, 8)], line=False, solid=False, views=(E_,))
    for side, w in (("right", -0.6425), ("left", 0.6425)):
        loft(p, f"jamb-{side}", "frame", "pine", (8, 8, 0.6), [(0.07, 0.036, w, 0.0335, 0.037, 8), (0.7, 0.0355, w + 0.0005, 0.034, 0.0375, 8), (1.5, 0.036, w - 0.0005, 0.0335, 0.0375, 8), (2.09, 0.036, w, 0.0335, 0.037, 8)])
        for lip, v, view in (("bead", 0.0115, F_), ("stop", 0.0575, P_)):
            loft(p, f"{lip}-{side}", "frame", "pine2", (8, 8.2, 0.7), [(0.08, v, w - (0.0465 if w > 0 else -0.0465), 0.01, 0.01, 6), (2.08, v, w - (0.0465 if w > 0 else -0.0465), 0.01, 0.01, 6)], line=False, views=(view,))
    for name in ("head-paper", "head-paper-2"):
        line(p, name, "frame", "primer", 8.05, [(2.1225, 0.035, -0.678, 0.037, 0.034, 8), (2.1225, 0.035, 0.678, 0.037, 0.034, 8)], line=False, solid=False, views=(F_,))
    for name, u in (("sill", 0.0375), ("head", 2.1225)):
        line(p, f"frame-{name}", "frame", "pine", (8.1, 8.1, 0.65), [(u, 0.036, -0.68, 0.037, 0.034, 8), (u + 0.001, 0.0355, 0.1, 0.0375, 0.0345, 8), (u, 0.036, 0.68, 0.037, 0.034, 8)])
        for lip, v, view in (("bead", 0.0115, F_), ("stop", 0.0575, P_)):
            u_ = 0.0845 if name == "sill" else 2.0755
            line(p, f"{lip}-{name}", "frame", "pine2", (8, 8.2, 0.7), [(u_, v, -0.6, 0.01, 0.01, 6), (u_, v, 0.6, 0.01, 0.01, 6)], line=False, views=(view,))
    for k, w in enumerate((-0.45, 0.45)):
        line(p, f"setting-block-{k}", "frame", "block", 0.8, [(0.081, 0.0345, w - 0.06, 0.006, 0.0115, 5), (0.081, 0.0345, w + 0.06, 0.006, 0.0115, 5)], line=False, views=())
    line(p, "head-shade", "frame", "pine2", (8.2, 8.3, 0.75), [(2.14, 0.07, -0.64, 0.012, 0.003), (2.137, 0.0705, -0.2, 0.016, 0.0035), (2.146, 0.07, 0.36, 0.007, 0.003)], line=False, views=(P_,))
    touch(p, "jamb-shade", "frame", "pine2", (8.2, 8.3, 0.75), [(0.7, 0.07, -0.664, 0.003, 0.006), (1.4, 0.0705, -0.66, 0.0035, 0.014), (2.05, 0.07, -0.658, 0.003, 0.017)], views=(P_,))
    touch(p, "primer-bare", "frame", "pine2", (8.2, 8.3, 0.75), [(0.95, 0.07, 0.634, 0.003, 0.005), (1.04, 0.0705, 0.64, 0.0035, 0.018), (1.2, 0.07, 0.632, 0.003, 0.006)], views=(P_,))
    line(p, "sill-primer", "frame", "primer", (8.2, 8.3, 0.75), [(0.03, 0.07, -0.2, 0.009, 0.003), (0.034, 0.0705, 0.02, 0.018, 0.0035), (0.03, 0.07, 0.24, 0.008, 0.003)], line=False, views=(P_,))
    line(p, "sill-shade", "frame", "pine2", (8.2, 8.3, 0.5), [(0.02, 0.003, -0.18, 0.008, 0.003), (0.024, 0.003, 0.3, 0.016, 0.003), (0.03, 0.003, 0.65, 0.022, 0.003)], line=False, views=(F_,))
    touch(p, "jamb-shade-front", "frame", "pine2", (8.2, 8.3, 0.5), [(0.09, 0.003, 0.66, 0.003, 0.015), (0.6, 0.003, 0.664, 0.003, 0.012), (1.2, 0.003, 0.668, 0.003, 0.005)], views=(F_,))
    touch(p, "jamb-shade-side", "frame", "pine2", (8.3, 8, 0.6), [(0.6, 0.016, -0.679, 0.006, 0.003), (1.2, 0.02, -0.679, 0.013, 0.003), (1.9, 0.024, -0.679, 0.018, 0.003), (2.06, 0.02, -0.679, 0.008, 0.003)], views=(E_,))
    s.pencil(E_, "jamb-grain", "frame", [(1.5, 0.05), (1.86, 0.054), (2.3, 0.048)], 8.6)
    s.pencil(P_, "jamb-grain", "frame", [(1.4, 0.655), (1.7, 0.65), (1.95, 0.657)], 0.9)
    s.pencil(P_, "head-grain", "frame", [(3.212, -0.3), (3.206, 0.1), (3.214, 0.5)], 0.9)


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.14, 0.0), (0.9, 0.006), (2.2, 0.004), (3.34, 0.0), (3.46, -0.028), (2.0, -0.05), (0.7, -0.054), (-0.08, -0.032)])
    s.ground(F_, "ground", ROOT, [(-0.76, 0.0), (0.0, 0.006), (0.78, 0.0), (0.9, -0.028), (0.2, -0.054), (-0.7, -0.032)])
    s.ground(P_, "ground", ROOT, [(0.12, -0.635), (0.55, -0.645), (0.96, -0.64), (0.86, -0.715), (0.52, -0.758), (0.2, -0.72)])
    s.ground(P_, "ground-foot", "frame-travel", [(1.03, -0.692), (1.4, -0.698), (1.88, -0.694), (1.62, -0.752), (1.28, -0.796), (1.06, -0.76)])
    s.ground(P_, "ground-frame", "frame", [(3.262, -0.65), (3.27, -0.1), (3.278, 0.3), (3.318, -0.08), (3.342, -0.42), (3.32, -0.62)])
    for side, w in (("right", -0.6), ("left", 0.6)):
        d = -1 if w < 0 else 1
        o = w + d * 0.024
        loft(p, f"runner-{side}", "rack", "paint", (4, 1.5, 1), [(0.0, 0.048, w, 0.048, 0.025, 7), (0.52, 0.0415, w, 0.0415, 0.0255, 7), (1.1, 0.0485, w, 0.0485, 0.025, 7)])
        p.cloud(f"post-front-{side}", "rack", "paint", (4.2, 2, 3.4), (0.932, 0.084, w, 0.032, 0.0245, 6), (0.874, 0.77, w + 0.002, 0.033, 0.025, 6), (0.772, 1.943, w, 0.0325, 0.0245, 6))
        p.cloud(f"post-back-{side}", "rack", "paint", (4.2, 1.8, 3.4), (0.168, 0.084, w, 0.032, 0.0245, 6), (0.229, 0.77, w - 0.002, 0.0325, 0.025, 6), (0.328, 1.943, w, 0.032, 0.0245, 6))
        loft(p, f"mid-tie-{side}", "rack", "paint", (4.1, 1.6, 3.2), [(0.28, 1.068, w, 0.0255, 0.0245, 6), (0.56, 1.062, w, 0.025, 0.0245, 6), (0.82, 1.067, w, 0.0255, 0.0245, 6)])
        loft(p, f"head-tie-{side}", "rack", "paint", (4.1, 1.6, 4.2), [(0.35, 1.915, w, 0.0255, 0.0245, 6), (0.75, 1.913, w, 0.025, 0.0245, 6)])
        touch(p, f"runner-shade-{side}", "rack", "paint2", (4.5, 1.55, 1.1), [(0.4, 0.016, o, 0.01, 0.004), (0.8, 0.022, o, 0.018, 0.006), (1.07, 0.028, o, 0.022, 0.004)])
        touch(p, f"runner-rust-{side}", "rack", "rust", (4.6, 1.6, 1.2), [(0.015, 0.036, o, 0.02, 0.004), (0.07, 0.036, o, 0.028, 0.006), (0.18, 0.02, o, 0.01, 0.004)])
        p.cloud(f"post-front-shade-{side}", "rack", "paint2", (4.5, 2.1, 3.45), (0.945, 0.15, o, 0.018, 0.004), (0.905, 0.55, o, 0.019, 0.006), (0.858, 1.1, o, 0.009, 0.004))
        p.cloud(f"post-back-shade-{side}", "rack", "paint2", (4.5, 1.9, 3.45), (0.182, 0.1, o, 0.014, 0.004), (0.216, 0.42, o, 0.017, 0.006), (0.252, 0.8, o, 0.008, 0.004))
    line(p, "base-tube", "rack", "paint", (1, 1.2, 0.9), [(0.55, 0.031, -0.575, 0.03, 0.03, 6), (0.552, 0.031, 0.575, 0.03, 0.03, 6)])
    line(p, "top-tube", "rack", "paint", (1, 1.2, 4), [(0.55, 1.914, -0.575, 0.025, 0.025, 6), (0.546, 1.912, 0.05, 0.026, 0.025, 6), (0.55, 1.914, 0.575, 0.025, 0.025, 6)])
    line(p, "top-tube-rust", "rack", "rust", (1.1, 1.25, 4.1), [(0.55, 1.919, 0.12, 0.012, 0.024), (0.556, 1.919, 0.26, 0.018, 0.025), (0.55, 1.919, 0.42, 0.01, 0.024)], line=False)
    for name, x in (("front", 1.0245), ("back", 0.0755)):
        out = 1 if name == "front" else -1
        z = (4.05, 3.6, 2) if name == "front" else (4.05, 1, 2)
        line(p, f"seat-{name}", "rack", "paint", z, [(x, 0.118, -0.625, 0.075, 0.029, 7), (x + 0.002, 0.117, 0.1, 0.076, 0.03, 7), (x, 0.118, 0.625, 0.075, 0.029, 7)])
        line(p, f"seat-rubber-{name}", "rack", "rubber", (z[0] + 0.02, z[1] + 0.02, 2.1), [(x + out * 0.004, 0.147, -0.622, 0.068, 0.013, 5), (x + out * 0.004, 0.148, 0.622, 0.068, 0.013, 5)], line=False)
        line(p, f"seat-shade-{name}", "rack", "paint2", (z[0] - 0.02, z[1] + 0.05, 2.05), [(x + out * 0.074, 0.106, -0.12, 0.004, 0.009), (x + out * 0.074, 0.108, 0.3, 0.006, 0.017), (x + out * 0.074, 0.11, 0.6, 0.004, 0.018)], line=False)
        for level, y, xr in (("low", 0.647, 0.8822), ("high", 1.643, 0.7952)):
            x_ = xr if name == "front" else 1.1 - xr
            line(p, f"rail-{level}-{name}", "rack", "paint", (1, 1, 3.1), [(x_, y, -0.575, 0.021, 0.021, 6), (x_, y, 0.575, 0.021, 0.021, 6)], line=False)
    rails = [f"rail-{level}-{name}" for level in ("low", "high") for name in ("front", "back")]
    hide(p, E_, *[f"{part}-left" for part in ("runner", "post-front", "post-back", "mid-tie", "head-tie", "runner-shade", "runner-rust", "post-front-shade", "post-back-shade")], "base-tube", "top-tube", "top-tube-rust", *rails, "seat-shade-front", "seat-shade-back")
    hide(p, F_, *[f"{part}-{side}" for side in ("left", "right") for part in ("post-back", "mid-tie", "head-tie", "runner-shade", "runner-rust", "post-front-shade", "post-back-shade")], "top-tube", "top-tube-rust", "seat-back", "seat-rubber-back", "seat-shade-back", *rails)
    hide(p, P_, "base-tube")

    loft(p, "pack-front", "pack-front", "stack", (3, 3, 5), [(0.0, -0.051, 0.0, 0.051, 0.6, 12), (1.0, -0.052, 0.001, 0.052, 0.6, 12), (2.0, -0.051, 0.0, 0.051, 0.599, 12)])
    loft(p, "pack-back", "pack-back", "stack", (3, 1.1, 5), [(0.0, 0.064, 0.0, 0.064, 0.6, 12), (0.9, 0.065, -0.001, 0.065, 0.6, 12), (2.0, 0.064, 0.0, 0.064, 0.599, 12)])
    for bone, z, rows in (("pack-front", 3, (-0.027, -0.077)), ("pack-back", 1.1, (0.022, 0.064, 0.107))):
        for k, v in enumerate(rows):
            touch(p, f"{bone}-seal-{k}", bone, "seal", (3.2, z, 5), [(0.002, v, 0.0, 0.0115, 0.603, 12), (0.8 + 0.3 * k, v + 0.002, 0.0, 0.0135, 0.604, 12), (2.002, v, 0.0, 0.011, 0.603, 12)], views=(E_,))
            line(p, f"{bone}-top-{k}", bone, "seal", 5.2, [(1.998, v, -0.597, 0.005, 0.011), (1.999, v + 0.002, 0.1, 0.005, 0.0135), (1.998, v, 0.597, 0.005, 0.011)], line=False, solid=False, views=(P_,))
    touch(p, "pack-front-light", "pack-front", "pane", (2.9, 3.2, 5.1), [(0.45, -0.103, -0.36, 0.004, 0.03), (1.0, -0.104, -0.14, 0.004, 0.11), (1.7, -0.103, 0.24, 0.004, 0.034)], views=(F_, P_))
    touch(p, "pack-front-deep", "pack-front", "deep", (2.9, 3.3, 5.1), [(0.14, -0.103, 0.24, 0.004, 0.016), (0.42, -0.104, 0.4, 0.004, 0.044), (0.86, -0.103, 0.52, 0.004, 0.018)], views=(F_, P_))
    touch(p, "pack-back-light", "pack-back", "pane", (2.9, 1, 5.1), [(0.4, 0.13, 0.36, 0.004, 0.034), (0.95, 0.131, 0.14, 0.004, 0.105), (1.6, 0.13, -0.26, 0.004, 0.03)], views=(P_,))
    touch(p, "pack-back-deep", "pack-back", "deep", (2.9, 1, 5.1), [(0.12, 0.13, -0.24, 0.004, 0.016), (0.46, 0.131, -0.42, 0.004, 0.044), (0.88, 0.13, -0.52, 0.004, 0.016)], views=(P_,))
    for bone, near, far, z in (("strap-front", 0.064, -0.104, 4), ("strap-back", -0.064, 0.132, 1.2)):
        for k, (u, sag) in enumerate(((0.75, 0.008), (1.45, -0.007))):
            line(p, f"{bone}-out-{k}", bone, "strap", (6, z, 5.4), [(u, far, -0.63, 0.026, 0.004, 5), (u + sag, far, 0.0, 0.028, 0.004, 5), (u, far, 0.63, 0.026, 0.004, 5)], line=False, views=(F_, P_))
            line(p, f"{bone}-in-{k}", bone, "strap", (6, 1, 3), [(u, near, -0.63, 0.026, 0.004, 5), (u, near, 0.63, 0.026, 0.004, 5)], line=False, views=())
            for side, w in (("right", -0.63), ("left", 0.63)):
                line(p, f"{bone}-{side}-{k}", bone, "strap", (6, z, 5.3), [(u, near, w, 0.026, 0.005, 5), (u + sag * 0.6, (near + far) / 2, w, 0.028, 0.005, 5), (u, far, w, 0.026, 0.005, 5)], line=False, views=(E_,) if w < 0 else ())

    for name in ("unit-paper", "unit-paper-2"):
        loft(p, name, "unit", "pane", 5.9, [(0.0, -0.013, 0.0, 0.013, 0.599, 12), (2.0, -0.013, 0.0, 0.013, 0.599, 12)], line=False, solid=False, views=(F_,))
    loft(p, "unit", "unit", "pane", (6.5, 6, 6), [(0.0, -0.013, 0.0, 0.013, 0.6, 12), (1.0, -0.0135, 0.001, 0.0135, 0.6, 12), (2.0, -0.013, 0.0, 0.013, 0.599, 12)])
    touch(p, "unit-seal", "unit", "seal", (6.6, 6, 6), [(0.002, -0.012, 0.0, 0.009, 0.603, 12), (2.002, -0.012, 0.0, 0.009, 0.603, 12)], views=(E_,))
    touch(p, "unit-sky", "unit", "sky", (6.4, 6.2, 6.1), [(0.36, -0.027, -0.37, 0.004, 0.005), (0.5, -0.028, -0.33, 0.004, 0.042), (0.8, -0.028, -0.2, 0.004, 0.082), (1.15, -0.028, -0.04, 0.004, 0.078), (1.5, -0.028, 0.19, 0.004, 0.04), (1.74, -0.027, 0.34, 0.004, 0.005)], views=(F_, P_))
    touch(p, "unit-deep", "unit", "deep", (6.4, 6.3, 6.1), [(1.0, -0.03, -0.01, 0.004, 0.004), (1.12, -0.031, 0.045, 0.004, 0.026), (1.3, -0.031, 0.13, 0.004, 0.028), (1.5, -0.03, 0.245, 0.004, 0.004)], views=(F_, P_))
    touch(p, "unit-cool", "unit", "cool", (6.4, 6.2, 6.1), [(0.05, -0.027, 0.43, 0.004, 0.025), (0.085, -0.028, 0.44, 0.004, 0.11), (0.18, -0.028, 0.495, 0.004, 0.076), (0.38, -0.028, 0.535, 0.004, 0.042), (0.76, -0.027, 0.562, 0.004, 0.006)], views=(F_, P_))
    touch(p, "silicone-edge", "unit", "silicone", (6.7, 6.5, 6.2), [(0.35, -0.027, -0.583, 0.005, 0.01), (0.8, -0.028, -0.582, 0.005, 0.016), (1.55, -0.027, -0.583, 0.005, 0.01)], views=(F_, P_))
    line(p, "label-trace", "unit", "dirt", (6.4, 6.4, 6.1), [(0.14, -0.027, -0.51, 0.042, 0.004, 5), (0.143, -0.028, -0.44, 0.045, 0.004, 5), (0.14, -0.027, -0.375, 0.041, 0.004, 5)], line=False, views=(F_,))
    line(p, "scratch", "unit", "pencil", (6.4, 6.6, 6.1), [(1.34, -0.029, 0.31, 0.004, 0.004), (1.27, -0.029, 0.4, 0.004, 0.004), (1.22, -0.029, 0.52, 0.004, 0.004)], role="detail", views=(F_,))
    line(p, "pad-mark", "unit", "pencil", (6.4, 6.6, 6.1), [(0.92, -0.029, -0.37, 0.004, 0.004), (0.93, -0.029, -0.29, 0.004, 0.004), (1.02, -0.029, -0.25, 0.004, 0.004)], role="detail", views=(F_,))

    for name in ("jamb-paper", "jamb-paper-2"):
        loft(p, name, "frame", "primer", 7.9, [(0.0, 0.034, -0.64, 0.033, 0.037, 7), (2.16, 0.034, -0.64, 0.033, 0.037, 7)], line=False, solid=False, views=(E_,))
    for side, w in (("right", -0.637), ("left", 0.637)):
        loft(p, f"jamb-{side}", "frame", "pine", (8, 8, 0.6), [(0.075, 0.033, w, 0.033, 0.042, 7), (1.1, 0.034, w, 0.034, 0.043, 7), (2.085, 0.033, w, 0.033, 0.042, 7)])
    for name in ("head-paper", "head-paper-2"):
        line(p, name, "frame", "primer", 8.05, [(2.117, 0.034, -0.677, 0.042, 0.033, 7), (2.117, 0.034, 0.677, 0.042, 0.033, 7)], line=False, solid=False, views=(F_,))
    for name, u in (("sill", 0.043), ("head", 2.117)):
        line(p, f"frame-{name}", "frame", "pine", (8.1, 8.1, 0.65), [(u, 0.034, -0.68, 0.043, 0.034, 7), (u, 0.0335, 0.0, 0.042, 0.0335, 7), (u, 0.034, 0.68, 0.043, 0.034, 7)])
    line(p, "head-shade", "frame", "pine2", (8.2, 8.3, 0.75), [(2.136, 0.068, -0.64, 0.018, 0.004), (2.133, 0.069, -0.1, 0.022, 0.005), (2.144, 0.068, 0.48, 0.01, 0.004)], line=False, views=(P_,))
    touch(p, "jamb-shade", "frame", "pine2", (8.2, 8.3, 0.75), [(0.6, 0.068, -0.662, 0.004, 0.01), (1.4, 0.069, -0.656, 0.005, 0.02), (2.04, 0.068, -0.654, 0.004, 0.022)], views=(P_,))
    line(p, "sill-shade", "frame", "pine2", (8.2, 8.3, 0.5), [(0.022, 0.002, -0.2, 0.012, 0.002), (0.03, 0.002, 0.3, 0.022, 0.002), (0.034, 0.002, 0.64, 0.028, 0.002)], line=False, views=(F_,))
    touch(p, "jamb-shade-front", "frame", "pine2", (8.2, 8.3, 0.5), [(0.1, 0.002, 0.654, 0.002, 0.022), (0.66, 0.002, 0.66, 0.002, 0.017), (1.3, 0.002, 0.668, 0.002, 0.008)], views=(F_,))
    touch(p, "jamb-shade-side", "frame", "pine2", (8.3, 8, 0.6), [(0.7, 0.018, -0.678, 0.01, 0.003), (1.5, 0.022, -0.678, 0.018, 0.003), (2.06, 0.024, -0.678, 0.016, 0.003)], views=(E_,))


def trestle(p, w0, w1, outline, opening, rust, shade):
    """🅰️ One A-shaped trestle per side, cut from one sheet of paint round its open middle, with a shade and a rust touch on its outer face."""
    s = p.s
    for side, lo, hi, d in (("right", -w1, -w0, -1), ("left", w0, w1, 1)):
        p.add(cut(f"trestle-{side}", "rack", *INK["paint"][:2], outline, "xy", lo, hi, tone=.88, holes=[opening]))
        face = (lo, lo + 0.012) if d < 0 else (hi - 0.012, hi)
        for name, ink, shape in (("rust", "rust", rust), ("shade", "paint2", shade)):
            p.add(cut(f"trestle-{name}-{side}", "rack", *INK[ink][:2], shape, "xy", face[0] + d * 0.006, face[1] + d * 0.006, role="texture", tone=INK[ink][2]))


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.18, 0.0), (1.4, 0.008), (3.38, 0.0), (3.52, -0.05), (1.7, -0.1), (-0.1, -0.06)])
    s.ground(F_, "ground", ROOT, [(-0.8, 0.0), (0.0, 0.008), (0.82, 0.0), (0.96, -0.05), (0.1, -0.1), (-0.74, -0.06)])
    s.ground(P_, "ground", ROOT, [(0.14, -0.65), (0.55, -0.66), (0.94, -0.655), (0.8, -0.77), (0.48, -0.8), (0.22, -0.75)])
    s.ground(P_, "ground-foot", "frame-travel", [(1.02, -0.7), (1.45, -0.705), (1.94, -0.7), (1.62, -0.8), (1.26, -0.846), (1.06, -0.79)])
    s.ground(P_, "ground-frame", "frame", [(3.265, -0.64), (3.275, -0.1), (3.285, 0.2), (3.345, -0.12), (3.375, -0.42), (3.345, -0.62)])
    outline = [(0.0, 0.0), (1.1, 0.0), (1.1, 0.158), (0.967, 0.154), (0.888, 1.08), (0.803, 1.944), (0.3, 1.94), (0.218, 1.1), (0.133, 0.154), (0.0, 0.16)]
    opening = [(0.214, 0.098), (0.55, 0.09), (0.886, 0.098), (0.802, 1.05), (0.735, 1.862), (0.367, 1.866), (0.294, 1.03)]
    rust = [(0.012, 0.015), (0.2, 0.014), (0.16, 0.06), (0.1, 0.075), (0.07, 0.13), (0.014, 0.12)]
    shade = [(0.905, 0.1), (1.0, 0.024), (1.082, 0.03), (1.08, 0.12), (0.957, 0.13), (0.908, 0.72), (0.876, 0.98), (0.868, 0.7)]
    trestle(p, 0.6, 0.668, outline, opening, rust, shade)
    s.wash(E_, "trestle-right", "rack", [(*q, K) for q in outline], "sap-green-pale", .88, 2, holes=[[(*q, K) for q in opening]])
    s.glaze(E_, "trestle-shade", "rack", shade, "sap-green", .66, 2.2)
    s.glaze(E_, "trestle-rust", "rack", rust, "burnt-sienna", .65, 2.3)
    for side, d in (("right", -1), ("left", 1)):
        s.wash(F_, f"trestle-{side}", "rack", [(d * 0.6, 0.0, K), (d * 0.6, 1.0), (d * 0.6, 1.944, K), (d * 0.668, 1.944, K), (d * 0.666, 0.9), (d * 0.668, 0.0, K)], "sap-green-pale", .88, 2)
        s.wash(P_, f"trestle-{side}", "rack", [(0.0, d * 0.6, K), (0.6, d * 0.602), (1.1, d * 0.6, K), (1.1, d * 0.668, K), (0.5, d * 0.666), (0.0, d * 0.668, K)], "sap-green-pale", .88, 1)
    s.glaze(F_, "trestle-shade-left", "rack", [(0.612, 0.03), (0.658, 0.03), (0.66, 0.6), (0.644, 0.98), (0.63, 0.5)], "sap-green", .66, 2.2)
    s.glaze(P_, "trestle-shade-right", "rack", [(0.42, -0.65), (0.7, -0.658), (0.76, -0.63), (0.6, -0.612)], "sap-green", .66, 1.2)
    line(p, "base-tube", "rack", "paint2", (1, 1.2, 0.9), [(0.55, 0.036, -0.6, 0.035, 0.035, 5), (0.554, 0.036, 0.6, 0.035, 0.035, 5)], line=False)
    line(p, "top-tube", "rack", "paint2", (1, 1.2, 4), [(0.55, 1.904, -0.6, 0.034, 0.034, 5), (0.544, 1.9, 0.1, 0.036, 0.034, 5), (0.55, 1.904, 0.6, 0.034, 0.034, 5)], line=False)
    for name, x in (("front", 1.026), ("back", 0.074)):
        line(p, f"seat-{name}", "rack", "rubber", (2.5, 3.6 if name == "front" else 1, 2), [(x, 0.12, -0.6, 0.073, 0.034, 6), (x, 0.118, 0.1, 0.074, 0.036, 6), (x, 0.12, 0.6, 0.073, 0.034, 6)], line=False)
    hide(p, E_, "base-tube", "top-tube", "seat-front", "seat-back")
    hide(p, F_, "top-tube", "seat-back")
    hide(p, P_, "base-tube")

    loft(p, "pack-front", "pack-front", "stack", (3, 3, 5), [(0.0, -0.051, 0.0, 0.051, 0.6, 10), (0.9, -0.054, 0.002, 0.053, 0.6, 10), (2.0, -0.051, 0.0, 0.051, 0.598, 10)])
    loft(p, "pack-back", "pack-back", "stack", (3, 1.1, 5), [(0.0, 0.064, 0.0, 0.064, 0.6, 10), (1.1, 0.067, -0.002, 0.066, 0.6, 10), (2.0, 0.064, 0.0, 0.064, 0.598, 10)])
    touch(p, "stack-front", "pack-front", "seal", (3.2, 3, 5), [(0.004, -0.06, 0.0, 0.026, 0.606, 10), (1.0, -0.056, 0.0, 0.031, 0.607, 10), (2.004, -0.06, 0.0, 0.02, 0.606, 10)], views=(E_,))
    touch(p, "stack-back", "pack-back", "seal", (3.2, 1, 5), [(0.004, 0.05, 0.0, 0.034, 0.606, 10), (0.9, 0.058, 0.0, 0.038, 0.607, 10), (2.004, 0.056, 0.0, 0.026, 0.606, 10)], views=(E_,))
    for bone, v, h in (("pack-front", -0.056, 0.026), ("pack-back", 0.058, 0.03)):
        line(p, f"{bone}-top", bone, "seal", 5.2, [(1.998, v, -0.59, 0.006, h - 0.004), (1.998, v + 0.004, 0.1, 0.006, h), (1.998, v, 0.59, 0.006, h - 0.006)], line=False, solid=False, views=(P_,))
    touch(p, "pack-front-deep", "pack-front", "deep", (2.9, 3.3, 5.1), [(0.12, -0.106, 0.16, 0.006, 0.008), (0.26, -0.107, 0.27, 0.006, 0.05), (0.5, -0.107, 0.4, 0.006, 0.068), (0.78, -0.107, 0.485, 0.006, 0.044), (1.08, -0.106, 0.53, 0.006, 0.008)], views=(F_, P_))
    touch(p, "pack-back-deep", "pack-back", "deep", (2.9, 1, 5.1), [(0.12, 0.132, -0.15, 0.006, 0.008), (0.28, 0.134, -0.28, 0.006, 0.052), (0.54, 0.134, -0.41, 0.006, 0.066), (0.84, 0.133, -0.49, 0.006, 0.042), (1.12, 0.132, -0.53, 0.006, 0.008)], views=(P_,))
    for bone, near, far, z in (("strap-front", 0.03, -0.104, 4), ("strap-back", -0.03, 0.134, 1.2)):
        for k, u in enumerate((0.76, 1.44)):
            line(p, f"{bone}-out-{k}", bone, "strap", (6, z, 5.4), [(u, far, -0.612, 0.031, 0.006, 5), (u + 0.012, far, 0.0, 0.034, 0.006, 5), (u, far, 0.612, 0.031, 0.006, 5)], line=False, views=(F_, P_))
            for side, w in (("right", -0.612), ("left", 0.612)):
                line(p, f"{bone}-{side}-{k}", bone, "strap", (6, z, 5.3), [(u, near, w, 0.031, 0.008, 5), (u, far, w, 0.032, 0.008, 5)], line=False, views=(E_,) if w < 0 else ())

    for name in ("unit-paper", "unit-paper-2"):
        loft(p, name, "unit", "pane", 5.9, [(0.0, -0.01, 0.0, 0.02, 0.598, 10), (2.0, -0.01, 0.0, 0.02, 0.598, 10)], line=False, solid=False, views=(F_,))
    loft(p, "unit", "unit", "pane", (6.5, 6, 6), [(0.0, -0.01, 0.0, 0.02, 0.6, 10), (1.1, -0.011, 0.002, 0.021, 0.6, 10), (2.0, -0.01, 0.0, 0.02, 0.598, 10)])
    touch(p, "unit-sky", "unit", "sky", (6.4, 6.2, 6.1), [(0.34, -0.031, -0.37, 0.006, 0.008), (0.52, -0.032, -0.32, 0.006, 0.062), (0.86, -0.033, -0.17, 0.006, 0.108), (1.2, -0.033, 0.01, 0.006, 0.098), (1.56, -0.032, 0.23, 0.006, 0.05), (1.78, -0.031, 0.37, 0.006, 0.008)], views=(F_, P_))
    touch(p, "unit-cool", "unit", "deep", (6.4, 6.2, 6.1), [(0.06, -0.031, 0.42, 0.006, 0.03), (0.11, -0.032, 0.425, 0.006, 0.115), (0.24, -0.032, 0.487, 0.006, 0.08), (0.45, -0.032, 0.532, 0.006, 0.043), (0.8, -0.031, 0.56, 0.006, 0.008)], views=(F_, P_))
    touch(p, "silicone-edge", "unit", "silicone", (6.4, 6.3, 6.1), [(0.36, -0.03, -0.57, 0.006, 0.018), (0.9, -0.031, -0.568, 0.006, 0.027), (1.54, -0.03, -0.57, 0.006, 0.018)], views=(F_,))

    for name in ("jamb-paper", "jamb-paper-2"):
        loft(p, name, "frame", "primer", 7.9, [(0.0, 0.034, -0.635, 0.033, 0.044, 6), (2.16, 0.034, -0.635, 0.033, 0.044, 6)], line=False, solid=False, views=(E_,))
    for side, w in (("right", -0.635), ("left", 0.635)):
        loft(p, f"jamb-{side}", "frame", "pine", (8, 8, 0.6), [(0.0, 0.034, w, 0.034, 0.045, 6), (1.2, 0.034, w * 0.997, 0.034, 0.045, 6), (2.16, 0.034, w, 0.034, 0.045, 6)])
    for name, u in (("sill", 0.046), ("head", 2.114)):
        line(p, f"frame-{name}", "frame", "pine", (8.1, 8.1, 0.65), [(u, 0.034, -0.592, 0.046, 0.034, 6), (u, 0.034, 0.592, 0.046, 0.034, 6)])
    line(p, "head-shade", "frame", "pine2", (8.2, 8.3, 0.75), [(2.128, 0.067, -0.6, 0.028, 0.006), (2.126, 0.068, 0.0, 0.032, 0.007), (2.14, 0.067, 0.5, 0.016, 0.006)], line=False, views=(P_,))
    line(p, "sill-shade", "frame", "pine2", (8.2, 8.3, 0.5), [(0.03, 0.003, -0.1, 0.02, 0.003), (0.034, 0.003, 0.6, 0.032, 0.003)], line=False, views=(F_,))
    touch(p, "jamb-shade-side", "frame", "pine2", (8.3, 8, 0.6), [(1.0, 0.03, -0.677, 0.024, 0.005), (1.7, 0.032, -0.677, 0.031, 0.005), (2.12, 0.032, -0.677, 0.028, 0.005)], views=(E_,))
    hide(p, E_, "jamb-left", "frame-sill", "frame-head")


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.25, 0.0), (1.5, 0.01), (3.5, 0.0), (3.3, -0.17), (0.2, -0.2)])
    s.ground(F_, "ground", ROOT, [(-0.86, 0.0), (0.1, 0.01), (1.02, 0.0), (0.8, -0.18), (-0.5, -0.2)])
    s.ground(P_, "ground", ROOT, [(0.12, -0.67), (0.88, -0.68), (0.7, -0.83), (0.24, -0.81)])
    s.ground(P_, "ground-foot", "frame-travel", [(1.02, -0.7), (2.05, -0.7), (1.6, -0.85), (1.2, -0.91), (1.04, -0.84)])
    s.ground(P_, "ground-frame", "frame", [(3.27, -0.6), (3.28, 0.06), (3.4, -0.2), (3.42, -0.56)])
    outline = [(0.0, 0.0), (1.1, 0.0), (1.1, 0.16), (0.964, 0.165), (0.802, 1.94), (0.298, 1.94), (0.136, 0.165), (0.0, 0.16)]
    opening = [(0.258, 0.15), (0.842, 0.15), (0.69, 1.8), (0.41, 1.8)]
    shade = [(0.85, 0.13), (1.075, 0.02), (1.08, 0.14), (0.95, 0.16), (0.885, 0.85), (0.83, 0.8)]
    for side, lo, hi, d in (("right", -0.685, -0.575, -1), ("left", 0.575, 0.685, 1)):
        p.add(cut(f"trestle-{side}", "rack", *INK["paint"][:2], outline, "xy", lo, hi, tone=.88, holes=[opening]))
        p.add(cut(f"trestle-shade-{side}", "rack", *INK["paint2"][:2], shade, "xy", *((lo - 0.012, lo + 0.02) if d < 0 else (hi - 0.02, hi + 0.012)), role="texture", tone=.66))
        s.wash(F_, f"trestle-{side}", "rack", [(d * 0.575, 0.0, K), (d * 0.575, 1.94, K), (d * 0.683, 1.94, K), (d * 0.686, 0.9), (d * 0.685, 0.0, K)], "sap-green-pale", .9, 1, role="texture")
        s.wash(P_, f"trestle-{side}", "rack", [(0.0, d * 0.575, K), (1.1, d * 0.575, K), (1.1, d * 0.685, K), (0.5, d * 0.682), (0.0, d * 0.685, K)], "sap-green-pale", .9, 1, role="texture")
    s.wash(E_, "trestle-right", "rack", [(*q, K) for q in outline], "sap-green-pale", .9, 2, holes=[[(*q, K) for q in opening]])
    s.glaze(E_, "trestle-shade", "rack", shade, "sap-green", .66, 2.2)
    line(p, "base", "rack", "paint2", (1, 0.9, 0.9), [(0.55, 0.076, -0.58, 0.07, 0.075, 5), (0.55, 0.076, 0.58, 0.07, 0.075, 5)], line=False, views=(F_, P_))
    for name, x in (("front", 1.02), ("back", 0.08)):
        line(p, f"seat-{name}", "rack", "paint2", (1, 1.5, 0.95), [(x, 0.09, -0.58, 0.075, 0.066, 5), (x, 0.09, 0.58, 0.075, 0.066, 5)], line=False, views=(F_,) if name == "front" else ())
    loft(p, "pack-front", "pack-front", "stack", (3, 3, 5), [(0.0, -0.05, 0.0, 0.05, 0.598, 9), (1.0, -0.052, 0.0, 0.052, 0.6, 9), (2.0, -0.05, 0.0, 0.05, 0.596, 9)], line=False)
    loft(p, "pack-back", "pack-back", "stack", (3, 1, 5), [(0.0, 0.064, 0.0, 0.064, 0.598, 9), (1.0, 0.068, 0.0, 0.066, 0.6, 9), (2.0, 0.064, 0.0, 0.064, 0.596, 9)], line=False)
    touch(p, "stack-front", "pack-front", "deep", (2.9, 3.2, 5.2), [(0.12, -0.104, 0.02, 0.012, 0.02), (0.28, -0.105, 0.14, 0.013, 0.11), (0.58, -0.105, 0.3, 0.013, 0.135), (0.94, -0.105, 0.42, 0.013, 0.08), (1.3, -0.104, 0.49, 0.012, 0.02)], views=(F_, P_))
    touch(p, "stack-back", "pack-back", "deep", (3.1, 1, 5.2), [(0.1, 0.128, -0.06, 0.014, 0.02), (0.24, 0.13, -0.17, 0.016, 0.12), (0.52, 0.13, -0.32, 0.016, 0.145), (0.86, 0.13, -0.43, 0.016, 0.09), (1.2, 0.128, -0.5, 0.014, 0.02)], views=(P_,))
    for name in ("unit-paper", "unit-paper-2"):
        loft(p, name, "unit", "pane", 5.9, [(0.0, -0.011, 0.0, 0.03, 0.598, 9), (2.0, -0.011, 0.0, 0.03, 0.596, 9)], line=False, solid=False, views=(F_,))
    loft(p, "unit", "unit", "pane", (6.5, 6, 6), [(0.0, -0.011, 0.0, 0.03, 0.6, 9), (1.0, -0.012, 0.0, 0.031, 0.6, 9), (2.0, -0.011, 0.0, 0.03, 0.597, 9)])
    touch(p, "unit-drop", "unit", "deep", (6.4, 6.2, 6.1), [(0.09, -0.04, 0.34, 0.012, 0.05), (0.18, -0.042, 0.35, 0.014, 0.175), (0.36, -0.042, 0.42, 0.014, 0.135), (0.62, -0.042, 0.48, 0.014, 0.085), (0.98, -0.04, 0.53, 0.012, 0.02)], views=(F_, P_))
    for side, w in (("right", -0.605), ("left", 0.605)):
        loft(p, f"jamb-{side}", "frame", "pine", (8, 8, 0.6), [(0.0, 0.036, w, 0.036, 0.075, 6), (2.16, 0.036, w, 0.036, 0.075, 6)], line=False, views=(F_, P_) if w > 0 else (E_, F_, P_))
    for name, u, ink in (("sill", 0.077, "pine"), ("head", 2.083, "pine2")):
        line(p, f"frame-{name}", "frame", ink, (8.1, 8.1, 0.65), [(u, 0.036, -0.53, 0.077, 0.036, 6), (u, 0.036, 0.53, 0.077, 0.036, 6)], line=False, views=(F_, P_))


SHEETS = [
    (50, s50,
     [("Green rack washes with sienna rust, pale blue packs ruled by one dark brush line per edge seal, the loose pane as bare paper with one slim reflection, red straps, the ochre frame on the ground.",
       "Grüne Lavierungen des Bocks mit Rost in Siena, hellblaue Pakete mit einer dunklen Pinsellinie je Randverbund, die lose Scheibe als blankes Papier mit schmaler Spiegelung, rote Gurte, der Rahmen ockerfarben am Boden."),
      ("True sizes; seal lines 14 mm, silicone remnant up to 22 mm, straps 50 mm.", "Wahre Maße; Randverbundlinien 14 mm, Silikonrest bis 22 mm, Gurte 50 mm."),
      ("Panes, cavity and foam of a pack share one wash, the tilt of the seats is levelled.", "Scheiben, Zwischenraum und Schaum eines Pakets teilen eine Lavierung, die Neigung der Auflagen ist eingeebnet."),
      ("Rail rubbers, strap ratchets except a pencil stroke, the full spacer line.", "Gummi der Riegel, Ratschen bis auf einen Bleistiftstrich, die umlaufende Abstandhalterlinie.")],
     [("Every tube, pack, strap run and frame member is a soft body of its own; seals stand 2 mm proud as dark rims, touches lie as flat lenses on the faces.",
       "Jedes Rohr, Paket, jeder Gurtlauf und jedes Rahmenholz ist ein eigener weicher Körper; Randverbünde stehen als dunkle Ränder 2 mm vor, Tupfer liegen als flache Linsen auf den Flächen."),
      ("Units 1.20 x 2.00 m leaning 5°, straps 6 to 8 mm thick instead of 3 mm.", "Einheiten 1,20 x 2,00 m mit 5° Neigung, Gurte 6 bis 8 mm statt 3 mm dick."),
      ("Packs are closed bodies without cavities.", "Pakete sind geschlossene Körper ohne Hohlräume."), ("Ground wash, foam interleaves, rail rubbers.", "Bodenlavierung, Schaumzwischenlagen, Gummi der Riegel.")]),
    (100, s100,
     [("The A of green members with the open middle, two and three dark lines for the four and five units, clear loose pane, red straps, ochre frame.", "Das A aus grünen Stäben mit offener Mitte, zwei und drei dunkle Linien für vier und fünf Einheiten, klare lose Scheibe, rote Gurte, ockerfarbener Rahmen."),
      ("Seal lines 23 to 27 mm, silicone remnant 32 mm, frame members 85 mm painted.", "Randverbundlinien 23 bis 27 mm, Silikonrest 32 mm, Rahmenhölzer 85 mm gemalt."),
      ("Rubber merges into the posts, the lips into the frame, rust to runner ends and top tube.", "Gummi geht in den Pfosten auf, Falzleisten im Rahmen, Rost bleibt an Kufenenden und Kopfrohr."),
      ("Paint chips, dirt lines, top silicone remnant, wood grain.", "Lackschäden, Schmutzlinien, oberer Silikonrest, Holzmaserung.")],
     [("Soft members round an open middle, packs with two and three dark rims, the pane with reflection, drop and remnant.", "Weiche Stäbe um eine offene Mitte, Pakete mit zwei und drei dunklen Rändern, die Scheibe mit Spiegelung, Tropfen und Rest."),
      ("Posts 65 mm with their rubber, loose unit 26 mm.", "Pfosten 65 mm samt Gummi, lose Einheit 26 mm."),
      ("Frame of four timbers without rebate.", "Rahmen aus vier Hölzern ohne Falz."), ("Setting blocks, chips, ground wash.", "Tragklötze, Lackschäden, Bodenlavierung.")]),
    (200, s200,
     [("One green A per side, one blue wash per pack with a dark stroke, the paper pane with two touches, red strap strokes, the ochre ring on the ground.", "Ein grünes A je Seite, eine blaue Lavierung je Paket mit dunklem Strich, die papierhelle Scheibe mit zwei Tupfern, rote Gurtstriche, der ockerfarbene Ring am Boden."),
      ("Posts 80 mm, straps 65 mm, loose unit 41 mm, frame members 91 mm.", "Pfosten 80 mm, Gurte 65 mm, lose Einheit 41 mm, Rahmenhölzer 91 mm."),
      ("Trestle in one piece, seat and rubber one dark line.", "Bock in einem Stück, Auflage und Gummi eine dunkle Linie."), ("Mid ties, rails, pencil details, label and scratch.", "Mittelriegel, Querriegel, Bleistiftdetails, Etikett und Kratzer.")],
     [("Two cut trestles with their opening, two packs with one dark rim, pane, straps and a ring of four timbers.", "Zwei geschnittene Böcke mit Öffnung, zwei Pakete mit einem dunklen Rand, Scheibe, Gurte und ein Ring aus vier Hölzern."),
      ("Touches stand 6 to 12 mm proud.", "Tupfer stehen 6 bis 12 mm vor."), ("Straps run round the outside only.", "Gurte laufen nur außen herum."), ("Mid ties, rails, ground wash.", "Mittelriegel, Querriegel, Bodenlavierung.")]),
    (500, s500,
     [("A green A between two blue strokes, from ahead a paper blot with one blue drop, beside it the ochre frame.", "Ein grünes A zwischen zwei blauen Strichen, von vorn ein papierheller Fleck mit einem blauen Tropfen, daneben der ockerfarbene Rahmen."),
      ("Posts and trestles 110 mm, loose unit 61 mm, frame members 150 mm.", "Pfosten und Böcke 110 mm, lose Einheit 61 mm, Rahmenhölzer 150 mm."),
      ("Pencil only round the main mass of each view.", "Bleistift nur um die Hauptmasse jeder Ansicht."), ("Straps, seals, rust, top tube and all traces of use.", "Gurte, Randverbünde, Rost, Kopfrohr und alle Gebrauchsspuren.")],
     [("Two open trestles, two packs, the loose pane and the frame ring, each moving part on its own bone.", "Zwei offene Böcke, zwei Pakete, die lose Scheibe und der Rahmenring, jedes bewegte Teil auf seinem Knochen."),
      ("Touches stand 12 to 20 mm proud.", "Tupfer stehen 12 bis 20 mm vor."), ("Seats and base tube are plain bars.", "Auflagen und Fußrohr sind schlichte Balken."), ("Straps, top tube, ground wash.", "Gurte, Kopfrohr, Bodenlavierung.")]),
]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
