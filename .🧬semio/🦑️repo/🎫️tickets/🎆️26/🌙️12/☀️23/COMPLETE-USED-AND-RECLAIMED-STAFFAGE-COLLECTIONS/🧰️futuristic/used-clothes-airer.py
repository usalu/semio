"""🧺 A folded wing airer leans as a flat navy pack behind its basket: a grid of cyan light rails with one gap and one dull sagging rail, magenta tape on the right foot, and faceted linen that swings from the basket over the lit rails.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import re
import sys
from math import cos, radians, sin
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
import engine
from bench_c import box, r4
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("used-clothes-airer", "steel-coated", "pp-yellowed", "🪑️objects")
fine, half, coarse, speck = s.sheets
SWING = {"tea-towel-1": (.56901, 162.735), "guest-towel-1": (.64502, 169.335), "tea-towel-2": (.58987, 168.671), "pillowcase": (.66517, 175.786), "tea-towel-3": (.68138, -179.905), "guest-towel-2": (.6774, 176.159)}
SWATCH = dict(D="hull-deep", H="hull", L="hull-lift", V="visor", O="holo", C="cyan", M="magenta")


def tub(sheet, name, finish, u, w, cut, wall, low, high, foot):
    """🪣 A tapering octagonal wall of the basket, open above: half length `u`, half width `w` and corner `cut` at its top edge, `foot` the share of them that is left at the bottom."""
    swatch = SWATCH[finish]
    outer = box(-u, -w, u, w, cut)
    inner = box(wall - u, wall - w, u - wall, w - wall, cut - wall * .586)
    turn = lambda loop: [[r4(b), r4(a)] for a, b in loop]
    sheet._solid("basket", name, swatch, "pp-basket", "body", {"kind": "extrude", "plane": "zx", "profile": turn(outer), "holes": [turn(inner)], "from": low, "to": high, "taperTo": [foot, 1]})
    order = sheet._order("basket", [[a, v, b] for a, b in outer for v in (low, high)], 0)
    depth = s.fig.frames["basket"]["o"][2]
    loops = " ".join("M " + " L ".join(f"{r4(a)} {r4(b)}" for a, b in loop) + " Z" for loop in (outer, [(a * foot, b * foot) for a, b in inner]))
    sheet._shape("basket", name, swatch, "body", order, {"kind": "poly", "points": [[r4(-u * foot), low], [r4(u * foot), low], [u, high], [-u, high]], "closed": True, "solid": {"kind": "extruded", "sweep": "w", "z0": r4(depth - w), "z1": r4(depth + w)}}, "e")
    sheet._shape("basket", name, swatch, "body", order, {"kind": "poly", "points": [[low, r4(-w * foot)], [low, r4(w * foot)], [high, w], [high, -w]], "closed": True, "solid": {"kind": "extruded", "sweep": "u", "z0": -u, "z1": u}}, "f")
    sheet._shape("basket", name, swatch, "body", order, {"kind": "path", "d": loops, "solid": {"kind": "extruded", "sweep": "v", "z0": low, "z1": high}}, "p")


def cloth(sheet, bone, name, finish, length, a0, a1, b0, b1):
    """🧣 A stiff sheet of linen on its swinging bone: `a` is up while it lies in the basket and towards the viewer while it hangs, `b` runs from the rail down to the hem."""
    swatch, _, material = finish.partition("@")
    arm, turn = SWING[bone]
    lift = radians(turn)
    section = [(arm + a * cos(lift) - b * sin(lift), a * sin(lift) + b * cos(lift)) for a, b in ((a0, b0), (a1, b0), (a1, b1), (a0, b1))]
    sheet.bar(bone, name, SWATCH[swatch], section, -length / 2, length / 2, role="body", mat=material)


def rails(sheet, bone, finish, u0, u1, v, thick, rows):
    """🎼 The light rails of one frame: square bars of the width `thick` at the lateral places `rows`."""
    for number, w in rows.items():
        sheet.bar(bone, f"{bone}-rail-{number}", SWATCH[finish], [(v - thick / 2, w - thick / 2), (v + thick / 2, w - thick / 2), (v + thick / 2, w + thick / 2), (v - thick / 2, w + thick / 2)], u0, u1, role="body", mat="wire-pvc")


def hinge_pen(width):
    """💡 The light bar on the right hinge at 1:500 keeps a hairline of `width` paper millimetres, so that it still glows on the narrow end of the pack in the front view."""
    file = engine.rendition(s.fig.folder, "futuristic")[1]
    text, count = re.subn(r'(\{"id": "rack-light-hinge", .*?"penMm": )[\d.]+', rf"\g<1>{width}", file.read_text(encoding="utf-8"))
    assert count == 3, count
    file.write_text(text, encoding="utf-8")


s.cut("""
slab basket basket-floor D@pp-basket|0 .004 -.272 -.143 -.232 -.183 .232 -.183 .272 -.143 .272 .143 .232 .183 -.232 .183 -.272 .143|0 .006 -.272 -.143 -.232 -.183 .232 -.183 .272 -.143 .272 .143 .232 .183 -.232 .183 -.272 .143|0 .008 -.27 -.141 -.23 -.181 .23 -.181 .27 -.141 .27 .141 .23 .181 -.23 .181 -.27 .141|0 .012 -.27 -.14 -.23 -.18 .23 -.18 .27 -.14 .27 .14 .23 .18 -.23 .18 -.27 .14
sail basket slot-1 D@pp-basket|.258 .27 -.37 .085 -.355 .07 -.34 .085 -.34 .165 -.355 .18 -.37 .165|-|-|-
sail basket slot-2 D@pp-basket|.258 .27 -.27 .085 -.255 .07 -.24 .085 -.24 .165 -.255 .18 -.27 .165|-|-|-
sail basket slot-3 D@pp-basket|.258 .27 -.08 .085 -.065 .07 -.05 .085 -.05 .165 -.065 .18 -.08 .165|-|-|-
sail basket slot-4 D@pp-basket|.258 .27 .02 .085 .035 .07 .05 .085 .05 .165 .035 .18 .02 .165|-|-|-
sail basket slot-band D@pp-basket|-|.258 .275 -.36 .10 -.34 .08 .02 .08 .04 .10 .04 .15 .02 .17 -.34 .17 -.36 .15|-|-
cross basket grip D@pp-basket|.292 .306 .188 -.05 .202 -.064 .216 -.05 .216 .05 .202 .064 .188 .05|.29 .31 .18 -.05 .20 -.07 .22 -.05 .22 .05 .20 .07 .18 .05|-|-
sail basket rim-chip D@pp-basket|.2825 .286 -.075 .27 -.055 .25 -.015 .25 .005 .27|.2825 .29 -.09 .27 -.066 .246 -.014 .246 .01 .27|-|-
sail basket cable-tie C@pp-yellowed|.28 .289 -.42 .23 -.405 .23 -.405 .272 -.42 .272|-|-|-
slab airer frame-a L|-.01 .01 0 .275 -.488 .275 -.52 .243 -.52 -.243 -.488 -.275 0 -.275 0 -.255 -.48 -.255 -.50 -.235 -.50 .235 -.48 .255 0 .255|-.0125 .0125 0 .277 -.488 .277 -.522 .243 -.522 -.243 -.488 -.277 0 -.277 0 -.252 -.475 -.252 -.497 -.23 -.497 .23 -.475 .252 0 .252|-.014 .018 0 .28 -.485 .28 -.525 .24 -.525 -.24 -.485 -.28 0 -.28 0 -.244 -.47 -.244 -.489 -.225 -.489 .225 -.47 .244 0 .244|-
slab airer frame-b L|-.01 .01 0 .255 .48 .255 .50 .235 .50 -.235 .48 -.255 0 -.255 0 -.275 .488 -.275 .52 -.243 .52 .243 .488 .275 0 .275|-.0125 .0125 0 .252 .475 .252 .497 .23 .497 -.23 .475 -.252 0 -.252 0 -.277 .488 -.277 .522 -.243 .522 .243 .488 .277 0 .277|-.014 .018 0 .244 .47 .244 .489 .225 .489 -.225 .47 -.244 0 -.244 0 -.28 .485 -.28 .525 -.24 .525 .24 .485 .28 0 .28|-
slab airer rack-plate D|-|-|-|-.02 .02 -.53 -.23 -.48 -.28 .48 -.28 .53 -.23 .53 .23 .48 .28 -.48 .28 -.53 .23
slab airer rack-light-upper C@wire-pvc|-|-|-|-.032 .032 -.46 .075 .46 .075 .46 .19 -.46 .19
slab airer rack-light-lower C@wire-pvc|-|-|-|-.032 .032 -.46 -.155 .46 -.155 .46 -.04 -.46 -.04
slab airer rack-light-hinge C@wire-pvc|-|-|-|-.034 .037 .522 -.20 .55 -.20 .55 .20 .522 .20
facet airer rail-sagging O@wire-pvc|-.225 -.215 -.50 .005 0 -.013 .50 .005 .50 -.005 0 -.023 -.50 -.005|-.228 -.212 -.497 .008 0 -.012 .497 .008 .497 -.008 0 -.028 -.497 -.008|-|-
cross airer rust-1 D@rust|.455 .50 -.008 .08 .008 .08 .008 .096 -.008 .096|-|-|-
cross airer rust-2 D@rust|.455 .50 -.008 .168 .008 .168 .008 .184 -.008 .184|-|-|-
cross airer rust-3 D@rust|.455 .50 -.008 .212 .008 .212 .008 .228 -.008 .228|-|-|-
cross airer rust-4 D@rust|.455 .50 -.008 -.096 .008 -.096 .008 -.08 -.008 -.08|-|-|-
facet airer saddle-l O|.23 .279 -.378 -.02 -.366 -.032 -.354 -.032 -.342 -.02 -.342 .004 -.354 .016 -.366 .016 -.378 .004|.228 .28 -.382 -.018 -.368 -.032 -.352 -.032 -.338 -.018 -.338 .002 -.352 .016 -.368 .016 -.382 .002|-|-
facet airer saddle-r O|-.274 -.23 -.378 -.02 -.366 -.032 -.354 -.032 -.342 -.02 -.342 .004 -.354 .016 -.366 .016 -.378 .004|-.274 -.228 -.382 -.018 -.368 -.032 -.352 -.032 -.338 -.018 -.338 .002 -.352 .016 -.368 .016 -.382 .002|-|-
facet airer peg-1 L@beech-peg|.168 .184 .292 .008 .292 -.05 .30 -.066 .308 -.05 .308 .008|-|-|-
facet airer peg-2 L@beech-peg|.168 .184 .334 .008 .334 -.05 .342 -.066 .35 -.05 .35 .008|-|-|-
facet airer peg-3 L@beech-peg|-.14 -.124 -.108 .008 -.108 -.05 -.10 -.066 -.092 -.05 -.092 .008|-|-|-
slab wing-a wing-a-bow H|.002 .018 0 .249 .345 .249 .362 .232 .362 -.232 .345 -.249 0 -.249 0 -.265 .352 -.265 .378 -.239 .378 .239 .352 .265 0 .265|0 .02 0 .243 .338 .243 .356 .225 .356 -.225 .338 -.243 0 -.243 0 -.265 .35 -.265 .378 -.237 .378 .237 .35 .265 0 .265|-.003 .023 0 .231 .33 .231 .346 .215 .346 -.215 .33 -.231 0 -.231 0 -.266 .342 -.266 .38 -.228 .38 .228 .342 .266 0 .266|-
slab wing-b wing-b-bow H|-.018 -.002 0 .249 .345 .249 .362 .232 .362 -.232 .345 -.249 0 -.249 0 -.265 .352 -.265 .378 -.239 .378 .239 .352 .265 0 .265|-.02 0 0 .243 .338 .243 .356 .225 .356 -.225 .338 -.243 0 -.243 0 -.265 .35 -.265 .378 -.237 .378 .237 .35 .265 0 .265|-.023 .003 0 .231 .33 .231 .346 .215 .346 -.215 .33 -.231 0 -.231 0 -.266 .342 -.266 .38 -.228 .38 .228 .342 .266 0 .266|-
slab wing-a wing-a-plate H|-|-|-|-.002 .024 0 -.265 .33 -.265 .38 -.215 .38 .215 .33 .265 0 .265
slab wing-b wing-b-plate H|-|-|-|-.024 .002 0 -.265 .33 -.265 .38 -.215 .38 .215 .33 .265 0 .265
facet wing-a wing-a-rod H|-.249 .249 .013 .005 .023 .005 .023 .015 .013 .015|-.243 .243 .008 .003 .022 .003 .022 .017 .008 .017|-|-
facet wing-b wing-b-rod H|-.249 .249 .013 -.015 .023 -.015 .023 -.005 .013 -.005|-.243 .243 .008 -.017 .022 -.017 .022 -.003 .008 -.003|-|-
facet wing-a wing-a-knuckle-l O|.247 .283 .02 -.0083 .02 .0083 .0083 .02 -.0083 .02 -.02 .0083 -.02 -.0083 -.0083 -.02 .0083 -.02|.24 .283 .021 -.0087 .021 .0087 .0087 .021 -.0087 .021 -.021 .0087 -.021 -.0087 -.0087 -.021 .0087 -.021|-|-
facet wing-a wing-a-knuckle-r O|-.2825 -.247 .02 -.0083 .02 .0083 .0083 .02 -.0083 .02 -.02 .0083 -.02 -.0083 -.0083 -.02 .0083 -.02|-.282 -.24 .021 -.0087 .021 .0087 .0087 .021 -.0087 .021 -.021 .0087 -.021 -.0087 -.0087 -.021 .0087 -.021|-|-
facet wing-b wing-b-knuckle-l O|.247 .283 .02 -.0083 .02 .0083 .0083 .02 -.0083 .02 -.02 .0083 -.02 -.0083 -.0083 -.02 .0083 -.02|.24 .283 .021 -.0087 .021 .0087 .0087 .021 -.0087 .021 -.021 .0087 -.021 -.0087 -.0087 -.021 .0087 -.021|-|-
facet wing-b wing-b-knuckle-r O|-.2825 -.247 .02 -.0083 .02 .0083 .0083 .02 -.0083 .02 -.02 .0083 -.02 -.0083 -.0083 -.02 .0083 -.02|-.282 -.24 .021 -.0087 .021 .0087 .0087 .021 -.0087 .021 -.021 .0087 -.021 -.0087 -.0087 -.021 .0087 -.021|-|-
facet wing-a wing-a-hinge O|-|-|-.282 .283 .022 -.0091 .022 .0091 .0091 .022 -.0091 .022 -.022 .0091 -.022 -.0091 -.0091 -.022 .0091 -.022|-
facet wing-b wing-b-hinge O|-|-|-.282 .283 .022 -.0091 .022 .0091 .0091 .022 -.0091 .022 -.022 .0091 -.022 -.0091 -.0091 -.022 .0091 -.022|-
slab leg-a leg-a-bow D|-.01 .01 -.015 .233 1.086 .233 1.1064 .2126 1.1064 -.2126 1.086 -.233 -.015 -.233 -.015 -.253 1.0944 -.253 1.1264 -.221 1.1264 .221 1.0944 .253 -.015 .253|-.0115 .0115 -.015 .231 1.078 .231 1.1005 .2085 1.1005 -.2085 1.078 -.231 -.015 -.231 -.015 -.255 1.0915 -.255 1.1255 -.221 1.1255 .221 1.0915 .255 -.015 .255|-.022 .012 -.015 .235 1.07 .235 1.08 .225 1.08 -.225 1.07 -.235 -.015 -.235 -.015 -.27 1.076 -.27 1.116 -.23 1.116 .23 1.076 .27 -.015 .27|-.034 .012 0 .195 1.03 .195 1.03 -.195 0 -.195 0 -.265 1.056 -.265 1.106 -.215 1.106 .215 1.056 .265 0 .265
slab leg-b leg-b-bow H|-.01 .01 .5289 .231 -.5355 .231 -.5675 .199 -.5675 -.199 -.5355 -.231 .5289 -.231 .5289 -.211 -.5271 -.211 -.5475 -.1906 -.5475 .1906 -.5271 .211 .5289 .211|-.0115 .0115 .5289 .228 -.5326 .228 -.5666 .194 -.5666 -.194 -.5326 -.228 .5289 -.228 .5289 -.204 -.5191 -.204 -.5416 -.1815 -.5416 .1815 -.5191 .204 .5289 .204|-.022 .012 .5289 .229 -.517 .229 -.557 .189 -.557 -.189 -.517 -.229 .5289 -.229 .5289 -.194 -.511 -.194 -.521 -.184 -.521 .184 -.511 .194 .5289 .194|-.034 .012 .55 .185 -.497 .185 -.547 .135 -.547 -.135 -.497 -.185 .55 -.185 .55 -.115 -.471 -.115 -.471 .115 .55 .115
facet leg-a sleeve-a-l O|.115 .195 1.1298 -.005 1.1298 .005 1.1228 .012 1.1128 .012 1.1058 .005 1.1058 -.005 1.1128 -.012 1.1228 -.012|.10 .20 1.1298 -.005 1.1298 .005 1.1228 .013 1.1108 .013 1.0988 .005 1.0988 -.005 1.1108 -.012 1.1228 -.012|-|-
facet leg-a tape-foot M@cloth-tape|-.195 -.115 1.1298 -.005 1.1298 .005 1.1228 .012 1.1128 .012 1.1008 .005 1.1008 -.005 1.1128 -.012 1.1228 -.012|-.205 -.10 1.1298 -.005 1.1298 .005 1.1228 .015 1.1108 .015 1.0948 .005 1.0948 -.005 1.1108 -.012 1.1228 -.012|-.215 -.085 1.118 -.02 1.118 .02 1.064 .02 1.064 -.024 1.112 -.024|-
facet leg-a tape-wrap M@cloth-tape|-.257 -.229 .30 -.007 .307 -.014 .353 -.014 .36 -.007 .36 .007 .353 .014 .307 .014 .30 .007|-.261 -.225 .29 -.016 .37 -.016 .37 .016 .29 .016|-|-
facet leg-a rivet-l C@zinc-steel|.205 .259 .5669 -.0033 .5669 .0033 .5622 .008 .5556 .008 .5509 .0033 .5509 -.0033 .5556 -.008 .5622 -.008|-|-|-
facet leg-a rivet-r C@zinc-steel|-.259 -.205 .5669 -.0033 .5669 .0033 .5622 .008 .5556 .008 .5509 .0033 .5509 -.0033 .5556 -.008 .5622 -.008|-|-|-
facet leg-b sleeve-b-l O|.095 .175 -.5709 -.005 -.5709 .005 -.5639 .012 -.5539 .012 -.5469 .005 -.5469 -.005 -.5539 -.012 -.5639 -.012|.08 .18 -.5709 -.005 -.5709 .005 -.5639 .013 -.5519 .013 -.5399 .005 -.5399 -.005 -.5519 -.012 -.5639 -.012|-|-
facet leg-b sleeve-b-r O|-.175 -.095 -.5709 -.005 -.5709 .005 -.5639 .012 -.5539 .012 -.5469 .005 -.5469 -.005 -.5539 -.012 -.5639 -.012|-.18 -.08 -.5709 -.005 -.5709 .005 -.5639 .013 -.5519 .013 -.5399 .005 -.5399 -.005 -.5519 -.012 -.5639 -.012|-|-
facet leg-b catch-l O|.214 .272 .515 -.008 .53 -.008 .562 .0135 .562 .0235 .538 .0235 .515 .008|.21 .274 .51 -.01 .53 -.01 .565 .011 .565 .0235 .535 .0235 .51 .01|.205 .278 .50 -.014 .53 -.014 .57 .008 .57 .0235 .525 .0235 .50 .01|-
facet leg-b catch-r O|-.272 -.214 .515 -.008 .53 -.008 .562 .0135 .562 .0235 .538 .0235 .515 .008|-.274 -.21 .51 -.01 .53 -.01 .565 .011 .565 .0235 .535 .0235 .51 .01|-.274 -.205 .50 -.014 .53 -.014 .57 .008 .57 .0235 .525 .0235 .50 .01|-
""")

tub(fine, "basket-wall", "H", .308, .208, .045, .008, 0, .25, .9)
tub(fine, "basket-rim", "L", .318, .218, .05, .018, .25, .27, 1)
tub(half, "basket-wall", "H", .307, .207, .045, .012, 0, .245, .902)
tub(half, "basket-rim", "L", .318, .218, .05, .023, .245, .27, 1)
tub(coarse, "basket-wall", "H", .305, .205, .045, .016, 0, .23, .91)
tub(coarse, "basket-rim", "L", .318, .218, .05, .029, .23, .27, 1)
tub(speck, "basket-wall", "H", .318, .218, .05, .034, 0, .27, .88)

rails(fine, "airer", "C", -.50, .50, 0, .01, {1: -.176, 2: -.132, 3: -.088, 4: -.044, 5: 0, 6: .044, 7: .088, 8: .132, 9: .176, 10: .22})
rails(fine, "wing-a", "O", .023, .362, .01, .009, {1: -.198, 2: -.154, 3: -.11, 4: -.066, 5: -.022, 6: .022, 7: .066, 8: .11, 10: .198})
rails(fine, "wing-b", "O", .023, .362, -.01, .009, {1: -.198, 2: -.154, 3: -.11, 4: -.066, 5: -.022, 6: .022, 7: .066, 8: .11, 9: .154, 10: .198})
rails(half, "airer", "C", -.497, .497, 0, .017, {1: -.176, 2: -.132, 3: -.088, 4: -.044, 5: 0, 6: .044, 7: .088, 8: .132, 9: .176, 10: .22})
rails(half, "wing-a", "O", .022, .356, .01, .017, {1: -.198, 2: -.11, 3: -.022, 4: .066})
rails(half, "wing-b", "O", .022, .356, -.01, .017, {1: -.198, 2: -.11, 3: -.022, 4: .066, 5: .154})
rails(coarse, "airer", "C", -.489, .489, .002, .03, {1: -.206, 2: -.132, 3: -.044, 4: .022, 5: .088, 6: .176})
rails(coarse, "wing-a", "O", .02, .346, .01, .03, {1: -.17, 2: -.052, 3: .066})
rails(coarse, "wing-b", "O", .02, .346, -.01, .03, {1: -.11, 2: 0, 3: .11})

cloth(fine, "tea-towel-1", "tea-towel-1", "O@cotton-woven", .50, -.002, .008, -.175, .115)
cloth(fine, "tea-towel-1", "tea-hem-1", "L@cotton-woven", .50, -.002, .010, .115, .145)
cloth(fine, "tea-towel-1", "tea-edge-1", "O@cotton-woven", .50, -.002, .008, .145, .175)
cloth(fine, "guest-towel-1", "guest-towel-1", "V@cotton-terry", .30, -.006, .006, -.125, .085)
cloth(fine, "guest-towel-1", "guest-hem-1", "L@cotton-terry", .30, -.006, .008, .085, .125)
cloth(fine, "tea-towel-2", "tea-towel-2", "V@cotton-woven", .50, -.005, .005, -.175, .115)
cloth(fine, "tea-towel-2", "tea-hem-2", "O@cotton-woven", .50, -.005, .007, .115, .145)
cloth(fine, "tea-towel-2", "tea-edge-2", "V@cotton-woven", .50, -.005, .005, .145, .175)
cloth(fine, "pillowcase", "pillowcase", "L@cotton-percale", .40, -.005, .005, -.15, .15)
cloth(fine, "tea-towel-3", "tea-towel-3", "O@cotton-woven", .50, -.005, .005, -.175, .115)
cloth(fine, "tea-towel-3", "tea-hem-3", "L@cotton-woven", .50, -.005, .007, .115, .145)
cloth(fine, "tea-towel-3", "tea-edge-3", "O@cotton-woven", .50, -.005, .005, .145, .175)
cloth(fine, "guest-towel-2", "guest-towel-2", "V@cotton-terry", .30, -.006, .006, -.125, .085)
cloth(fine, "guest-towel-2", "guest-hem-2", "L@cotton-terry", .30, -.006, .008, .085, .125)
cloth(half, "tea-towel-1", "tea-towel-1", "O@cotton-woven", .50, -.003, .013, -.175, .175)
cloth(half, "guest-towel-1", "guest-towel-1", "V@cotton-terry", .30, -.008, .010, -.125, .125)
cloth(half, "tea-towel-2", "tea-towel-2", "V@cotton-woven", .50, -.009, .008, -.175, .175)
cloth(half, "pillowcase", "pillowcase", "L@cotton-percale", .40, -.009, .008, -.15, .15)
cloth(half, "tea-towel-3", "tea-towel-3", "O@cotton-woven", .50, -.009, .008, -.175, .175)
cloth(half, "guest-towel-2", "guest-towel-2", "V@cotton-terry", .30, -.008, .010, -.125, .125)
cloth(coarse, "tea-towel-1", "tea-towel-1", "O@cotton-woven", .50, -.003, .024, -.175, .172)
cloth(coarse, "guest-towel-1", "guest-towel-1", "V@cotton-terry", .30, -.011, .017, -.125, .125)
cloth(coarse, "tea-towel-2", "tea-towel-2", "V@cotton-woven", .50, -.016, .013, -.175, .172)
cloth(coarse, "pillowcase", "pillowcase", "L@cotton-percale", .40, -.017, .012, -.15, .15)
cloth(coarse, "tea-towel-3", "tea-towel-3", "O@cotton-woven", .50, -.018, .011, -.175, .172)
cloth(coarse, "guest-towel-2", "guest-towel-2", "V@cotton-terry", .30, -.018, .014, -.125, .125)
cloth(speck, "tea-towel-1", "tea-towel-1", "O@cotton-woven", .48, -.002, .04, -.175, .17)
cloth(speck, "guest-towel-1", "guest-towel-1", "V@cotton-terry", .30, -.010, .038, -.125, .125)
cloth(speck, "tea-towel-2", "tea-towel-2", "V@cotton-woven", .48, -.018, .034, -.175, .17)
cloth(speck, "pillowcase", "pillowcase", "L@cotton-percale", .40, -.024, .032, -.15, .15)
cloth(speck, "tea-towel-3", "tea-towel-3", "O@cotton-woven", .48, -.030, .03, -.175, .17)
cloth(speck, "guest-towel-2", "guest-towel-2", "V@cotton-terry", .30, -.036, .032, -.125, .125)

s.finish(
    ["A folded wing airer is a flat navy pack that carries a grid of light: the rack rails are cyan beams, one of them dull and sagging, and the cloth tape on the right foot is the one magenta mark.",
     "Ein zusammengeklappter Flügelwäscheständer ist ein flaches Marinepaket mit einem Lichtraster: die Stäbe des Mittelteils sind zyanblaue Strahlen, einer davon matt und durchhängend, und das Gewebeband am rechten Fuss ist das eine Zeichen in Magenta.",
     "The long pack of 1.04 m leans low behind the squat tapering basket, the leg bow standing out at one end; opened, a level line of light on the X of two dark leg bows with six straight sheets of linen at different lengths.",
     "Das 1,04 m lange Paket lehnt flach hinter dem gedrungenen konischen Korb, der Beinbügel steht an einem Ende vor; geöffnet eine waagrechte Lichtlinie auf dem X zweier dunkler Beinbügel mit sechs geraden Wäschestücken verschiedener Länge."],
    [["Every tube frame one bow of square bar with 45° corners, the rack frame two bows with a seam at mid length; rails widened to 10 mm, hinge knuckles, saddles, sleeves and catches as holo facets; rust as four dark collars, the lost wing rail as a gap; the hems of the linen as bands of another swatch.",
      "Jeder Rohrrahmen ein Bügel aus Vierkantstab mit 45°-Ecken, der Rahmen des Mittelteils zwei Bügel mit Stoss in der Mitte; Stäbe auf 10 mm verbreitert, Gelenkknoten, Sättel, Hülsen und Rasten als Holo-Facetten; Rost als vier dunkle Manschetten, der fehlende Flügelstab als Lücke; die Säume der Wäsche als Bänder in anderem Farbton.",
      "Spring wires of the pegs, terry loops, slots on the far side of the basket.",
      "Federdrähte der Klammern, Frotteeschlingen, Schlitze auf der Rückseite des Korbs."],
     ["Tubes of 20 to 25 mm, rack rails 17 mm, the wings with every second rail; basket slots joined to one dark band, sheets of linen one plate each; sag, gap, tape and rim chip stay.",
      "Rohre von 20 bis 25 mm, Stäbe des Mittelteils 17 mm, die Flügel mit jedem zweiten Stab; Korbschlitze zu einem dunklen Band verbunden, jedes Wäschestück eine Platte; Durchhang, Lücke, Klebeband und Randkerbe bleiben.",
      "Pegs, rust collars, rivets, cable tie, hems.",
      "Klammern, Rostmanschetten, Niete, Kabelbinder, Säume."],
     ["Bows of 35 mm, six light beams of 30 mm on the rack and three rails a wing, each hinge one holo bar across the pack, linen 28 mm thick, rim a band of 40 mm; the taped foot as one magenta block.",
      "Bügel von 35 mm, sechs Lichtstrahlen von 30 mm im Mittelteil und drei Stäbe je Flügel, jedes Gelenk ein Holobalken quer über das Paket, Wäsche 28 mm dick, der Korbrand ein Band von 40 mm; der umwickelte Fuss als ein Magentablock.",
      "Pivot saddles, foot sleeves, hinge rods, sag, tape winding, slots, grip and chip of the basket.",
      "Drehsättel, Fusshülsen, Gelenkstäbe, Durchhang, Bandwicklung, Schlitze, Griff und Kerbe des Korbs."],
     ["Rack one dark plate with two cyan light fields where the linen hangs and a cyan light bar on the right hinge, wings one plate each, leg bows of 70 mm, basket one open octagonal tub.",
      "Mittelteil eine dunkle Platte mit zwei zyanblauen Lichtfeldern dort, wo die Wäsche hängt, und einem zyanblauen Lichtbalken am rechten Gelenk, Flügel je eine Platte, Beinbügel von 70 mm, der Korb eine offene achteckige Wanne.",
      "Single rails, the left hinge, catches, sleeves, tape, rim.",
      "Einzelne Stäbe, das linke Gelenk, Rasten, Hülsen, Klebeband, Rand."]])
fine_lines(s, {50: 0.08, 100: 0.07, 200: 0.05, 500: 0.04}, {50: 0.05, 100: 0.04, 200: 0.035, 500: 0.03})
hinge_pen(0.012)
paint_order(s)
