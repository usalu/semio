"""🎷️ Retro: used alto saxophone on its folding stand beside its contoured case, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-saxophone.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, arc, bez, decisions, pts
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-saxophone", "🪑️objects/used-saxophone"
C, L, ST, S, B, N, MP, OK, SP = "case", "lid", "stand", "sax", "bell", "neck", "mouthpiece", "octave-key", "strap"
KEYS = ("key-b", "key-a", "key-g", "key-f", "key-e", "key-d")
BRASS, WORN, NICKEL, PEARL, EBONITE, CORK, NYLON, NEOPRENE = "brass-lacquer", "brass-worn", "nickel-plate", "pearl", "ebonite", "cork", "nylon-strap", "neoprene-pad"
STEEL, RUBBER, SHELL, SCUFF, PLUSH, LATCH, PVC = "steel-black", "foam-rubber", "case-ply-tolex", "tolex-worn", "foam-plush", "nickel-steel", "handle-pvc"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used alto saxophone: a mustard J of lathe-turned cone, bow and open bell with a burnt-orange inside, cream cups with mustard pearls down the front, a cream guard with round windows, burnt-orange bands where the lacquer is worn, a brown-black tripod with burnt-orange pads and a teal case with a dark seam, a mustard scuff and the cream ghost of a sticker.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Altsaxophons gezeichnet: ein senfgelbes J aus gedrechseltem Konus, Knie und offenem Becher mit gebranntoranger Innenseite, cremefarbene Klappendeckel mit senfgelben Perlen an der Vorderseite, ein cremefarbener Schutzbügel mit runden Fenstern, gebranntorange Bänder, wo der Lack abgegriffen ist, ein braunschwarzes Dreibein mit gebranntorangen Polstern und ein petrolfarbener Koffer mit dunkler Fuge, senfgelber Scheuerstelle und dem cremefarbenen Schatten eines Aufklebers."}


def W(f, bone, u, v=0.0, w=0.0):
    """📍️ A point of a bone frame in world rest metres."""
    rows, o = f.basis(bone)
    return [o[i] + u * rows[0][i] + v * rows[1][i] + w * rows[2][i] for i in range(3)]


def rk(p, r=0.0, near=None):
    """🧭️ Paint order of a part about a world point: elevation by its near side (lowest lateral), front by its forward side, plan by its top."""
    return (3 - (p[2] - r if near is None else near), 2 + p[0] + r, 1 + p[1] + r)


def ck(near, ahead, top):
    """🧭️ Paint order of a case part from its near face, its forward face and its top."""
    return (3 - near, 2 + ahead, 1 + top)


def tray(u0, u1, w0, w1, radii, n):
    """🔲️ A rectangle with one radius per corner (u0 w0, u1 w0, u1 w1, u0 w1), counter-clockwise."""
    out = []
    for (cu, cw, a0), r in zip(((u0, w0, 180), (u1, w0, 270), (u1, w1, 0), (u0, w1, 90)), radii):
        out += arc(cu + (r if cu == u0 else -r), cw + (r if cw == w0 else -r), r, r, a0, a0 + 90, n)
    return out


def loops(ring, cuts):
    return " ".join("M" + " L".join(f"{a:.4f} {b:.4f}" for a, b in loop) + " Z" for loop in [ring] + [h[::-1] for h in cuts])


def walls(f, id, bone, box, t, v0, v1, ink, material, z):
    """🧱️ The wall ring of a tray as two C-shaped halves, the one on the handle side (`id`) and the one on the hinge side (`id`-hinge): what lies in the tray is hidden by one and stands before the other, so neither is a ring; they overlap by 2 mm. `box` as for `tray`, `t` the wall thickness, `z` the paint order of the handle half."""
    u0, u1, w0, w1, radii, n = box
    outer, inner, m, k = tray(*box), tray(u0 + t, u1 - t, w0 + t, w1 - t, [r - t for r in radii], n), (w0 + w1) / 2 - .001, 2 * (n + 1)
    f.board(id, bone, [(u0, m + .002)] + outer[:k] + [(u1, m + .002), (u1 - t, m + .002)] + inner[:k][::-1] + [(u0 + t, m + .002)], v0, v1, ink, material, z)
    f.board(id + "-hinge", bone, [(u1, m)] + outer[k:] + [(u0, m), (u0 + t, m)] + inner[k:][::-1] + [(u1 - t, m)], v0, v1, ink, material, (z[0] - (w1 - w0) / 2, z[1], z[2]))


def pierced(f, id, bone, ring, cuts, z0, z1, ink, material, z, role="detail"):
    """🪟️ An upright plate with windows: outline (along, normal) of the bone swept between two lateral rest positions."""
    rows, o = f.basis(bone)
    a, b = sorted(((z0 - o[2]) * rows[2][2], (z1 - o[2]) * rows[2][2]))
    hint = {"kind": "extruded", "sweep": "w", "z0": round(z0, 5), "z1": round(z1, 5)}
    f.shape(("elevation",), {**f.base(id, bone, ink, z, role), "kind": "path", "d": loops(ring, cuts), "solid": hint})
    f.shape(("front", "plan"), {**f.base(id, bone, ink, z, role), "kind": "poly", "points": pts(ring, kit.r4), "closed": True, "solid": hint})
    f.solid(id, "extrude", bone, ink, material, "body", {"profile": pts(ring), "plane": "xy", "from": round(a, 5), "to": round(b, 5), "holes": [pts(h) for h in cuts]})


def lathe(f, id, bone, outer, inner, ink, material, z):
    """🏺️ A hollow turned part: outer half profile, inner half profile back to the start; the drawing takes the outer one."""
    f.turned(id, bone, [(outer[0][0], 0)] + outer + [(outer[-1][0], 0)], ink, material, z, d3=False)
    f.turned(id, bone, outer + inner, ink, material, 0, views=())


def disc(f, id, bone, u, r, ink, z):
    """⚪️ A disc of the drawing only, square to the bone: the rim or the opening of the bell seen from the front and from above."""
    f.turned(id, bone, [(u, 0), (u, r), (u + .0003, r), (u + .0003, 0)], ink, BRASS, z, d3=False)


def bow(angles):
    """🪝️ Stations of the bow on its half circle of 52 mm about the point between tube and bell."""
    return [(-.1958 + .052 * math.cos(math.radians(a)), .214 + .052 * math.sin(math.radians(a)), -.217, r) for a, r in angles]


def cup(f, k, r, lift, thick, ink, role="detail", pearl=0.0, tube=0.0):
    """🔘️ One key on its own bone: the round cup standing open before its tone hole, its pearl and its hinge tube."""
    u, v, w = f.loc(S, f.rest[k]["o"])
    rb = .0305 - .0317 * u
    v1 = -(rb + lift) - v
    c = W(f, S, u, -(rb + lift + thick))
    f.board(k + "-cup", k, arc(0, -w, r, r, n=14), v1 - thick, v1, ink, NICKEL, rk(c, r), role=role)
    if pearl:
        f.board(k + "-pearl", k, arc(0, -w, pearl, pearl, n=10), v1 - thick - .004, v1 - thick + .006, MU, PEARL, rk(c, r + .002), role="detail")
    if tube:
        f.turned(k + "-tube", k, [(-.0125, 0), (-.0125, tube), (.0125, tube), (.0125, 0)], CR, NICKEL, rk(W(f, k, 0), tube), role="detail")


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    box, lbox = (0, .686, .028, .321, (.040, .055, .090, .045), 5), (0, .686, -.293, 0, (.040, .055, .090, .045), 5)
    out, lout = tray(*box), tray(*lbox)
    f.board("base-bottom", C, out, -.072, -.060, TE, SHELL, ck(.083, .263, .006))
    walls(f, "base-wall", C, box, .006, -.066, .023, TE, SHELL, ck(.083, .263, .095))
    f.board("bed-pad", C, tray(.0055, .6805, .0335, .3155, (.0345, .0495, .0845, .0395), 5), -.066, -.054, OR, PLUSH, ck(.089, .257, .018))
    f.board("bed-block", C, [(.539, .053), (.663, .053), (.671, .061), (.671, .229), (.547, .229), (.539, .221)], -.054, -.025, CR, PLUSH, ck(.108, .248, .047), role="detail")
    f.board("bed-saddle", C, [(.062, .060), (.099, .060), (.099, .119), (.062, .119)], -.054, -.006, CR, PLUSH, ck(.115, -.324, .066), role="detail")
    for i, x in enumerate((-.288, .092)):
        f.slab(f"latch-{i + 1}", C, [(x, .073), (x + .036, .073), (x + .036, .107), (x + .032, .111), (x + .004, .111), (x, .107)], .078, .088, CR, LATCH, ck(.078, x + .036, .111), role="detail")
        f.slab(f"latch-rust-{i + 1}", C, [(x + .020, .078), (x + .030, .083), (x + .024, .092), (x + .017, .086)], .0775, .0785, OR, LATCH, 2.9225, role="detail", views=("elevation",), d3=False)
        f.slab(f"hinge-{i + 1}", C, [(x - .007, .083), (x + .043, .083), (x + .043, .107), (x - .007, .107)], .369, .379, CR, LATCH, ck(.369, x + .043, .107), role="detail")
        f.path(f"handle-post-{i + 1}", C, [(-.142 + .124 * i, .072, .049, .006), (-.142 + .124 * i, .072, .085, .006)], CR, LATCH, ck(.049, -.136 + .124 * i, .078), n=5, role="detail")
    f.path("handle-grip", C, [(-.142, .072, .055, .008), (-.110, .072, .055, .0092), (-.050, .072, .055, .0092), (-.018, .072, .055, .008)], BB, PVC, ck(.046, -.018, .081))
    f.slab("scuff-edge", C, [(.033, 0), (.173, 0), (.160, .014), (.118, .024), (.060, .018)], .081, .089, MU, SCUFF, ck(.081, .173, .024))
    walls(f, "lid-valance", L, lbox, .006, 0, .010, BB, SHELL, ck(.083, .263, .105))
    walls(f, "lid-wall", L, lbox, .006, .010, .057, TE, SHELL, ck(.083, .263, .152))
    f.board("lid-top", L, lout, .051, .063, TE, SHELL, ck(.083, .263, .158))
    f.board("lid-pad", L, tray(.0055, .6805, -.2875, -.0055, (.0345, .0495, .0845, .0395), 5), .047, .057, OR, PLUSH, ck(.089, .257, .152))
    f.board("sticker-ghost", L, [(.273, -.192), (.383, -.192), (.383, -.128), (.371, -.116), (.273, -.116)], .055, .0645, CR, SCUFF, ck(.184, -.040, .1585), role="detail")

    f.stack("hub", ST, [(.084, 0, .013, .013, 2), (.090, 0, .016, .016, 2), (.116, 0, .016, .016, 2), (.122, 0, .012, .012, 2)], BB, STEEL, rk([0, .122, -.217], .016), zc=-.217)
    f.stack("column", ST, [(.110, 0, .011, .011, 2), (.260, 0, .0095, .0095, 2), (.412, 0, .008, .008, 2)], BB, STEEL, rk([0, .412, -.217], .011), zc=-.217)
    f.flat("elevation", "chip-column", ST, [(-.008, .286), (.003, .279), (.007, .298)], CR, 3.2285)
    f.flat("elevation", "chip-hub", ST, [(-.012, .096), (-.002, .093), (.001, .106), (-.009, .108)], CR, 3.2335)
    for tag, za, zb, zc in (("back-left", -.214, -.140, -.070), ("back-right", -.220, -.294, -.364)):
        f.path("leg-" + tag, ST, [(-.006, .101, za, .009), (-.140, .057, zb, .0075), (-.266, .0155, zc, .006)], BB, STEEL, rk([-.14, .10, zb], .075))
        f.orb("foot-" + tag, ST, (-.270, .0125, zc + (.003 if zc > -.2 else -.003)), (.012, .0125, .013), OR, RUBBER, rk([-.270, .0125, zc], .016))
    f.path("leg-front", ST, [(.006, .101, -.217, .009), (.080, .056, -.217, .0075), (.148, .0155, -.217, .006)], BB, STEEL, rk([.148, .10, -.217], .009))
    f.orb("foot-front", ST, (.1505, .0125, -.217), (.012, .0125, .013), OR, RUBBER, rk([.1505, .0125, -.217], .013))
    f.path("cradle-arm", ST, [(.002, .103, -.217, .007), (-.110, .103, -.217, .0065), (-.219, .103, -.217, .006)], BB, STEEL, rk([0, .103, -.217], .007))
    f.slab("cradle-pad", ST, [(-.226, .108), (-.166, .108), (-.171, .130), (-.221, .130)], -.241, -.193, OR, RUBBER, rk([-.166, .130, -.241]))
    f.path("yoke-bar", ST, [(0, .408, -.286, .007), (0, .408, -.148, .007)], BB, STEEL, rk([0, .408, -.286], .007))
    f.slab("yoke-pad", ST, [(-.022, .396), (-.004, .398), (-.004, .418), (-.022, .420)], -.247, -.187, OR, RUBBER, rk([-.004, .420, -.247]))
    f.flat("elevation", "chip-yoke", ST, [(-.004, .403), (.005, .405), (.003, .412), (-.003, .411)], CR, 3.294)
    for tag, z in (("left", -.155), ("right", -.279)):
        f.path("yoke-prong-" + tag, ST, [(.002, .408, z, .006), (-.112, .408, z, .005)], BB, STEEL, rk([0, .408, z], .006))
        f.path("yoke-sleeve-" + tag, ST, [(-.052, .408, z, .009), (-.119, .408, z, .0085)], OR, RUBBER, rk([-.052, .408, z], .009))

    f.turned("body-tube", S, [(-.010, 0), (-.010, .0325), (.010, .0325), (.012, .0302), (.120, .0267), (.250, .0226), (.380, .0185), (.493, .0149), (.495, .0178), (.499, .0188), (.516, .0188), (.522, .0165), (.522, 0)], MU, BRASS, rk(W(f, S, .26), .26, near=-.2495))
    f.path("bow", S, bow([(160, .0305), (190, .0315), (220, .0325), (250, .0335), (280, .034), (310, .0345), (335, .035), (356, .0355)]), MU, BRASS, rk([-.196, .19, -.217], .085, near=-.252))
    f.path("wear-bow", S, bow([(222, .0337), (246, .0346), (270, .0351), (294, .0356)]), OR, WORN, rk([-.196, .19, -.217], .086, near=-.2525))
    f.turned("wear-thumb", S, [(.180, 0), (.180, .0258), (.209, .0249), (.238, .0240), (.238, 0)], OR, WORN, rk(W(f, S, .209), .262, near=-.2497))
    f.slab("bell-brace", S, [(.178, -.020), (.202, -.020), (.198, -.094), (.186, -.094)], -.222, -.212, MU, BRASS, rk([-.117, .421, -.222]), world=False)
    f.path("rod-upper", S, [tuple(W(f, S, .330, -.0165, -.0195)) + (.005,), tuple(W(f, S, .455, -.0135, -.016)) + (.005,)], CR, NICKEL, rk(W(f, S, .39, -.015, -.018), .068), role="detail")
    f.path("rod-lower", S, [tuple(W(f, S, .105, -.0215, -.0255)) + (.005,), tuple(W(f, S, .260, -.018, -.021)) + (.005,)], CR, NICKEL, rk(W(f, S, .18, -.02, -.023), .082), role="detail")
    for k, r in zip(KEYS, (.0105, .012, .0135, .016, .0165, .0175)):
        cup(f, k, r, .004, .010, CR, pearl=.0065, tube=.0055)
    for id, u, r, v0 in (("key-c", .468, .0095, -.0237), ("key-g-sharp", .305, .012, -.0288), ("key-low-e-flat", .085, .0165, -.0358)):
        f.board(id, S, arc(u, 0, r, r, n=14), v0, v0 + .010, CR, NICKEL, rk(W(f, S, u, v0), r), role="detail")
    f.slab("palm-keys", S, [(.400, -.008), (.415, -.014), (.428, -.006), (.441, -.014), (.455, -.006), (.468, -.013), (.480, -.002), (.476, .012), (.404, .014)], -.199, -.187, CR, NICKEL, rk(W(f, S, .44, -.014), near=-.199), role="detail", world=False)
    f.slab("side-keys", S, [(.243, .002), (.256, -.004), (.268, .003), (.280, -.004), (.292, .003), (.305, -.004), (.318, .006), (.314, .021), (.246, .021)], -.253, -.240, CR, NICKEL, rk(W(f, S, .28, -.004), near=-.253), role="detail", world=False)
    f.board("table-keys", S, [(.288, .012), (.330, .012), (.336, .020), (.336, .046), (.296, .046), (.288, .038)], -.031, -.021, CR, NICKEL, rk(W(f, S, .312, -.031, .029), .024), role="detail")
    f.board("pinky-keys", S, [(.065, -.050), (.097, -.050), (.105, -.042), (.105, -.016), (.065, -.016)], -.0435, -.0335, CR, NICKEL, rk(W(f, S, .085, -.0435, -.033), .02), role="detail")
    f.slab("thumb-hook", S, [(.196, .0235), (.218, .0225), (.222, .046), (.214, .049), (.210, .033), (.196, .031)], -.222, -.212, CR, NICKEL, rk(W(f, S, .21, .03), near=-.222), role="detail", world=False)
    f.slab("thumb-rest", S, [(.395, .017), (.415, .0165), (.413, .0265), (.397, .0265)], -.226, -.208, BB, EBONITE, rk(W(f, S, .405, .02), near=-.226), world=False)
    f.slab("octave-touch", S, [(.419, .016), (.457, .0145), (.455, .0265), (.421, .0265)], -.223, -.211, CR, NICKEL, rk(W(f, S, .44, .02), near=-.223), role="detail", world=False)
    pierced(f, "strap-ring", S, arc(.265, .0295, .0085, .0085, n=12), [arc(.265, .0295, .004, .004, n=8)], -.222, -.212, CR, NICKEL, rk(W(f, S, .265, .03), near=-.222))
    f.slab("key-low-c", S, arc(-.1715, .168, .021, .021, n=16), -.262, -.250, CR, NICKEL, rk([-.150, .189, 0], near=-.262), role="detail")
    pierced(f, "guard-low-c", S, f.loc2(S, arc(-.1715, .168, .027, .027, n=16)), [f.loc2(S, arc(-.1715, .168, .0155, .0155, n=12))], -.276, -.266, CR, NICKEL, rk([-.144, .195, 0], near=-.276))

    lathe(f, "bell", B, [(-.006, .0355), (0, .0375), (.018, .0375), (.022, .0345), (.080, .037), (.150, .0415), (.210, .047), (.260, .0525), (.295, .0575), (.315, .0605), (.319, .0625), (.325, .0625)], [(.325, .0565), (.295, .0535), (.260, .0485), (.210, .043), (.150, .0375), (.080, .033), (0, .031), (-.006, .031)], MU, BRASS, (3.2795, 2.030, 1.531))
    lathe(f, "wear-bell", B, [(.262, .0542), (.282, .0568), (.300, .0596)], [(.300, .0578), (.282, .0552), (.262, .0525)], OR, WORN, (3.2797, 2.0302, 1.5312))
    disc(f, "bell-rim", B, .3252, .0625, MU, (3.2700, 2.031, 1.532))
    disc(f, "bell-lining", B, .3256, .0565, OR, (3.2695, 2.032, 1.533))
    f.turned("bell-lining", B, [(.120, .0355), (.210, .043), (.260, .0485), (.295, .0535), (.3235, .0563), (.3235, .0533), (.295, .0505), (.260, .0455), (.210, .040), (.120, .0325)], OR, BRASS, 0, views=())
    disc(f, "bell-throat", B, .326, .024, BB, (3.2690, 2.033, 1.534))
    f.turned("bell-throat", B, [(.120, 0), (.120, .0325), (.123, .0325), (.123, 0)], BB, BRASS, 0, views=())
    f.slab("key-low-b", B, arc(.120, 0, .024, .024, n=16), -.2665, -.2545, CR, NICKEL, rk(W(f, B, .12), .024, near=-.2665), role="detail", world=False)
    f.slab("key-low-b-flat", B, arc(.182, 0, .025, .025, n=16), -.2715, -.2595, CR, NICKEL, rk(W(f, B, .182), .025, near=-.2715), role="detail", world=False)
    f.path("bell-key-rod", B, [(-.145, .296, -.262, .005), (-.098, .415, -.268, .005)], CR, NICKEL, rk([-.12, .355, -.265], .06, near=-.2725), role="detail")
    pierced(f, "guard-bell", B, tray(.088, .214, -.030, .030, (.012, .012, .012, .012), 3), [arc(.120, 0, .017, .017, n=12), arc(.182, 0, .018, .018, n=12)], -.284, -.276, CR, NICKEL, rk(W(f, B, .15), .06, near=-.284))

    line = bez((-.1385, .7334), (-.127, .787), (-.1693, .816), (-.2157, .8347), n=7, last=True)
    f.path("neck-tube", N, [(x, y, -.217, .0125 - .0004 * i) for i, (x, y) in enumerate(line)], MU, BRASS, rk([-.17, .80, -.217], .05, near=-.2295))
    f.slab("octave-lever", OK, [(-.143, .752), (-.134, .752), (-.124, .786), (-.130, .812), (-.139, .816), (-.133, .788)], -.222, -.212, CR, NICKEL, rk([-.117, .816, 0], near=-.2297), role="detail")
    f.turned("neck-cork", MP, [(-.006, 0), (-.006, .0088), (.014, .0088), (.014, 0)], OR, CORK, rk(W(f, MP, .004), .0088))
    f.turned("mouthpiece", MP, [(.006, 0), (.006, .0122), (.030, .0135), (.060, .012), (.085, .007), (.094, .003), (.094, 0)], BB, EBONITE, rk(W(f, MP, .05), .05, near=-.2305))
    f.turned("ligature", MP, [(.030, 0), (.030, .0155), (.064, .0155), (.064, 0)], CR, NICKEL, rk(W(f, MP, .047), .05, near=-.2325), role="detail")

    f.path("strap-hook", SP, [(-.2186, .4898, -.217, .005), (-.2285, .470, -.217, .005), (-.2305, .452, -.217, .005)], CR, NICKEL, rk([-.2186, .49, -.217], .005), role="detail")
    f.slab("strap-slider", SP, [(-.241, .432), (-.228, .429), (-.225, .455), (-.238, .458)], -.231, -.203, BB, EBONITE, rk([-.225, .458, -.231]))
    for tag, za, zb in (("left", -.2125, -.160), ("right", -.2215, -.274)):
        f.path("strap-cord-" + tag, SP, [(-.233, .440, za, .005), (-.285, .272, (za + zb) / 2, .005), (-.336, .108, zb, .005)], BB, NYLON, rk([-.233, .44, min(za, zb)], .005))
    f.slab("strap-pad", SP, [(-.372, .050), (-.352, .041), (-.318, .100), (-.330, .114), (-.345, .108)], -.279, -.155, TE, NEOPRENE, rk([-.318, .114, -.279]))
    n = len(f.body)
    drawn = decisions(
        ("A mustard J leaning in a dark tripod: slim turned cone, tight bow and wide open bell with an orange inside, the neck swinging back to a black mouthpiece with a cream ligature; six cream cups with mustard pearls down the front, a cream guard with two round windows on the bell; beside it the teal case with a dark seam.", "Ein senfgelbes J, in ein dunkles Dreibein gelehnt: schlanker gedrechselter Konus, enges Knie und weit offener Becher mit oranger Innenseite, der Hals schwingt zurück zum schwarzen Mundstück mit cremefarbener Blattschraube; sechs cremefarbene Deckel mit senfgelben Perlen an der Vorderseite, ein cremefarbener Schutzbügel mit zwei runden Fenstern am Becher; daneben der petrolfarbene Koffer mit dunkler Fuge."),
        ("Outer sizes as measured: 873 mm to the mouthpiece tip, bell rim 125 mm, case 686 by 293 by 158 mm. Plates, cups and guards are 10 to 12 mm thick (true 1.5 to 9 mm), rods, hook and cords 10 mm (true 5 to 8); legs taper from 18 to 12 mm, the column from 22 to 16 mm; pen 0.13 mm.", "Aussenmasse wie gemessen: 873 mm bis zur Mundstückspitze, Becherrand 125 mm, Koffer 686 auf 293 auf 158 mm. Platten, Deckel und Bügel sind 10 bis 12 mm stark (wahr 1,5 bis 9 mm), Achsen, Haken und Kordeln 10 mm (wahr 5 bis 8); die Beine verjüngen sich von 18 auf 12 mm, die Säule von 22 auf 16 mm; Stift 0,13 mm."),
        ("Socket and bow ferrule are beads of the tube profile, the bell ferrule a bead of the bell; each key is a cup, a pearl and a hinge tube without arm; touch pieces are single scalloped plates; the three worn places are burnt-orange bands, the scuff a mustard wedge, the sticker ghost a cream plate with a cut corner.", "Aufnahme und Kniezwinge sind Wülste des Rohrprofils, die Becherzwinge ein Wulst des Bechers; jede Klappe ist ein Deckel, eine Perle und ein Achsrohr ohne Arm; Drücker sind einzelne gebuchtete Platten; die drei abgegriffenen Stellen sind gebranntorange Bänder, die Scheuerstelle ein senfgelber Keil, der Aufkleberschatten eine cremefarbene Platte mit gekappter Ecke."),
        ("Tone-hole chimneys, posts, key arms and ribs, guard feet, neck tenon and octave post; engraving, seams and pads.", "Tonlochkamine, Säulchen, Klappenarme und Rippen, Bügelfüsse, Halszapfen und Oktavsäulchen; Gravur, Nähte und Polster."))
    modelled = decisions(
        (f"{n} unlit solids in five spot colours on the bones of the asset: lathe work for tube, bell and mouthpiece, bars for bow, neck and stand, plates for keys and case.", f"{n} unbeleuchtete Volumen in fünf Schmuckfarben an den Knochen des Objekts: Drehteile für Rohr, Becher und Mundstück, Stäbe für Knie, Hals und Ständer, Platten für Klappen und Koffer."),
        ("The bell is a shell of 6 mm with an orange inner skin and a dark throat disc 205 mm below the rim; base and lid are a floor or top, a wall ring in two halves (handle side, hinge side) and a plush pad, so the instrument lies inside, stands before one half and behind the other, and the open lid shows its lining.", "Der Becher ist eine Schale von 6 mm mit oranger Innenhaut und dunkler Kehlscheibe 205 mm unter dem Rand; Unterteil und Deckel bestehen aus Boden oder Decke, einem Wandring in zwei Hälften (Griffseite, Scharnierseite) und Plüschpolster, das Instrument liegt also darin, steht vor der einen Hälfte und hinter der anderen, und der offene Deckel zeigt sein Futter."),
        ("Latches and hinges reach 5 to 7 mm into the wall to gain their 10 mm; the open cups stand 4 mm before the tube; the guards float 10 mm before the bell keys without feet.", "Schlösser und Scharniere reichen 5 bis 7 mm in die Wand, um ihre 10 mm zu erhalten; die offenen Deckel stehen 4 mm vor dem Rohr; die Bügel schweben ohne Füsse 10 mm vor den Becherklappen."),
        ("Rust spots on the faces of the latches (elevation), chips on column, hub and yoke and the discs of the bell mouth are drawing only; everything left out of the drawing has no solid.", "Rostflecken auf den Flächen der Schlösser (Ansicht), Abplatzer an Säule, Nabe und Gabel und die Scheiben der Bechermündung sind nur gezeichnet; alles in der Zeichnung Weggelassene hat kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.1)
    box, lbox = (0, .686, .028, .321, (.040, .055, .090, .045), 4), (0, .686, -.293, 0, (.040, .055, .090, .045), 4)
    out, lout = tray(*box), tray(*lbox)
    f.board("base-bottom", C, out, -.072, -.058, TE, SHELL, ck(.083, .263, .014))
    walls(f, "base-wall", C, box, .012, -.060, .023, TE, SHELL, ck(.083, .263, .095))
    f.board("bed-pad", C, tray(.011, .675, .039, .310, (.029, .044, .079, .034), 4), -.060, -.046, OR, PLUSH, ck(.095, .251, .026))
    f.board("bed-block", C, [(.540, .055), (.670, .055), (.670, .225), (.550, .225), (.540, .215)], -.046, -.016, CR, PLUSH, ck(.110, .247, .056), role="detail")
    for i, x in enumerate((-.290, .090)):
        f.slab(f"latch-{i + 1}", C, [(x, .070), (x + .040, .070), (x + .040, .112), (x, .112)], .075, .090, CR, LATCH, ck(.075, x + .040, .112), role="detail")
    f.path("handle-grip", C, [(-.145, .072, .060, .011), (-.015, .072, .060, .011)], BB, PVC, ck(.049, -.015, .083))
    for i, x in enumerate((-.134, -.026)):
        f.path(f"handle-post-{i + 1}", C, [(x, .072, .060, .010), (x, .072, .087, .010)], BB, LATCH, ck(.060, x + .010, .082), n=4)
    f.slab("scuff-edge", C, [(.030, 0), (.180, 0), (.150, .030), (.070, .030)], .079, .091, MU, SCUFF, ck(.079, .180, .030))
    walls(f, "lid-valance", L, lbox, .012, 0, .014, BB, SHELL, ck(.083, .263, .109))
    walls(f, "lid-wall", L, lbox, .012, .014, .053, TE, SHELL, ck(.083, .263, .148))
    f.board("lid-top", L, lout, .049, .063, TE, SHELL, ck(.083, .263, .158))
    f.board("lid-pad", L, tray(.011, .675, -.282, -.011, (.029, .044, .079, .034), 4), .037, .051, OR, PLUSH, ck(.094, .252, .146))
    f.board("sticker-ghost", L, [(.265, -.200), (.390, -.200), (.390, -.130), (.375, -.112), (.265, -.112)], .053, .066, CR, SCUFF, ck(.176, -.033, .161), role="detail")

    f.stack("column", ST, [(.088, 0, .014, .014, 2), (.120, 0, .013, .013, 2), (.412, 0, .010, .010, 2)], BB, STEEL, rk([0, .412, -.217], .014), zc=-.217)
    for tag, za, zc in (("back-left", -.214, -.071), ("back-right", -.220, -.363)):
        f.path("leg-" + tag, ST, [(-.006, .102, za, .011), (-.262, .019, zc, .010)], BB, STEEL, rk([-.14, .10, (za + zc) / 2], .08))
        f.orb("foot-" + tag, ST, (-.267, .015, zc + (.001 if zc > -.2 else -.002)), (.015, .015, .015), OR, RUBBER, rk([-.267, .015, zc], .018))
    f.path("leg-front", ST, [(.006, .102, -.217, .011), (.142, .019, -.217, .010)], BB, STEEL, rk([.142, .10, -.217], .011))
    f.orb("foot-front", ST, (.147, .015, -.217), (.015, .015, .015), OR, RUBBER, rk([.147, .015, -.217], .015))
    f.path("cradle-arm", ST, [(.002, .104, -.217, .010), (-.215, .104, -.217, .010)], BB, STEEL, rk([0, .104, -.217], .010))
    f.slab("cradle-pad", ST, [(-.228, .112), (-.164, .112), (-.170, .131), (-.222, .131)], -.243, -.191, OR, RUBBER, rk([-.164, .131, -.243]))
    f.path("yoke-bar", ST, [(0, .408, -.289, .010), (0, .408, -.145, .010)], BB, STEEL, rk([0, .408, -.289], .010))
    for tag, z in (("left", -.153), ("right", -.281)):
        f.path("yoke-prong-" + tag, ST, [(-.008, .408, z, .011), (-.119, .408, z, .011)], OR, RUBBER, rk([-.008, .408, z], .011))

    f.turned("body-tube", S, [(-.012, 0), (-.012, .033), (.012, .033), (.016, .030), (.250, .0225), (.490, .015), (.494, .019), (.522, .019), (.522, 0)], MU, BRASS, rk(W(f, S, .26), .26, near=-.250))
    f.path("bow", S, bow([(160, .031), (205, .032), (250, .0335), (295, .0345), (335, .035), (356, .036)]), MU, BRASS, rk([-.196, .19, -.217], .085, near=-.253))
    f.path("wear-bow", S, bow([(225, .0337), (260, .0347), (295, .0357)]), OR, WORN, rk([-.196, .19, -.217], .086, near=-.2535))
    f.turned("wear-thumb", S, [(.175, 0), (.175, .0262), (.245, .0240), (.245, 0)], OR, WORN, rk(W(f, S, .21), .262, near=-.2502))
    for k, r in zip(KEYS, (.015, .015, .016, .017, .018, .019)):
        cup(f, k, r, .003, .012, CR)
    f.slab("palm-keys", S, [(.398, -.012), (.480, -.012), (.480, .014), (.398, .014)], -.201, -.186, CR, NICKEL, rk(W(f, S, .44, -.014), near=-.201), role="detail", world=False)
    f.slab("side-keys", S, [(.240, -.006), (.320, -.006), (.320, .024), (.240, .024)], -.254, -.239, CR, NICKEL, rk(W(f, S, .28, -.004), near=-.254), role="detail", world=False)
    f.slab("thumb-hook", S, [(.190, .0235), (.220, .0225), (.224, .052), (.208, .052), (.206, .036), (.190, .036)], -.224, -.210, CR, NICKEL, rk(W(f, S, .21, .03), near=-.224), role="detail", world=False)
    f.slab("key-low-c", S, arc(-.1715, .168, .024, .024, n=12), -.265, -.250, CR, NICKEL, rk([-.147, .192, 0], near=-.265), role="detail")

    lathe(f, "bell", B, [(-.004, .036), (.100, .039), (.200, .047), (.280, .056), (.313, .0625), (.325, .0625)], [(.325, .0555), (.280, .049), (.200, .040), (.100, .032), (-.004, .029)], MU, BRASS, (3.2795, 2.030, 1.531))
    lathe(f, "wear-bell", B, [(.255, .0546), (.300, .0613)], [(.300, .0594), (.255, .0527)], OR, WORN, (3.2797, 2.0302, 1.5312))
    disc(f, "bell-rim", B, .3252, .0625, MU, (3.2700, 2.031, 1.532))
    disc(f, "bell-lining", B, .3256, .0555, OR, (3.2695, 2.032, 1.533))
    f.turned("bell-lining", B, [(.140, .0345), (.200, .040), (.280, .049), (.322, .0553), (.322, .050), (.280, .044), (.200, .035), (.140, .030)], OR, BRASS, 0, views=())
    pierced(f, "bell-keys", B, tray(.086, .216, -.032, .032, (.014, .014, .014, .014), 2), [arc(.120, 0, .018, .018, n=10), arc(.182, 0, .019, .019, n=10)], -.285, -.262, CR, NICKEL, rk(W(f, B, .15), .06, near=-.285))

    f.path("neck-tube", N, [(-.1385, .7334, -.217, .0135), (-.131, .776, -.217, .013), (-.141, .811, -.217, .0125), (-.176, .830, -.217, .012), (-.2157, .8347, -.217, .0115)], MU, BRASS, rk([-.17, .80, -.217], .05, near=-.2305))
    f.turned("mouthpiece", MP, [(-.004, 0), (-.004, .013), (.030, .015), (.064, .013), (.094, .0045), (.094, 0)], BB, EBONITE, rk(W(f, MP, .05), .05, near=-.232))
    f.turned("ligature", MP, [(.026, 0), (.026, .0165), (.062, .0165), (.062, 0)], CR, NICKEL, rk(W(f, MP, .044), .05, near=-.2335), role="detail")

    for tag, za, zb in (("left", -.210, -.165), ("right", -.224, -.269)):
        f.path("strap-cord-" + tag, SP, [(-.224, .486, za, .010), (-.336, .112, zb, .010)], BB, NYLON, rk([-.224, .486, min(za, zb)], .010))
    f.slab("strap-pad", SP, [(-.372, .052), (-.350, .041), (-.316, .100), (-.342, .116)], -.279, -.155, TE, NEOPRENE, rk([-.316, .116, -.279]))
    n = len(f.body)
    drawn = decisions(
        ("Drawn anew for 1:100: the mustard J with one bead at each end of the tube, an open bell with orange inside, six cream cups in a row, one cream guard plate with two windows, the black mouthpiece with a cream band; tripod with orange feet and orange prongs, teal case with dark seam.", "Für 1:100 neu gezeichnet: das senfgelbe J mit je einem Wulst an den Rohrenden, offener Becher mit oranger Innenseite, sechs cremefarbene Deckel in einer Reihe, eine cremefarbene Bügelplatte mit zwei Fenstern, das schwarze Mundstück mit cremefarbenem Band; Dreibein mit orangen Füssen und orangen Zinken, petrolfarbener Koffer mit dunkler Fuge."),
        ("Smallest feature 30 mm, thinnest carrier 20 mm: cups 30 to 38 mm (true 21 to 35), legs, arm, yoke, cords and handle posts 20 to 22 mm (true 8 to 18), feet 30 mm (25), neck 23 to 27 mm (19 to 25), case walls 12 mm (6), latches 40 by 42 mm (36 by 38); pen 0.1 mm.", "Kleinstes Merkmal 30 mm, dünnster Träger 20 mm: Deckel 30 bis 38 mm (wahr 21 bis 35), Beine, Arm, Gabel, Kordeln und Griffstützen 20 bis 22 mm (wahr 8 bis 18), Füsse 30 mm (25), Hals 23 bis 27 mm (19 bis 25), Kofferwände 12 mm (6), Schlösser 40 auf 42 mm (36 auf 38); Stift 0,1 mm."),
        ("Against 1:50: hub into the column, sleeves and prongs into orange prongs, both bell keys, rod and guard into one pierced plate, pearls and hinge tubes into the cups, hook and slider into the cords, cork into the mouthpiece; palm and side keys are plain bars.", "Gegenüber 1:50: Nabe in die Säule, Hüllen und Zinken zu orangen Zinken, beide Becherklappen, Achse und Bügel zu einer gelochten Platte, Perlen und Achsrohre in die Deckel, Haken und Schieber in die Kordeln, Kork ins Mundstück; Palm- und Seitenklappen sind schlichte Balken."),
        ("Rods, fixed cups, table and little-finger plates, thumb rest, octave touch and lever, strap ring, brace, low C guard, saddle, hinges, bell throat, chips and rust spots.", "Achsen, feste Deckel, Tisch- und Kleinfingerplatten, Daumenauflage, Oktavdrücker und -hebel, Gurtring, Strebe, Bügel des tiefen C, Halssattel, Scharniere, Becherkehle, Abplatzer und Rostflecken."))
    modelled = decisions(
        (f"{n} unlit solids, one per drawn part: turned tube, hollow bell, bars and plates.", f"{n} unbeleuchtete Volumen, eines je gezeichnetem Teil: gedrehtes Rohr, hohler Becher, Stäbe und Platten."),
        ("The bell is a shell of 7 mm with an orange skin down to 185 mm below the rim; the case keeps floor, wall ring of 12 mm in two halves, pad and bow block, the lid its ring in two halves, top and pad; the grip stands on two dark posts.", "Der Becher ist eine Schale von 7 mm mit oranger Haut bis 185 mm unter den Rand; der Koffer behält Boden, Wandring von 12 mm in zwei Hälften, Polster und Knieblock, der Deckel Ring in zwei Hälften, Decke und Polster; der Griff steht auf zwei dunklen Stützen."),
        ("Each cup still turns on its own bone and stands 3 mm before the tube; latches reach 7 mm into the wall, the sticker plate 10 mm into the lid.", "Jeder Deckel dreht weiterhin an seinem eigenen Knochen und steht 3 mm vor dem Rohr; die Schlösser reichen 7 mm in die Wand, die Aufkleberplatte 10 mm in den Deckel."),
        ("The discs of the bell mouth are drawing only; the parts omitted from the drawing have no solid.", "Die Scheiben der Bechermündung sind nur gezeichnet; die in der Zeichnung weggelassenen Teile haben kein Volumen."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    box, lbox = (0, .686, .028, .321, (.040, .055, .090, .045), 3), (0, .686, -.293, 0, (.040, .055, .090, .045), 3)
    f.board("base-bottom", C, tray(.018, .668, .046, .303, (.022, .037, .072, .027), 3), -.072, -.055, TE, SHELL, ck(.101, .245, .017))
    f.board("bed-pad", C, tray(.018, .668, .046, .303, (.022, .037, .072, .027), 3), -.055, -.040, CR, PLUSH, ck(.101, .245, .032))
    walls(f, "base-wall", C, box, .020, -.072, .023, TE, SHELL, ck(.083, .263, .095))
    f.board("handle-grip", C, [(.273, -.011), (.413, -.011), (.413, .030), (.273, .030)], -.018, .018, BB, PVC, ck(.044, -.010, .090))
    walls(f, "lid-wall", L, lbox, .020, 0, .033, BB, SHELL, ck(.083, .263, .128))
    f.board("lid-top", L, tray(*lbox), .033, .063, TE, SHELL, ck(.083, .263, .158))

    f.stack("column", ST, [(.086, 0, .020, .020, 2), (.412, 0, .018, .018, 2)], BB, STEEL, rk([0, .412, -.217], .020), zc=-.217)
    f.path("leg-back-left", ST, [(-.004, .100, -.215, .018), (-.264, .0175, -.073, .018)], BB, STEEL, rk([-.14, .10, -.14], .09))
    f.path("leg-back-right", ST, [(-.004, .100, -.219, .018), (-.264, .0175, -.361, .018)], BB, STEEL, rk([-.14, .10, -.29], .09))
    f.path("leg-front", ST, [(.004, .100, -.217, .018), (.144, .0175, -.217, .018)], BB, STEEL, rk([.144, .10, -.217], .018))
    f.path("cradle-arm", ST, [(0, .112, -.217, .018), (-.208, .112, -.217, .018)], BB, STEEL, rk([0, .112, -.217], .018))
    f.board("yoke-bar", ST, [(.010, -.072), (.010, .072), (-.120, .072), (-.120, .040), (-.026, .040), (-.026, -.040), (-.120, -.040), (-.120, -.072)], .390, .426, BB, STEEL, rk([.010, .426, -.289]))

    f.turned("body-tube", S, [(0, 0), (0, .031), (.260, .024), (.522, .018), (.522, 0)], MU, BRASS, rk(W(f, S, .26), .26, near=-.248))
    f.path("bow", S, bow([(160, .031), (215, .0325), (270, .034), (325, .035), (356, .036)]), MU, BRASS, rk([-.196, .19, -.217], .085, near=-.253))
    for k in KEYS:
        cup(f, k, .025, 0, .018, CR)
    lathe(f, "bell", B, [(0, .037), (.120, .041), (.240, .052), (.300, .0625), (.325, .0625)], [(.325, .050), (.240, .040), (.120, .029), (0, .025)], MU, BRASS, (3.2795, 2.030, 1.531))
    lathe(f, "wear-bell", B, [(.240, .0536), (.290, .0624)], [(.290, .0600), (.240, .0512)], OR, WORN, (3.2797, 2.0302, 1.5312))
    disc(f, "bell-rim", B, .3252, .0625, MU, (3.2700, 2.031, 1.532))
    disc(f, "bell-lining", B, .3256, .050, BB, (3.2695, 2.032, 1.533))
    f.turned("bell-lining", B, [(.150, .0318), (.240, .040), (.321, .0497), (.321, .042), (.240, .032), (.150, .024)], BB, BRASS, 0, views=())
    f.slab("bell-keys", B, [(.085, -.032), (.200, -.032), (.215, -.017), (.215, .032), (.100, .032), (.085, .017)], -.283, -.257, CR, NICKEL, rk(W(f, B, .15), .06, near=-.283), role="detail", world=False)
    f.path("neck-tube", N, [(-.1385, .7334, -.217, .018), (-.132, .782, -.217, .018), (-.150, .818, -.217, .018), (-.2157, .8347, -.217, .018)], MU, BRASS, rk([-.17, .80, -.217], .05, near=-.235))
    f.turned("mouthpiece", MP, [(0, 0), (0, .019), (.050, .019), (.094, .010), (.094, 0)], BB, EBONITE, rk(W(f, MP, .05), .05, near=-.236))
    for tag, za, zb in (("left", -.206, -.170), ("right", -.228, -.264)):
        f.path("strap-cord-" + tag, SP, [(-.226, .486, za, .014), (-.337, .110, zb, .014)], BB, NYLON, rk([-.226, .486, min(za, zb)], .014))
    f.slab("strap-pad", SP, [(-.370, .043), (-.319, .043), (-.319, .112), (-.370, .112)], -.279, -.155, TE, NEOPRENE, rk([-.319, .112, -.279]))
    n = len(f.body)
    drawn = decisions(
        ("4.4 mm of saxophone: a mustard J with an open, dark bell and one orange band under its rim, six cream dots down the front and one cream block on the bell, a black mouthpiece; a black tripod with a fork; a teal case with a black lid rim.", "4,4 mm Saxophon: ein senfgelbes J mit offenem, dunklem Becher und einem orangen Band unter dem Rand, sechs cremefarbene Punkte an der Vorderseite und ein cremefarbener Block am Becher, ein schwarzes Mundstück; ein schwarzes Dreibein mit Gabel; ein petrolfarbener Koffer mit schwarzem Deckelrand."),
        ("Smallest feature 50 mm, thinnest carrier 36 mm: every cup 50 mm (true 21 to 35), legs, column, arm, neck and mouthpiece 36 to 40 mm (true 14 to 27), tube top 36 mm (29), fork prongs 32 mm, cords 28 mm (8), bell wall 12 mm, case walls 20 mm (6); pen 0.1 mm.", "Kleinstes Merkmal 50 mm, dünnster Träger 36 mm: jeder Deckel 50 mm (wahr 21 bis 35), Beine, Säule, Arm, Hals und Mundstück 36 bis 40 mm (wahr 14 bis 27), Rohrende 36 mm (29), Gabelzinken 32 mm, Kordeln 28 mm (8), Becherwand 12 mm, Kofferwände 20 mm (6); Stift 0,1 mm."),
        ("Against 1:100: grip and posts into one dark lug that reaches the case wall, feet into the legs, pad into the arm, bar and prongs into one fork plate, guard into a block without windows, ligature into the mouthpiece, valance and lid wall into one black rim, lid pad and bow block into one cream bed; of three worn bands only the one under the bell rim stays.", "Gegenüber 1:100: Griff und Stützen zu einer dunklen Lasche, die bis an die Kofferwand reicht, Füsse in die Beine, Polster in den Arm, Stange und Zinken zu einer Gabelplatte, Bügel zu einem Block ohne Fenster, Blattschraube ins Mundstück, Fuge und Deckelwand zu einem schwarzen Rand, Deckelpolster und Knieblock zu einem cremefarbenen Bett; von drei abgegriffenen Bändern bleibt nur das unter dem Becherrand."),
        ("Palm and side keys, low C key, thumb hook, latches, scuff, sticker ghost, beads of the tube.", "Palm- und Seitenklappen, tiefes C, Daumenhaken, Schlösser, Scheuerstelle, Aufkleberschatten, Wülste des Rohrs."))
    modelled = decisions(
        (f"{n} unlit solids: turned tube and mouthpiece, hollow bell, bars for bow, neck, legs and cords, plates for case, fork and keys.", f"{n} unbeleuchtete Volumen: gedrehtes Rohr und Mundstück, hohler Becher, Stäbe für Knie, Hals, Beine und Kordeln, Platten für Koffer, Gabel und Klappen."),
        ("The bell stays open: a shell of 12 mm with a dark skin of 8 mm; the case stays a tray with a wall ring of 20 mm in two halves, a floor and a cream bed, the lid a ring in two halves under a top.", "Der Becher bleibt offen: eine Schale von 12 mm mit dunkler Haut von 8 mm; der Koffer bleibt eine Wanne mit Wandring von 20 mm in zwei Hälften, Boden und cremefarbenem Bett, der Deckel ein Ring in zwei Hälften unter einer Decke."),
        ("The six cups overlap along the tube and still turn on their own bones; the fork prongs reach 6 mm into the bell wall.", "Die sechs Deckel überlappen entlang des Rohrs und drehen weiterhin an ihren eigenen Knochen; die Gabelzinken reichen 6 mm in die Becherwand."),
        ("The discs of the bell mouth are drawing only; the parts omitted from the drawing have no solid.", "Die Scheiben der Bechermündung sind nur gezeichnet; die in der Zeichnung weggelassenen Teile haben kein Volumen."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    box, lbox = (0, .686, .028, .321, (.040, .055, .090, .045), 2), (0, .686, -.293, 0, (.040, .055, .090, .045), 2)
    f.board("base-bottom", C, tray(*box), -.072, -.056, TE, SHELL, ck(.083, .263, .016))
    f.board("bed-pad", C, tray(.028, .658, .056, .293, (.012, .027, .062, .017), 2), -.056, -.040, BB, PLUSH, ck(.111, .235, .032))
    walls(f, "base-wall", C, box, .030, -.056, .023, TE, SHELL, ck(.083, .263, .095))
    f.board("handle-grip", C, [(.273, -.015), (.413, -.015), (.413, .031), (.273, .031)], -.022, .022, BB, PVC, ck(.040, -.010, .094))
    walls(f, "lid-wall", L, lbox, .030, 0, .033, TE, SHELL, ck(.083, .263, .128))
    f.board("lid-top", L, tray(*lbox), .033, .063, TE, SHELL, ck(.083, .263, .158))

    f.stack("column", ST, [(.090, 0, .025, .025, 2), (.412, 0, .022, .022, 2)], BB, STEEL, rk([0, .412, -.217], .025), zc=-.217)
    f.path("leg-back-left", ST, [(-.004, .100, -.215, .025), (-.259, .0245, -.078, .025)], BB, STEEL, rk([-.14, .10, -.14], .09))
    f.path("leg-back-right", ST, [(-.004, .100, -.219, .025), (-.259, .0245, -.356, .025)], BB, STEEL, rk([-.14, .10, -.29], .09))
    f.path("leg-front", ST, [(.004, .100, -.217, .025), (.139, .0245, -.217, .025)], BB, STEEL, rk([.139, .10, -.217], .025))
    f.path("cradle-arm", ST, [(0, .105, -.217, .025), (-.201, .105, -.217, .025)], BB, STEEL, rk([0, .105, -.217], .025))
    f.board("yoke-bar", ST, [(.012, -.076), (.012, .076), (-.120, .076), (-.120, .030), (-.038, .030), (-.038, -.030), (-.120, -.030), (-.120, -.076)], .390, .426, BB, STEEL, rk([.012, .426, -.293]))

    f.turned("body-tube", S, [(0, 0), (0, .034), (.260, .029), (.522, .025), (.522, 0)], MU, BRASS, rk(W(f, S, .26), .26, near=-.251))
    f.path("bow", S, bow([(165, .034), (215, .035), (270, .035), (325, .036), (355, .037)]), MU, BRASS, rk([-.196, .19, -.217], .085, near=-.254))
    for k in KEYS:
        cup(f, k, .026, -.012, .022, CR)
    f.turned("bell", B, [(0, 0), (0, .038), (.150, .046), (.270, .062), (.325, .064), (.325, 0)], MU, BRASS, (3.281, 2.030, 1.531))
    f.turned("bell-mouth", B, [(.325, 0), (.325, .050), (.333, .050), (.333, 0)], BB, BRASS, (3.267, 2.032, 1.533))
    f.path("neck-tube", N, [(-.1385, .7334, -.217, .025), (-.131, .790, -.217, .025), (-.165, .822, -.217, .025), (-.2157, .8347, -.217, .025)], MU, BRASS, rk([-.17, .80, -.217], .05, near=-.242))
    f.turned("mouthpiece", MP, [(0, 0), (0, .025), (.060, .024), (.094, .014), (.094, 0)], BB, EBONITE, rk(W(f, MP, .05), .05, near=-.243))
    f.path("strap-cord", SP, [(-.2186, .4898, -.217, .022), (-.262, .330, -.217, .022), (-.325, .120, -.217, .024), (-.343, .066, -.217, .028)], TE, NYLON, rk([-.2186, .49, -.217], .022))
    n = len(f.body)
    drawn = decisions(
        ("The sign of a saxophone, 1.7 mm high: a mustard J with a flared end and a dark mouth, six cream dots down its front, a hooked neck with a black tip, a teal stroke down its back, on a black tripod with a fork; beside it a teal slab with a black lug for the grip.", "Das Zeichen eines Saxophons, 1,7 mm hoch: ein senfgelbes J mit ausgestelltem Ende und dunkler Mündung, sechs cremefarbene Punkte an der Vorderseite, ein gebogener Hals mit schwarzer Spitze, ein petrolfarbener Strich am Rücken, auf einem schwarzen Dreibein mit Gabel; daneben eine petrolfarbene Platte mit schwarzer Grifflasche."),
        ("Every carrier is 50 mm, 0.1 mm on paper: legs, column, arm, neck and mouthpiece (true 14 to 27 mm), the strap 44 to 56 mm (8), the tube top 50 mm (29), each key dot 52 mm, fork prongs 46 mm, case walls 30 mm (6); the feet are drawn in, so the outer sizes stay those of the realistic drawing; pen 0.1 mm.", "Jeder Träger misst 50 mm, 0,1 mm auf dem Papier: Beine, Säule, Arm, Hals und Mundstück (wahr 14 bis 27 mm), der Gurt 44 bis 56 mm (8), das Rohrende 50 mm (29), jeder Klappenpunkt 52 mm, Gabelzinken 46 mm, Kofferwände 30 mm (6); die Füsse sind eingerückt, die Aussenmasse bleiben also die der realistischen Zeichnung; Stift 0,1 mm."),
        ("Against 1:200: both cords and the pad into one strap stroke that thickens downwards, lid ring and top into one teal, bed into a dark floor, the bell closed by a dark mouth disc; three inks and black.", "Gegenüber 1:200: beide Kordeln und das Polster zu einem nach unten dicker werdenden Gurtstrich, Deckelring und Decke in einem Petrol, Bett zu einem dunklen Boden, der Becher durch eine dunkle Mündungsscheibe geschlossen; drei Farben und Schwarz."),
        ("Bell keys, the hollow of the bell, and every trace of use.", "Becherklappen, die Höhlung des Bechers und alle Gebrauchsspuren."))
    modelled = decisions(
        (f"{n} unlit solids: a turned tube, a bow bar, a closed bell with a mouth disc, six key dots on their bones, neck, mouthpiece, strap, a tripod with fork and a case tray under a hollow lid.", f"{n} unbeleuchtete Volumen: ein gedrehtes Rohr, ein Kniestab, ein geschlossener Becher mit Mündungsscheibe, sechs Klappenpunkte an ihren Knochen, Hals, Mundstück, Gurt, ein Dreibein mit Gabel und eine Kofferwanne unter einem hohlen Deckel."),
        ("The case base stays a tray with a teal bottom of 16 mm, a wall ring of 30 mm in two halves and a dark bed 32 mm above the ground, so the packed instrument is seen in it and the carried case is teal from below; the lid is a ring in two halves under a top; the bell is solid, its mouth a disc of 8 mm.", "Das Kofferunterteil bleibt eine Wanne mit petrolfarbenem Boden von 16 mm, Wandring von 30 mm in zwei Hälften und dunklem Bett 32 mm über dem Grund, das verpackte Instrument ist also darin zu sehen und der getragene Koffer von unten petrolfarben; der Deckel ist ein Ring in zwei Hälften unter einer Decke; der Becher ist massiv, seine Mündung eine Scheibe von 8 mm."),
        ("The key dots sit 12 mm deep in the tube and overlap each other; the fork prongs reach into the bell.", "Die Klappenpunkte sitzen 12 mm tief im Rohr und überlappen einander; die Gabelzinken reichen in den Becher."),
        ("The parts omitted from the drawing have no solid.", "Die in der Zeichnung weggelassenen Teile haben kein Volumen."))
    f.write(drawn, modelled)


for scale in (s50, s100, s200, s500):
    scale()
