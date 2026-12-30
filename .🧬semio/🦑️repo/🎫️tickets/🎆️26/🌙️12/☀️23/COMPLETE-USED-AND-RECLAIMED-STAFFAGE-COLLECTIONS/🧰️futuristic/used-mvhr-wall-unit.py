"""🌬️ A residential heat recovery unit on a Euro pallet with its front open: four sawn duct stubs of unequal height with cyan cut rims on a pale crown, a deep navy bay in which the hexagonal exchanger glows between four air channels, the grey extract filter pulled out on a magenta cap and the cover leaning behind.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import octa, r4
from fine_lines import fine_lines
from paint_order import paint_order


def pipe(sheet, sid, swatch, material, u, w, v0, v1, outer, inner=0):
    """🧪 An upright octagonal pipe on the bone `unit` about (`u`, `w`) from `v0` to `v1`, open with the clear half width `inner`; a rectangle in both elevations, in plan the octagon or its ring cut open at one corner like the lock seam of a duct."""
    ring = [[r4(a), r4(b)] for a, b in octa(u, w, outer)]
    hole = [[r4(a), r4(b)] for a, b in octa(u, w, inner)] if inner else []
    sheet._solid("unit", sid, swatch, material, "body", {"kind": "extrude", "plane": "zx", "profile": [[b, a] for a, b in ring], **({"holes": [[[b, a] for a, b in hole]]} if hole else {}), "from": r4(v0), "to": r4(v1)})
    order = sheet._order("unit", [[a, v, b] for a, b in ring for v in (v0, v1)], 0)
    above = ring + [ring[0], hole[0], *reversed(hole)] if hole else ring
    side = [[u - outer, v0], [u + outer, v0], [u + outer, v1], [u - outer, v1]]
    front = [[v0, w - outer], [v0, w + outer], [v1, w + outer], [v1, w - outer]]
    for view, points, sweep, span in (("e", side, "w", (w - outer, w + outer)), ("f", front, "u", (u - outer, u + outer)), ("p", above, "v", (v0, v1))):
        sheet._shape("unit", sid, swatch, "body", order, {"kind": "poly", "points": [[r4(a), r4(b)] for a, b in points], "closed": True, "solid": {"kind": "extruded", "sweep": sweep, "z0": r4(span[0]), "z1": r4(span[1])}}, view)


s = Plant("used-mvhr-wall-unit", "painted-steel-aged", "ps-plate", "🧱️components")
fine, half, coarse, speck = s.sheets
s.cut("""
facet pallet skid-right D@pallet-pine|-.4 -.3 0 .012 .012 0 1.188 0 1.2 .012 1.2 .024 0 .024|-|-|-
facet pallet skid-mid D@pallet-pine|-.07 .07 0 .012 .012 0 1.188 0 1.2 .012 1.2 .024 0 .024|-|-|-
facet pallet skid-left D@pallet-pine|.3 .4 0 .012 .012 0 1.188 0 1.2 .012 1.2 .024 0 .024|-|-|-
cross pallet comb-back H@pallet-pine|0 .145 .024 -.4 .122 -.4 .122 .4 .024 .4 .024 .3 .1 .3 .1 .07 .024 .07 .024 -.07 .1 -.07 .1 -.3 .024 -.3|-|-|-
cross pallet comb-mid H@pallet-pine|.53 .67 .024 -.4 .122 -.4 .122 .4 .024 .4 .024 .3 .1 .3 .1 .07 .024 .07 .024 -.07 .1 -.07 .1 -.3 .024 -.3|-|-|-
cross pallet comb-front H@pallet-pine|1.055 1.2 .024 -.4 .122 -.4 .122 .4 .024 .4 .024 .3 .1 .3 .1 .07 .024 .07 .024 -.07 .1 -.07 .1 -.3 .024 -.3|-|-|-
cross pallet board-0 L@pallet-pine|0 1.2 .122 -.4 .134 -.4 .144 -.39 .144 -.265 .134 -.255 .122 -.255|-|-|-
cross pallet board-1 H@pallet-pine|0 1.2 .122 -.215 .134 -.215 .144 -.205 .144 -.125 .134 -.115 .122 -.115|-|-|-
cross pallet board-2 L@pallet-pine|0 1.2 .122 -.075 .134 -.075 .144 -.065 .144 .065 .134 .075 .122 .075|-|-|-
cross pallet board-3 H@pallet-pine|0 1.2 .122 .115 .134 .115 .144 .125 .144 .205 .134 .215 .122 .215|-|-|-
cross pallet board-4 L@pallet-pine|0 1.2 .122 .255 .134 .255 .144 .265 .144 .39 .134 .4 .122 .4|-|-|-
facet pallet row-right H@pallet-pine|-|-.4 -.3 0 0 1.2 0 1.2 .1 1.055 .1 1.055 .025 .675 .025 .675 .1 .525 .1 .525 .025 .145 .025 .145 .1 0 .1|-.4 -.28 0 0 1.2 0 1.2 .1 1.05 .1 1.05 .04 .68 .04 .68 .1 .52 .1 .52 .04 .15 .04 .15 .1 0 .1|-
facet pallet row-mid H@pallet-pine|-|-.075 .075 0 0 1.2 0 1.2 .1 1.055 .1 1.055 .025 .675 .025 .675 .1 .525 .1 .525 .025 .145 .025 .145 .1 0 .1|-.08 .08 0 0 1.2 0 1.2 .1 1.05 .1 1.05 .04 .68 .04 .68 .1 .52 .1 .52 .04 .15 .04 .15 .1 0 .1|-
facet pallet row-left H@pallet-pine|-|.3 .4 0 0 1.2 0 1.2 .1 1.055 .1 1.055 .025 .675 .025 .675 .1 .525 .1 .525 .025 .145 .025 .145 .1 0 .1|.28 .4 0 0 1.2 0 1.2 .1 1.05 .1 1.05 .04 .68 .04 .68 .1 .52 .1 .52 .04 .15 .04 .15 .1 0 .1|-
slab pallet underlay D@pallet-pine|-|.1 .12 0 -.4 1.2 -.4 1.2 .4 1.05 .4 1.05 -.37 .68 -.37 .68 .4 .52 .4 .52 -.37 .15 -.37 .15 .4 0 .4|-|-
cross pallet plank-right L@pallet-pine|-|0 1.2 .12 -.4 .124 -.4 .144 -.38 .144 -.18 .124 -.16 .12 -.16|-|-
cross pallet plank-mid L@pallet-pine|-|0 1.2 .12 -.12 .124 -.12 .144 -.1 .144 .1 .124 .12 .12 .12|-|-
cross pallet plank-left L@pallet-pine|-|0 1.2 .12 .16 .124 .16 .144 .18 .144 .38 .124 .4 .12 .4|-|-
cross pallet deck L@pallet-pine|-|-|0 1.2 .1 -.4 .104 -.4 .144 -.36 .144 .36 .104 .4 .1 .4|-
facet pallet base D@pallet-pine|-|-|-|-.4 .4 0 0 1.2 0 1.2 .1 1.156 .144 .82 .144 .82 .224 .35 .224 .35 .144 .044 .144 0 .1
facet pallet bearer-back D@spruce|-.38 .38 .35 .144 .41 .144 .41 .224 .362 .224 .35 .212|-.38 .38 .35 .144 .41 .144 .41 .224 .37 .224 .35 .204|-.37 .37 .34 .144 .42 .144 .42 .224 .34 .224|-
facet pallet bearer-front D@spruce|-.38 .38 .76 .144 .82 .144 .82 .212 .808 .224 .76 .224|-.38 .38 .76 .144 .82 .144 .82 .204 .8 .224 .76 .224|-.37 .37 .75 .144 .83 .144 .83 .224 .75 .224|-
slab cover cover-tray L|0 .028 0 -.35 .025 -.375 .675 -.375 .7 -.35 .7 .35 .675 .375 .025 .375 0 .35|0 .03 0 -.345 .03 -.375 .67 -.375 .7 -.345 .7 .345 .67 .375 .03 .375 0 .345|0 .04 0 -.325 .05 -.375 .65 -.375 .7 -.325 .7 .325 .65 .375 .05 .375 0 .325|-
facet cover cover-slab L|-|-|-|-.375 .375 0 0 .7 0 .7 .035 .66 .075 .04 .075 0 .035
slab cover cover-crest H|-.004 0 .11 0 .235 .2 .465 .2 .59 0 .465 -.2 .235 -.2|-.006 0 .11 0 .235 .2 .465 .2 .59 0 .465 -.2 .235 -.2|-|-
slab cover cover-lining D@epp-foam|.028 .034 .04 -.31 .06 -.33 .64 -.33 .66 -.31 .66 .31 .64 .33 .06 .33 .04 .31|.03 .04 .04 -.3 .07 -.33 .63 -.33 .66 -.3 .66 .3 .63 .33 .07 .33 .04 .3|-|-
slab cover cover-scuff O@painted-steel-aged|-.003 0 .06 .235 .072 .22 .19 .315 .178 .33|-|-|-
cross bracket rail O@galv|-.016 0 -.045 -.285 -.03 -.3 0 -.3 0 .3 -.03 .3 -.045 .285|-.025 0 -.05 -.28 -.03 -.3 0 -.3 0 .3 -.03 .3 -.05 .28|-.03 0 -.06 -.3 0 -.3 0 .3 -.06 .3|-
cross unit spacer D@epdm|-.016 0 -.82 -.29 -.78 -.29 -.78 .29 -.82 .29|-.025 0 -.82 -.29 -.78 -.29 -.78 .29 -.82 .29|-|-
cross unit back-panel D|0 .015 -.85 -.355 -.04 -.355 -.04 .355 -.85 .355|-|-|-
facet unit wall-right H|-.375 -.36 .015 -.835 .03 -.85 .51 -.85 .53 -.83 .53 -.04 .015 -.04|-.375 -.35 .02 -.83 .04 -.85 .51 -.85 .53 -.83 .53 -.04 .02 -.04|-|-
facet unit wall-left H|.36 .375 .015 -.835 .03 -.85 .51 -.85 .53 -.83 .53 -.04 .015 -.04|.35 .375 .02 -.83 .04 -.85 .51 -.85 .53 -.83 .53 -.04 .02 -.04|-|-
slab unit shell H|-|-|-.81 -.15 0 -.335 .04 -.375 .53 -.375 .53 -.325 .06 -.325 .06 .325 .53 .325 .53 .375 .04 .375 0 .335|-
slab unit case H|-|-|-|-.85 -.15 0 -.305 .07 -.375 .53 -.375 .53 .375 .07 .375 0 .305
slab unit floor L|-.85 -.835 .015 -.36 .53 -.36 .53 .36 .015 .36|-.85 -.825 .02 -.35 .53 -.35 .53 .35 .02 .35|-.85 -.81 0 -.335 .04 -.375 .53 -.375 .53 .375 .04 .375 0 .335|-
slab unit foam-core D@epp-foam|-.835 -.04 .015 -.36 .43 -.36 .43 .36 .015 .36|-.825 -.04 0 -.35 .43 -.35 .43 .35 0 .35|-.81 -.15 .06 -.325 .43 -.325 .43 .325 .06 .325|-
slab unit crown L|-.04 0 0 -.35 .025 -.375 .535 -.375 .55 -.36 .55 .36 .535 .375 .025 .375 0 .35|-.04 0 0 -.345 .03 -.375 .53 -.375 .55 -.355 .55 .355 .53 .375 .03 .375 0 .345|-|-.15 0 0 -.305 .07 -.375 .55 -.375 .55 .375 .07 .375 0 .305
facet unit crown-wedge L|-|-|-.375 .375 0 -.15 .51 -.15 .55 -.11 .55 0 .04 0 0 -.04|-
cross unit fascia H|.53 .55 -.13 -.375 -.04 -.375 -.04 -.32 -.1 -.32 -.1 -.06 -.04 -.06 -.04 .06 -.1 .06 -.1 .32 -.04 .32 -.04 .375 -.13 .375 -.15 .355 -.15 -.355|.525 .55 -.13 -.375 -.04 -.375 -.04 -.32 -.1 -.32 -.1 -.06 -.04 -.06 -.04 .06 -.1 .06 -.1 .32 -.04 .32 -.04 .375 -.13 .375 -.15 .355 -.15 -.355|-|-
cross unit filter-cap-supply D@pp-black|.55 .565 -.1 -.31 -.09 -.32 -.05 -.32 -.04 -.31 -.04 -.07 -.05 -.06 -.09 -.06 -.1 -.07|.55 .57 -.1 -.32 -.04 -.32 -.04 -.06 -.1 -.06|.55 .58 -.11 -.32 -.04 -.32 -.04 -.06 -.11 -.06|-
cross unit display C@display-glass|.55 .552 -.085 -.035 -.08 -.04 -.06 -.04 -.055 -.035 -.055 .035 -.06 .04 -.08 .04 -.085 .035|.55 .56 -.085 -.04 -.055 -.04 -.055 .04 -.085 .04|-|-
facet filter pleats V@filter-media-dusty|-.12 .12 -.19 -.022 .15 -.022 .15 .012 .135 .022 .11 .012 .085 .022 .06 .012 .035 .022 .01 .012 -.015 .022 -.04 .012 -.065 .022 -.09 .012 -.115 .022 -.14 .012 -.165 .022 -.19 .012|-.13 .13 -.19 -.03 .15 -.03 .15 .01 .12 .03 .07 .01 .02 .03 -.03 .01 -.08 .03 -.13 .01 -.19 .03|-.13 .13 -.19 -.03 .15 -.03 .15 .03 -.19 .03|-
cross filter filter-cap M@pp-black|.15 .165 -.03 -.12 -.02 -.13 .02 -.13 .03 -.12 .03 .12 .02 .13 -.02 .13 -.03 .12|.15 .17 -.03 -.13 .03 -.13 .03 .13 -.03 .13|.15 .18 -.04 -.13 .03 -.13 .03 .13 -.04 .13|-
facet filter filter-bar M@pp-black|-|-|-|-.13 .13 -.19 -.0375 .16 -.0375 .16 .0375 -.19 .0375
cross unit channel-extract V@epp-foam|.43 .45 -.15 .13 -.15 .25 -.27 .25 -.39 .155 -.325 .045 -.235 .13|.43 .455 -.15 .12 -.15 .25 -.27 .25 -.39 .155 -.325 .045 -.235 .12|-|-
cross unit channel-supply V@epp-foam|.43 .45 -.15 -.13 -.15 -.25 -.27 -.25 -.39 -.155 -.325 -.045 -.235 -.13|.43 .455 -.15 -.12 -.15 -.25 -.27 -.25 -.39 -.155 -.325 -.045 -.235 -.12|-|-
cross unit channel-fan-left V@epp-foam|.43 .45 -.63 .15 -.69 .055 -.775 .2 -.68 .26|-|-|-
cross unit channel-fan-right V@epp-foam|.43 .45 -.63 -.15 -.69 -.055 -.775 -.2 -.68 -.26|-|-|-
cross unit exchanger-crown O|.43 .515 -.304 0 -.4 .156 -.4 -.156|-|-|-
cross unit exchanger-keel O|.43 .515 -.724 0 -.628 .156 -.628 -.156|-|-|-
cross unit exchanger-bar-0 C|.43 .527 -.409 -.17 -.409 .17 -.471 .17 -.471 -.17|-|-|-
cross unit exchanger-bar-1 C|.43 .527 -.483 -.17 -.483 .17 -.545 .17 -.545 -.17|-|-|-
cross unit exchanger-bar-2 C|.43 .527 -.557 -.17 -.557 .17 -.619 .17 -.619 -.17|-|-|-
cross unit exchanger O|-|.43 .51 -.304 0 -.409 .17 -.619 .17 -.724 0 -.619 -.17 -.409 -.17|.43 .5 -.29 0 -.4 .18 -.63 .18 -.74 0 -.63 -.18 -.4 -.18|-
cross unit exchanger-core C|-|.51 .527 -.409 -.17 -.409 .17 -.619 .17 -.619 -.17|.5 .527 -.4 -.18 -.4 .18 -.63 .18 -.63 -.18|.45 .54 -.23 0 -.37 .22 -.65 .22 -.79 0 -.65 -.22 -.37 -.22
cross unit fan-left H@pp-black|.43 .5 -.708 .19 -.664 .234 -.664 .296 -.708 .34 -.77 .34 -.814 .296 -.814 .234 -.77 .19|.43 .5 -.705 .185 -.66 .23 -.66 .3 -.705 .345 -.775 .345 -.82 .3 -.82 .23 -.775 .185|-|-
cross unit fan-right H@pp-black|.43 .5 -.708 -.19 -.664 -.234 -.664 -.296 -.708 -.34 -.77 -.34 -.814 -.296 -.814 -.234 -.77 -.19|.43 .5 -.705 -.185 -.66 -.23 -.66 -.3 -.705 -.345 -.775 -.345 -.82 -.3 -.82 -.23 -.775 -.185|-|-
cross unit fan-hub-left L@pp-black|.5 .515 -.727 .235 -.709 .253 -.709 .277 -.727 .295 -.751 .295 -.769 .277 -.769 .253 -.751 .235|-|-|-
cross unit fan-hub-right L@pp-black|.5 .515 -.727 -.235 -.709 -.253 -.709 -.277 -.727 -.295 -.751 -.295 -.769 -.277 -.769 -.253 -.751 -.235|-|-|-
cross unit limescale O@epp-foam|.43 .434 -.72 .095 -.75 .12 -.79 .125 -.835 .165 -.835 .085 -.78 .09|-|-|-
facet unit type-plate C@paper-label|-.377 -.375 .08 -.774 .18 -.774 .18 -.714 .08 -.714|-.385 -.375 .08 -.78 .18 -.78 .18 -.71 .08 -.71|-|-
facet unit label-ghost L@painted-steel-aged|-.377 -.375 .08 -.695 .18 -.695 .18 -.66 .08 -.66|-|-|-
facet unit scratch O@painted-steel-aged|-.377 -.375 .15 -.38 .225 -.27 .33 -.2 .336 -.21 .235 -.28 .162 -.386|-|-|-
slab unit crown-field D|-|0 .02 .035 -.26 .065 -.29 .465 -.29 .495 -.26 .495 .26 .465 .29 .065 .29 .035 .26|0 .03 .03 -.25 .07 -.29 .46 -.29 .5 -.25 .5 .25 .46 .29 .07 .29 .03 .25|-
""")
pipe(fine, "collar-outdoor", "hull-deep", "pp-black", .135, -.19, 0, .02, .079)
pipe(fine, "collar-exhaust", "hull-deep", "pp-black", .135, .19, 0, .02, .079)
pipe(fine, "collar-supply", "hull-deep", "pp-black", .395, -.19, 0, .02, .079)
pipe(fine, "collar-extract", "hull-deep", "pp-black", .395, .19, 0, .02, .079)
pipe(fine, "stub-outdoor", "holo", "galv-duct", .135, -.19, .02, .118, .0815, .056)
pipe(fine, "stub-exhaust", "holo", "galv-duct", .135, .19, .02, .168, .0815, .056)
pipe(fine, "stub-supply", "holo", "galv-duct", .395, -.19, .02, .098, .0815, .056)
pipe(fine, "stub-extract", "holo", "galv-duct", .395, .19, .02, .138, .0815, .056)
pipe(fine, "cut-outdoor", "cyan", "galv-duct", .135, -.19, .118, .14, .086, .056)
pipe(fine, "cut-exhaust", "cyan", "galv-duct", .135, .19, .168, .19, .086, .056)
pipe(fine, "cut-supply", "cyan", "galv-duct", .395, -.19, .098, .12, .086, .056)
pipe(fine, "cut-extract", "cyan", "galv-duct", .395, .19, .138, .16, .086, .056)
pipe(fine, "trap", "hull-lift", "pp-white", .38, .15, -.9, -.85, .02)
pipe(fine, "hose-stump", "cyan", "pe-hose", .38, .15, -.924, -.9, .013)
pipe(half, "stub-outdoor", "holo", "galv-duct", .135, -.19, .02, .115, .082, .052)
pipe(half, "stub-exhaust", "holo", "galv-duct", .135, .19, .02, .165, .082, .052)
pipe(half, "stub-supply", "holo", "galv-duct", .395, -.19, .02, .095, .082, .052)
pipe(half, "stub-extract", "holo", "galv-duct", .395, .19, .02, .135, .082, .052)
pipe(half, "cut-outdoor", "cyan", "galv-duct", .135, -.19, .115, .14, .09, .052)
pipe(half, "cut-exhaust", "cyan", "galv-duct", .135, .19, .165, .19, .09, .052)
pipe(half, "cut-supply", "cyan", "galv-duct", .395, -.19, .095, .12, .09, .052)
pipe(half, "cut-extract", "cyan", "galv-duct", .395, .19, .135, .16, .09, .052)
pipe(half, "trap", "hull-lift", "pp-white", .38, .15, -.924, -.85, .025)
pipe(coarse, "stub-outdoor", "cyan", "galv-duct", .135, -.19, .03, .14, .09, .045)
pipe(coarse, "stub-exhaust", "holo", "galv-duct", .135, .19, .03, .19, .09, .045)
pipe(coarse, "stub-supply", "holo", "galv-duct", .395, -.19, .03, .12, .09, .045)
pipe(coarse, "stub-extract", "holo", "galv-duct", .395, .19, .03, .16, .09, .045)
pipe(speck, "stub-outdoor", "cyan", "galv-duct", .135, -.19, 0, .19, .085)
pipe(speck, "stub-exhaust", "holo", "galv-duct", .135, .19, 0, .19, .085)
pipe(speck, "stub-supply", "holo", "galv-duct", .395, -.19, 0, .19, .085)
pipe(speck, "stub-extract", "holo", "galv-duct", .395, .19, 0, .19, .085)
s.finish(
    ["A used heat recovery unit stands open on its pallet: a navy case under a pale crown, four sawn duct stubs of unequal height on top, in the deep bay the hexagonal exchanger as the cyan light, the grey filter pulled out on a magenta cap and the cover leaning behind.",
     "Ein gebrauchtes Lüftungsgerät mit Wärmerückgewinnung steht offen auf seiner Palette: ein dunkelblaues Gehäuse unter heller Krone, oben vier abgesägte Rohrstücke ungleicher Höhe, in der tiefen Bucht der sechseckige Wärmeübertrager als Zyanlicht, der graue Filter an einer Magentakappe herausgezogen und die Abdeckung dahinter angelehnt.",
     "Case 0.75 m wide, 0.85 m high and 0.55 m deep with cut corners, on two bearers over a 144 mm pallet; stubs 163 mm across, 120 to 190 mm high; the exchanger is 0.34 m wide and 0.42 m high.",
     "Gehäuse 0,75 m breit, 0,85 m hoch und 0,55 m tief mit gekappten Ecken, auf zwei Kanthölzern über einer 144-mm-Palette; Rohrstücke 163 mm breit, 120 bis 190 mm hoch; der Wärmeübertrager ist 0,34 m breit und 0,42 m hoch."],
    [["Pallet as three skids, three combs (cross board and its blocks in one plate) and five boards; walls of 15 mm around a bay recessed by 0.1 m; exchanger as three cyan plates between two holo wedges, four visor air channels, octagonal fan covers; each stub is a hollow octagon on a dark collar with a cyan cut rim; the cover carries a hexagonal crest outside and a dark lining inside.",
      "Palette als drei Kufen, drei Kämme (Querbrett mit seinen Klötzen in einer Platte) und fünf Bretter; Wände von 15 mm um eine 0,1 m tiefe Bucht; Wärmeübertrager als drei Zyanplatten zwischen zwei Holokeilen, vier Luftkanäle in Visierblau, achteckige Ventilatordeckel; jedes Rohrstück ist ein hohles Achteck auf dunklem Kragen mit zyanblauem Schnittrand; die Abdeckung trägt außen ein sechseckiges Wappen und innen eine dunkle Auskleidung.",
      "Media of the fixed filter, dust edge of the top, second scuff of the cover, pallet stamp, spiral seams of the ducts.",
      "Medium des festen Filters, Staubrand der Oberseite, zweite Schramme der Abdeckung, Palettenstempel, Spiralfalze der Rohre."],
     ["Pallet as three rows of foot board and blocks, one underlay and three planks; walls 25 mm; exchanger one holo hexagon with a cyan core, two air channels; the stubs stand on one dark field and carry cut rims of 25 mm; trap and hose one octagon.",
      "Palette als drei Reihen aus Bodenbrett und Klötzen, eine Unterlage und drei Bohlen; Wände 25 mm; Wärmeübertrager ein Holosechseck mit Zyankern, zwei Luftkanäle; die Rohrstücke stehen auf einem dunklen Feld und tragen Schnittränder von 25 mm; Siphon und Schlauch ein Achteck.",
      "Collars, fan hubs, lower channels, limescale, scratch, scuff, label ghost, back panel.",
      "Kragen, Ventilatornaben, untere Kanäle, Kalkspur, Kratzer, Schramme, Schildschatten, Rückwand."],
     ["One folded shell of 50 mm open to the front, crown and fascia one wedge of 150 mm; exchanger with a cyan core of 0.36 m; stubs with 45 mm walls, the outdoor-air stub in cyan instead of the cut rims; pallet as three rows under one deck, filter caps 30 mm thick, cover 40 mm.",
      "Eine gefaltete Schale von 50 mm, nach vorn offen, Krone und Blende ein Keil von 150 mm; Wärmeübertrager mit einem Zyankern von 0,36 m; Rohrstücke mit 45-mm-Wänden, das Außenluftrohr zyanblau anstelle der Schnittränder; Palette als drei Reihen unter einem Deck, Filterkappen 30 mm dick, Abdeckung 40 mm.",
      "Fans, air channels, display, type plate, trap, spacer, cover crest and lining.",
      "Ventilatoren, Luftkanäle, Anzeige, Typenschild, Siphon, Abstandhalter, Wappen und Auskleidung der Abdeckung."],
     ["Pallet and bearers one stepped plate, case one block with cut rear corners under a crown of 150 mm; the exchanger is one cyan hexagon of 0.44 by 0.56 m, the pulled filter one magenta bar, the cover 75 mm thick, the four stubs of one height, the outdoor-air stub in cyan.",
      "Palette und Kanthölzer eine gestufte Platte, Gehäuse ein Block mit gekappten hinteren Ecken unter einer Krone von 150 mm; der Wärmeübertrager ist ein Zyansechseck von 0,44 auf 0,56 m, der gezogene Filter ein Magentastab, die Abdeckung 75 mm dick, die vier Rohrstücke gleich hoch, das Außenluftrohr zyanblau.",
      "Open bay, fixed filter, wall rail, bores of the stubs, every trace of use except the pulled filter and the leaning cover.",
      "Offene Bucht, fester Filter, Wandschiene, Bohrungen der Rohrstücke, jede Gebrauchsspur außer dem gezogenen Filter und der angelehnten Abdeckung."]])
fine_lines(s, {50: 0.14, 100: 0.1, 200: 0.07, 500: 0.04}, {50: 0.1, 100: 0.08, 200: 0.06, 500: 0.05})
paint_order(s)
