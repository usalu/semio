"""❄️ A four-way ceiling cassette upside down on foam on a Euro pallet: a navy octagonal tub whose dust line glows as a cyan belt under the lifted drain pan, a cyan funnel round the impeller, two copper stubs with magenta crimped blades, and beside it the wider holo grille panel with four cyan louvres.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from math import cos, sin, tau
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import box, octa, r4
from fine_lines import fine_lines
from paint_order import paint_order


def tray(sheet, bone, sid, swatch, material, outline, holes, v0, v1):
    """🕳️ A lying plate with openings: the outline (u, w) without its `holes` pushed along the bone normal from `v0` to `v1`; the plan shows the openings, elevation and front the outline."""
    order = sheet._order(bone, [[a, v, b] for a, b in outline for v in (v0, v1)], 0)
    flip = lambda ring: [[r4(b), r4(a)] for a, b in ring]
    sheet._solid(bone, sid, swatch, material, "body", {"kind": "extrude", "plane": "zx", "profile": flip(outline), "holes": [flip(hole) for hole in holes], "from": r4(v0), "to": r4(v1)})
    placed = {"solid": {"kind": "extruded", "sweep": "v", "z0": r4(v0), "z1": r4(v1)}}
    ring = lambda points: "M " + " L ".join(f"{r4(a)} {r4(b)}" for a, b in points) + " Z"
    sheet._shape(bone, sid, swatch, "body", order, {"kind": "path", "d": " ".join(map(ring, [outline, *holes])), **placed}, "p")
    sheet._shape(bone, sid, swatch, "body", order, {"kind": "poly", "points": [[r4(a), r4(b)] for a, b in outline], "closed": True, **placed}, "ef")


def funnel(sheet, sid, swatch, material, v0, v1, r0, r1, wall):
    """🌪️ The octagonal bellmouth in the pan of the bone `unit`: a hollow frustum of half width `r0` at `v0` and `r1` at `v1` with the skin `wall`."""
    swap = lambda r: [[r4(b), r4(a)] for a, b in octa(0, 0, r)]
    sheet._solid("unit", sid, swatch, material, "body", {"kind": "extrude", "plane": "zx", "profile": swap(r1), "holes": [swap(r1 - wall)], "from": v0, "to": v1, "taperTo": [r4(r0 / r1), 1]})
    order = sheet._order("unit", [[a, v, b] for a in (-r1, r1) for b in (-r1, r1) for v in (v0, v1)], 0)
    ring = lambda r: "M " + " L ".join(f"{r4(a)} {r4(b)}" for a, b in octa(0, 0, r)) + " Z"
    sheet._shape("unit", sid, swatch, "body", order, {"kind": "path", "d": f"{ring(r1)} {ring((r1 - wall) * r0 / r1)}", "solid": {"kind": "extruded", "sweep": "v", "z0": v0, "z1": v1}}, "p")
    side = {"kind": "poly", "closed": True}
    sheet._shape("unit", sid, swatch, "body", order, {**side, "points": [[-r0, v0], [r0, v0], [r1, v1], [-r1, v1]], "solid": {"kind": "extruded", "sweep": "w", "z0": -r1, "z1": r1}}, "e")
    sheet._shape("unit", sid, swatch, "body", order, {**side, "points": [[v0, -r0], [v0, r0], [v1, r1], [v1, -r1]], "solid": {"kind": "extruded", "sweep": "u", "z0": -r1, "z1": r1}}, "f")


def slots(near, far, half):
    """🪟️ The four long outlets about the centre, `near` to `far` from it and `half` to either side."""
    return [box(near, -half, far, half), box(-half, near, half, far), box(-far, -half, -near, half), box(-half, -far, half, -near)]


def peg(sheet, bone, sid, swatch, material, u0, u1, v, w, r):
    """🔩 An octagonal rod parallel to its bone through (`v`, `w`)."""
    sheet.bar(bone, sid, swatch, octa(v, w, r), u0, u1, mat=material, role="body")


s = Plant("used-ceiling-cassette-fan-coil", "galvanised-steel", "abs-yellowed", "🧱️components")
fine, half, coarse, speck = s.sheets
s.cut("""
sail pallet skid-a D@softwood|-.4 -.3 -.6 0 .6 0 .6 .014 .59 .024 -.59 .024 -.6 .014|-.4 -.3 -.6 0 .6 0 .6 .03 -.6 .03|-|-
sail pallet skid-b D@softwood|-.0725 .0725 -.6 0 .6 0 .6 .014 .59 .024 -.59 .024 -.6 .014|-.075 .075 -.6 0 .6 0 .6 .03 -.6 .03|-|-
sail pallet skid-c D@softwood|.3 .4 -.6 0 .6 0 .6 .014 .59 .024 -.59 .024 -.6 .014|.3 .4 -.6 0 .6 0 .6 .03 -.6 .03|-|-
cross pallet portal-rear H@softwood|0 .145 .024 -.4 .024 -.3 .08 -.3 .1 -.28 .1 -.0925 .08 -.0725 .024 -.0725 .024 .0725 .08 .0725 .1 .0925 .1 .28 .08 .3 .024 .3 .024 .4 .12 .4 .12 -.4|0 .15 .03 -.4 .03 -.3 .07 -.3 .09 -.28 .09 -.095 .07 -.075 .03 -.075 .03 .075 .07 .075 .09 .095 .09 .28 .07 .3 .03 .3 .03 .4 .115 .4 .115 -.4|0 .16 0 -.4 0 -.28 .05 -.28 .05 -.08 0 -.08 0 .08 .05 .08 .05 .28 0 .28 0 .4 .09 .4 .09 -.4|-
cross pallet portal-middle H@softwood|.5275 .6725 .024 -.4 .024 -.3 .08 -.3 .1 -.28 .1 -.0925 .08 -.0725 .024 -.0725 .024 .0725 .08 .0725 .1 .0925 .1 .28 .08 .3 .024 .3 .024 .4 .12 .4 .12 -.4|.525 .675 .03 -.4 .03 -.3 .07 -.3 .09 -.28 .09 -.095 .07 -.075 .03 -.075 .03 .075 .07 .075 .09 .095 .09 .28 .07 .3 .03 .3 .03 .4 .115 .4 .115 -.4|.52 .68 0 -.4 0 -.28 .05 -.28 .05 -.08 0 -.08 0 .08 .05 .08 .05 .28 0 .28 0 .4 .09 .4 .09 -.4|-
cross pallet portal-front H@softwood|1.055 1.2 .024 -.4 .024 -.3 .08 -.3 .1 -.28 .1 -.0925 .08 -.0725 .024 -.0725 .024 .0725 .08 .0725 .1 .0925 .1 .28 .08 .3 .024 .3 .024 .4 .12 .4 .12 -.4|1.05 1.2 .03 -.4 .03 -.3 .07 -.3 .09 -.28 .09 -.095 .07 -.075 .03 -.075 .03 .075 .07 .075 .09 .095 .09 .28 .07 .3 .03 .3 .03 .4 .115 .4 .115 -.4|1.04 1.2 0 -.4 0 -.28 .05 -.28 .05 -.08 0 -.08 0 .08 .05 .08 .05 .28 0 .28 0 .4 .09 .4 .09 -.4|-
cross pallet board-1 L@softwood|0 1.2 .12 -.4 .12 -.255 .134 -.255 .144 -.265 .144 -.39 .134 -.4|0 1.2 .115 -.4 .115 -.15 .144 -.15 .144 -.4|-|-
cross pallet board-2 D@softwood|0 1.2 .12 -.214 .12 -.114 .134 -.114 .144 -.124 .144 -.204 .134 -.214|-|-|-
cross pallet board-3 L@softwood|0 1.2 .12 -.0725 .12 .0725 .134 .0725 .144 .0625 .144 -.0625 .134 -.0725|0 1.2 .115 -.11 .115 .11 .144 .11 .144 -.11|-|-
cross pallet board-4 D@softwood|0 1.2 .12 .114 .12 .214 .134 .214 .144 .204 .144 .124 .134 .114|-|-|-
cross pallet board-5 L@softwood|0 1.2 .12 .255 .12 .4 .134 .4 .144 .39 .144 .265 .134 .255|0 1.2 .115 .15 .115 .4 .144 .4 .144 .15|-|-
slab pallet deck L@softwood|-|-|.09 .144 0 -.4 1.2 -.4 1.2 .4 0 .4|-
sail pallet pallet-block D@softwood|-|-|-|-.42 .42 -.6 0 .6 0 .6 .104 .53 .174 -.53 .174 -.6 .104
slab pallet foam-sheet O@pe-foam|.144 .174 .16 -.375 .185 -.4 1.015 -.4 1.04 -.375 1.04 .375 1.015 .4 .185 .4 .16 .375|.144 .174 .16 -.36 .2 -.4 1.0 -.4 1.04 -.36 1.04 .36 1.0 .4 .2 .4 .16 .36|.144 .174 .16 -.4 1.04 -.4 1.04 .4 .16 .4|-
sail strips foam-strip-near V@pe-foam|-.475 .475 .925 0 .975 0 .975 .045 .965 .055 .935 .055 .925 .045|-.475 .475 .925 0 .975 0 .975 .055 .925 .055|-.475 .475 .925 0 .975 0 .975 .055 .925 .055|-
sail strips foam-strip-far V@pe-foam|-.475 .475 1.475 0 1.525 0 1.525 .045 1.515 .055 1.485 .055 1.475 .045|-.475 .475 1.475 0 1.525 0 1.525 .055 1.475 .055|-.475 .475 1.475 0 1.525 0 1.525 .055 1.475 .055|-
slab unit base-plate D|-.145 -.115 -.35 -.42 .35 -.42 .42 -.35 .42 .35 .35 .42 -.35 .42 -.42 .35 -.42 -.35|-.145 -.11 -.35 -.42 .35 -.42 .42 -.35 .42 .35 .35 .42 -.35 .42 -.42 .35 -.42 -.35|-.145 -.1 -.34 -.42 .34 -.42 .42 -.34 .42 .34 .34 .42 -.34 .42 -.42 .34 -.42 -.34|-
slab unit casing H|-|-|-|-.145 -.055 -.32 -.42 .32 -.42 .42 -.32 .42 .32 .32 .42 -.32 .42 -.42 .32 -.42 -.32
slab unit dust-belt C|-|-|-|-.055 .05 -.32 -.42 .32 -.42 .42 -.32 .42 .32 .32 .42 -.32 .42 -.42 .32 -.42 -.32
sail unit control-box L@painted-steel|-.471 -.42 -.2 .226 -.188 .214 .048 .214 .06 .226 .06 .342 .048 .354 -.188 .354 -.2 .342|-.475 -.42 -.2 .234 -.18 .214 .04 .214 .06 .234 .06 .334 .04 .354 -.18 .354 -.2 .334|-.475 -.42 -.2 .214 .06 .214 .06 .314 .02 .354 -.16 .354 -.2 .314|-
sail unit type-plate C@aluminium-label|-.475 -.471 -.165 .3 -.065 .3 -.065 .325 -.075 .335 -.165 .335|-|-|-
sail unit scuff L|-.423 -.42 .13 .26 .22 .26 .27 .31 .2 .31 .175 .335 .13 .29|-|-|-
cross unit lug-front-left O|.3 .36 -.105 .42 -.105 .46 -.09 .46 -.045 .432 -.045 .42|.3 .36 -.11 .42 -.11 .46 -.085 .46 -.045 .435 -.045 .42|.295 .365 -.115 .42 -.115 .465 -.08 .465 -.045 .42|-
cross unit lug-front-right O|.3 .36 -.105 -.42 -.105 -.46 -.09 -.46 -.045 -.432 -.045 -.42|.3 .36 -.11 -.42 -.11 -.46 -.085 -.46 -.045 -.435 -.045 -.42|.295 .365 -.115 -.42 -.115 -.465 -.08 -.465 -.045 -.42|-
cross unit lug-rear-left O|-.36 -.3 -.105 .42 -.105 .46 -.09 .46 -.045 .432 -.045 .42|-.36 -.3 -.11 .42 -.11 .46 -.085 .46 -.045 .435 -.045 .42|-.365 -.295 -.115 .42 -.115 .465 -.08 .465 -.045 .42|-
cross unit lug-rear-right O|-.36 -.3 -.105 -.42 -.105 -.46 -.09 -.46 -.045 -.432 -.045 -.42|-.36 -.3 -.11 -.42 -.11 -.46 -.085 -.46 -.045 -.435 -.045 -.42|-.365 -.295 -.115 -.42 -.115 -.465 -.08 -.465 -.045 -.42|-
slab unit crimp-supply M@copper|-.065 -.049 .466 -.231 .49 -.24 .49 -.2 .466 -.209|-.071 -.043 .465 -.234 .49 -.25 .49 -.19 .465 -.206|-|-
slab unit crimp-return M@copper|.005 .021 .466 -.231 .49 -.24 .49 -.2 .466 -.209|-.001 .027 .465 -.234 .49 -.25 .49 -.19 .465 -.206|-|-
slab unit stub-pair M@copper|-|-|-.08 .03 .42 -.25 .46 -.25 .49 -.23 .49 -.21 .46 -.19 .42 -.19|-.08 .045 .42 -.27 .495 -.27 .495 -.17 .42 -.17
slab unit lime-front O@aluminium-label|.145 .147 .262 -.09 .3 -.13 .322 -.06 .3 .05 .275 .1 .255 .02|-|-|-
slab unit lime-rear O@aluminium-label|.145 .147 -.32 .03 -.29 -.05 -.262 .04 -.28 .15 -.31 .12|-|-|-
turn fan motor H@abs-black|1 0 .065 .114 .065|1 0 .07 .106 .07|-|-
turn fan backplate D@abs-black|1 .106 .208 .118 .208|1 .096 .205 .126 .205|1 .01 .19 .13 .19|-
turn fan hub L@abs-black|1 .118 .08 .166 .05|1 .126 .085 .185 .055|1 .13 .11 .2 .07|-
facet louvre-front louvre-front C|-.28 .28 -.03 .001 -.018 .0075 .018 .0075 .03 .001 .018 -.0055 -.018 -.0055|-.28 .28 -.03 0 -.02 .01 .02 .01 .03 0 .02 -.01 -.02 -.01|-|-
facet louvre-left louvre-left C|-.28 .28 -.03 .001 -.018 .0075 .018 .0075 .03 .001 .018 -.0055 -.018 -.0055|-.28 .28 -.03 0 -.02 .01 .02 .01 .03 0 .02 -.01 -.02 -.01|-|-
facet louvre-rear louvre-rear C|-.28 .28 -.03 .001 -.018 .0075 .018 .0075 .03 .001 .018 -.0055 -.018 -.0055|-.28 .28 -.03 0 -.02 .01 .02 .01 .03 0 .02 -.01 -.02 -.01|-|-
facet louvre-right louvre-right C|-.28 .28 -.03 .001 -.018 .0075 .018 .0075 .03 .001 .018 -.0055 -.018 -.0055|-.28 .28 -.03 0 -.02 .01 .02 .01 .03 0 .02 -.01 -.02 -.01|-|-
slab panel yellowing V|.0225 .0235 -.47 -.4 -.45 -.42 -.435 -.3 -.445 -.1 -.43 .05 -.45 .26 -.47 .3|-|-|-
slab panel receiver-window D|.0225 .0245 .35 -.395 .4 -.395 .4 -.35 .385 -.335 .35 -.335|-|-|-
slab grille filter-plate D|-.017 .003 .003 -.287 .577 -.287 .577 .287 .003 .287|-.017 .002 .005 -.285 .575 -.285 .575 .285 .005 .285|-.02 0 0 -.29 .58 -.29 .58 .29 0 .29|-
facet grille slat-1 L|-.28 .28 .02 .003 .055 .003 .067 .02 .032 .02|-.28 .28 .02 .002 .08 .002 .08 .02 .02 .02|-.29 .29 0 0 .1 0 .1 .02 0 .02|-
facet grille slat-2 L|-.28 .28 .11 .003 .145 .003 .157 .02 .122 .02|-.28 .28 .14 .002 .2 .002 .2 .02 .14 .02|-.29 .29 .16 0 .26 0 .26 .02 .16 .02|-
facet grille slat-3 L|-.28 .28 .2 .003 .235 .003 .247 .02 .212 .02|-.28 .28 .26 .002 .32 .002 .32 .02 .26 .02|-.29 .29 .32 0 .42 0 .42 .02 .32 .02|-
facet grille slat-4 L|-.28 .28 .29 .003 .325 .003 .337 .02 .302 .02|-.28 .28 .38 .002 .44 .002 .44 .02 .38 .02|-.29 .29 .48 0 .58 0 .58 .02 .48 .02|-
facet grille slat-5 L|-.28 .28 .38 .003 .415 .003 .427 .02 .392 .02|-.28 .28 .5 .002 .56 .002 .56 .02 .5 .02|-|-
facet grille slat-6 L|-.28 .28 .47 .003 .505 .003 .517 .02 .482 .02|-|-|-
slab grille latch C|.003 .018 .535 -.05 .565 -.05 .565 .05 .535 .05|-|-|-
slab panel grille-field H|-|-|-|-.0775 .01 -.29 -.29 .29 -.29 .29 .29 -.29 .29
""")

tray(fine, "unit", "casing", "hull", None, box(-.42, -.42, .42, .42, .07), [box(-.39, -.39, .39, .39, .06)], -.115, .062)
tray(fine, "unit", "dust-belt", "cyan", "galvanised-steel", box(-.424, -.424, .424, .424, .0717), [box(-.39, -.39, .39, .39, .06)], .062, .085)
tray(fine, "unit", "drain-pan", "hull-lift", "eps", box(-.42, -.42, .42, .42, .07), [octa(0, 0, .234), *slots(.335, .395, .28)], .085, .145)
funnel(fine, "bellmouth", "cyan", "abs-black", .085, .147, .212, .242, .014)
for index, v in ((0, -.057), (1, .013)):
    name = ("supply", "return")[index]
    peg(fine, "unit", f"sleeve-{name}", "hull-deep", "elastomer-foam", .42, .448, v, -.22, .022)
    peg(fine, "unit", f"stub-{name}", "cyan", "copper", .448, .468, v, -.22, .0125)
    peg(half, "unit", f"stub-{name}", "cyan", "copper", .42, .467, v, -.22, .02)
peg(fine, "unit", "drain-stub", "visor", "pvc", .42, .47, -.09, .22, .017)
peg(half, "unit", "drain-stub", "visor", "pvc", .42, .47, -.09, .22, .02)
for blade in range(7):
    a = tau * blade / 7
    turned = [[v * cos(a) - w * sin(a), v * sin(a) + w * cos(a)] for v, w in ((.088, -.012), (.15, .012), (.203, .066), (.19, .086), (.138, .04), (.08, .012))]
    fine.bar("fan", f"blade-{blade + 1}", "holo", turned, .118, .204, mat="abs-black", role="body")
star = [[r * cos(tau * k / 7 + turn), r * sin(tau * k / 7 + turn)] for k in range(7) for r, turn in ((.085, -.12), (.2, .28), (.18, .55), (.1, .42))]
half.bar("fan", "impeller", "holo", star, .126, .2, mat="abs-black", role="body")

tray(half, "unit", "casing", "hull", None, box(-.42, -.42, .42, .42, .07), [box(-.38, -.38, .38, .38, .055)], -.11, .055)
tray(half, "unit", "dust-belt", "cyan", "galvanised-steel", box(-.427, -.427, .427, .427, .0729), [box(-.38, -.38, .38, .38, .055)], .055, .085)
tray(half, "unit", "drain-pan", "hull-lift", "eps", box(-.42, -.42, .42, .42, .07), [octa(0, 0, .234), *slots(.33, .393, .28)], .085, .145)
funnel(half, "bellmouth", "cyan", "abs-black", .085, .149, .212, .25, .024)

tray(coarse, "unit", "casing", "hull", None, box(-.42, -.42, .42, .42, .08), [box(-.36, -.36, .36, .36, .05)], -.1, .03)
tray(coarse, "unit", "dust-belt", "cyan", "galvanised-steel", box(-.43, -.43, .43, .43, .083), [box(-.36, -.36, .36, .36, .05)], .03, .085)
tray(coarse, "unit", "drain-pan", "hull-lift", "eps", box(-.42, -.42, .42, .42, .08), [octa(0, 0, .22), *slots(.305, .365, .25)], .085, .145)
funnel(coarse, "bellmouth", "cyan", "abs-black", .085, .153, .21, .255, .05)

tray(speck, "unit", "drain-pan", "hull-lift", "eps", box(-.42, -.42, .42, .42, .1), [octa(0, 0, .23)], .05, .145)

field = box(-.29, -.29, .29, .29)
tray(fine, "panel", "panel-frame", "holo", None, box(-.475, -.475, .475, .475, .028), [field, *slots(.34, .41, .283)], -.0225, .0225)
tray(half, "panel", "panel-frame", "holo", None, box(-.475, -.475, .475, .475, .03), [field, *slots(.34, .41, .283)], -.0225, .0225)
tray(coarse, "panel", "panel-frame", "holo", None, box(-.475, -.475, .475, .475, .04), [field, *slots(.345, .405, .27)], -.0225, .0225)
tray(coarse, "panel", "outlet-light", "cyan", None, box(-.44, -.44, .44, .44), [field], -.018, .012)
tray(speck, "panel", "panel-slab", "holo", None, box(-.475, -.475, .475, .475, .1), [field], -.0775, .0225)

for name, side in (("front-left", 1), ("front-right", -1), ("rear-left", 1), ("rear-right", -1)):
    ahead = name.startswith("front")
    up = -1 if ahead else 1
    fine.tube(f"rod-{name}", f"rod-{name}", "holo", [(0, .0075), (.4, .0075)], mat="galvanised-steel", role="body")
    peg(fine, f"rod-{name}", f"nut-{name}", "hull-deep", "galvanised-steel", .018, .034, 0, 0, .0095)
    peg(half, f"rod-{name}", f"rod-{name}", "holo", "galvanised-steel", 0, .4, up * .005, 0, .0105)
    peg(coarse, f"rod-{name}", f"rod-{name}", "holo", "galvanised-steel", 0, .4, up * .012, side * (.014 if ahead else -.014), .018)

s.finish(
    ["A used ceiling cassette lies upside down on foam on a Euro pallet: a navy octagonal tub, the dust line under its drain pan glowing as a cyan belt, a cyan funnel round the impeller, two copper stubs ending in magenta crimped blades; beside it the wider holo grille panel with four cyan louvres.",
     "Eine gebrauchte Deckenkassette liegt kopfüber auf Schaumstoff auf einer Europalette: eine marineblaue achteckige Wanne, der Staubrand unter der Kondensatwanne leuchtet als zyanblauer Gürtel, ein zyanblauer Trichter um das Laufrad, zwei Kupferstutzen mit magentafarbenen Quetschenden; daneben die breitere Holo-Blende mit vier zyanblauen Lamellen.",
     "A body of 0.84 by 0.84 by 0.29 m with corners cut by 70 mm on a pallet of 1.2 by 0.8 by 0.144 m and 30 mm of foam, a panel of 0.95 by 0.95 m and 45 mm on two strips of 55 mm; 2.3 m long and 0.48 m high in all.",
     "Ein Gehäuse von 0,84 mal 0,84 mal 0,29 m mit um 70 mm gekappten Ecken auf einer Palette von 1,2 mal 0,8 mal 0,144 m und 30 mm Schaumstoff, eine Blende von 0,95 mal 0,95 m und 45 mm auf zwei Streifen von 55 mm; insgesamt 2,3 m lang und 0,48 m hoch."],
    [["The casing is an open tub under the pan, so the four outlets and the octagonal mouth look down into it; the bellmouth is a hollow funnel, the wheel seven swept holo blades between a deep disc and a raised hub; the pallet is three portals with 45° haunches on three skids under five boards in two navy steps; each louvre is a faceted lens on its own pivot, the grille six leaning slats over the deep filter plate; hanger rods are 15 mm octagons with a deep nut; lime in the pan is two holo shards, the scuff a raised facet, the yellowed edge a visor shard, the type plate cyan.",
      "Das Gehäuse ist eine offene Wanne unter der Kondensatwanne, so blicken die vier Auslässe und der achteckige Mund hinein; die Einlaufdüse ist ein hohler Trichter, das Rad sieben gepfeilte Holo-Schaufeln zwischen einer tiefen Scheibe und einer erhöhten Nabe; die Palette besteht aus drei Portalen mit 45°-Vouten auf drei Kufen unter fünf Brettern in zwei Marinestufen; jede Lamelle ist eine facettierte Linse auf ihrem eigenen Zapfen, das Gitter sechs schräge Stäbe über der tiefen Filterplatte; die Gewindestangen sind Achtecke von 15 mm mit tiefer Mutter; der Kalk in der Wanne sind zwei Holo-Splitter, die Schramme eine erhabene Facette, der vergilbte Rand ein Visiersplitter, das Typenschild zyanblau.",
      "Coil, pump float, shroud ring of the wheel, eight of fourteen grille slats, nail rows, louvre pins.",
      "Register, Pumpenschwimmer, Deckring des Rades, acht von vierzehn Gitterstäben, Nagelreihen, Lamellenzapfen."],
     ["Casing wall 40 mm, belt 30 mm and 7 mm proud, the wheel one seven-toothed star, three wide deck boards, five grille slats of 60 mm, louvres 20 mm thick, stubs 40 mm across without sleeves, crimped blades 60 mm wide, rods 21 mm.",
      "Gehäusewand 40 mm, Gürtel 30 mm und 7 mm vorstehend, das Rad ein siebenzackiger Stern, drei breite Deckbretter, fünf Gitterstäbe von 60 mm, Lamellen 20 mm dick, Stutzen 40 mm dick ohne Manschetten, Quetschenden 60 mm breit, Stangen 21 mm.",
      "Sleeves, nuts, type plate, scuff, lime, yellowed edge, receiver window, latch.",
      "Manschetten, Muttern, Typenschild, Schramme, Kalk, vergilbter Rand, Empfängerfenster, Verriegelung."],
     ["The belt is 55 mm high, the funnel a rim of 50 mm, the outlets move inward to leave a rim of 55 mm; the wheel is a disc with a hub; the four louvres become one cyan plate behind the four openings of the panel; four grille slats of 100 mm; both stubs one magenta wedge; the pallet a deck on three portals; rods 36 mm, set 14 mm aside so that they stay apart.",
      "Der Gürtel ist 55 mm hoch, der Trichter ein Rand von 50 mm, die Auslässe rücken nach innen und lassen einen Rand von 55 mm; das Rad ist eine Scheibe mit Nabe; die vier Lamellen werden eine zyanblaue Platte hinter den vier Öffnungen der Blende; vier Gitterstäbe von 100 mm; beide Stutzen ein magentafarbener Keil; die Palette ein Deck auf drei Portalen; Stangen 36 mm, um 14 mm versetzt, damit sie getrennt bleiben.",
      "Blades, motor, drain stub, skids and single boards of the pallet, movable louvres.",
      "Schaufeln, Motor, Kondensatstutzen, Kufen und einzelne Bretter der Palette, bewegliche Lamellen."],
     ["Seven plates: the pallet with foam as one chamfered block, the body in three layers of which the middle one is the cyan belt of 105 mm and shines up through the octagonal mouth of the pan, one magenta stub block of 100 by 75 mm, the panel as a holo frame from the floor with a sunk navy grille field.",
      "Sieben Platten: die Palette mit Schaumstoff als ein gefaster Block, das Gehäuse in drei Lagen, deren mittlere der zyanblaue Gürtel von 105 mm ist und durch den achteckigen Mund der Wanne nach oben leuchtet, ein magentafarbener Stutzenblock von 100 mal 75 mm, die Blende als Holo-Rahmen vom Boden mit versenktem marineblauem Gitterfeld.",
      "Outlets, wheel, control box, lugs, rods, louvres, foam strips, every trace but the belt.",
      "Auslässe, Rad, Schaltkasten, Laschen, Stangen, Lamellen, Schaumstoffstreifen, alle Spuren außer dem Gürtel."]])
fine_lines(s, {100: 0.12, 200: 0.08, 500: 0.05}, {50: 0.11, 100: 0.1, 200: 0.08, 500: 0.08})
paint_order(s)
