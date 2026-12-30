"""🛸 A used roof exhaust fan: a faceted octagonal hat with a cyan rim hovers over an open dark cage in which a holo wheel glows, one magenta steel strap ties it to its dark pallet, and the new roof curb waits beside it with a cyan landing frame.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import math
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import box, octa, r4
from fine_lines import fine_lines
from paint_order import paint_order

ZINC, HAT = "galvanised-steel", "aluminium"
flip = lambda ring: [[r4(b), r4(a)] for a, b in ring]
square = lambda half, corner=0: box(-half, -half, half, half, corner)


def tray(sheet, bone, sid, swatch, material, outline, hole, v0, v1):
    """🕳️ A lying ring: the outline (u, w) without its `hole` pushed upward from `v0` to `v1`; the plan shows the opening, elevation and front the outline."""
    order = sheet._order(bone, [[a, v, b] for a, b in outline for v in (v0, v1)], 0)
    sheet._solid(bone, sid, swatch, material, "body", {"kind": "extrude", "plane": "zx", "profile": flip(outline), "holes": [flip(hole)], "from": v0, "to": v1})
    placed = {"solid": {"kind": "extruded", "sweep": "v", "z0": v0, "z1": v1}}
    ring = lambda points: "M " + " L ".join(f"{r4(a)} {r4(b)}" for a, b in points) + " Z"
    sheet._shape(bone, sid, swatch, "body", order, {"kind": "path", "d": f"{ring(outline)} {ring(hole)}", **placed}, "p")
    sheet._shape(bone, sid, swatch, "body", order, {"kind": "poly", "points": [[r4(a), r4(b)] for a, b in outline], "closed": True, **placed}, "ef")


def tier(sheet, sid, swatch, material, v0, r0, v1, r1, wall=0):
    """🎩 One upright octagonal tier of the bone `unit` from half width `r0` at `v0` to `r1` at `v1`, hollow with the skin `wall` at its wide end."""
    big = max(r0, r1)
    holes = {"holes": [flip(octa(0, 0, big - wall))]} if wall else {}
    taper = {} if r0 == r1 else {"taperTo": [r4(r0 / big), r4(r1 / big)]}
    sheet._solid("unit", sid, swatch, material, "body", {"kind": "extrude", "plane": "zx", "profile": flip(octa(0, 0, big)), **holes, "from": v0, "to": v1, **taper})
    order = sheet._order("unit", [[a, v, b] for a in (-big, big) for b in (-big, big) for v in (v0, v1)], 0)
    for view, points, sweep, z0, z1 in (("e", [[-r0, v0], [r0, v0], [r1, v1], [-r1, v1]], "w", -big, big), ("f", [[v0, -r0], [v0, r0], [v1, r1], [v1, -r1]], "u", -big, big), ("p", octa(0, 0, big), "v", v0, v1)):
        sheet._shape("unit", sid, swatch, "body", order, {"kind": "poly", "points": [[r4(a), r4(b)] for a, b in points], "closed": True, "solid": {"kind": "extruded", "sweep": sweep, "z0": z0, "z1": z1}}, view)


def shroud(sheet, u0, u1, outer, inner):
    """⭕ The octagonal inlet ring of the wheel about its upright shaft."""
    sheet._solid("impeller", "shroud", "hull", ZINC, "body", {"kind": "extrude", "plane": "yz", "profile": octa(0, 0, outer), "holes": [octa(0, 0, inner)], "from": u0, "to": u1})
    order = sheet._order("impeller", [[u, a, b] for u in (u0, u1) for a in (-outer, outer) for b in (-outer, outer)], 0)
    sheet._shape("impeller", "shroud", "hull", "body", order, {"kind": "poly", "points": [[u0, 0], [u0, outer], [u1, outer], [u1, 0]], "closed": True, "solid": {"kind": "revolved", "axisBone": "impeller", "axis": "u", "axisX": 0, "axisZ": 0, "mirror": True}})


def blades(sheet, u0, u1, arc):
    """🌀 Seven swept blades about the shaft, `arc` in (radius, degrees); the first one is the cyan marker that shows the spin."""
    for k in range(7):
        ring = [(r * math.cos(math.radians(a + 360 * k / 7)), r * math.sin(math.radians(a + 360 * k / 7))) for r, a in arc]
        sheet.bar("impeller", f"blade-{k + 1}", "holo" if k else "cyan", ring, u0, u1, mat=ZINC, role="body")


s = Plant("used-roof-exhaust-fan", ZINC, HAT, "🧱️components")
fine, half, coarse, speck = s.sheets
s.cut("""
sail pallet skid-right D@softwood|-.3 -.2 -.4 0 .4 0 .4 .1 .3 .1 .3 .025 .05 .025 .05 .1 -.05 .1 -.05 .025 -.3 .025 -.3 .1 -.4 .1|-.3 -.2 -.4 0 .4 0 .4 .1 .29 .1 .29 .03 .055 .03 .055 .1 -.055 .1 -.055 .03 -.29 .03 -.29 .1 -.4 .1|-|-
sail pallet skid-middle D@softwood|-.05 .05 -.4 0 .4 0 .4 .1 .3 .1 .3 .025 .05 .025 .05 .1 -.05 .1 -.05 .025 -.3 .025 -.3 .1 -.4 .1|-.05 .05 -.4 0 .4 0 .4 .1 .29 .1 .29 .03 .055 .03 .055 .1 -.055 .1 -.055 .03 -.29 .03 -.29 .1 -.4 .1|-|-
sail pallet skid-left D@softwood|.2 .3 -.4 0 .4 0 .4 .1 .3 .1 .3 .025 .05 .025 .05 .1 -.05 .1 -.05 .025 -.3 .025 -.3 .1 -.4 .1|.2 .3 -.4 0 .4 0 .4 .1 .29 .1 .29 .03 .055 .03 .055 .1 -.055 .1 -.055 .03 -.29 .03 -.29 .1 -.4 .1|-|-
sail pallet feet D@softwood|-|-|-.3 .3 -.4 0 -.28 0 -.28 .09 -.06 .09 -.06 0 .06 0 .06 .09 .28 .09 .28 0 .4 0 .4 .1 -.4 .1|-.3 .3 -.4 0 .4 0 .4 .144 -.4 .144
slab pallet stringer-rear H@softwood|.1 .122 -.4 -.3 -.3 -.3 -.3 .3 -.4 .3|-|-|-
slab pallet stringer-middle H@softwood|.1 .122 -.05 -.3 .05 -.3 .05 .3 -.05 .3|-|-|-
slab pallet stringer-front H@softwood|.1 .122 .3 -.3 .4 -.3 .4 .3 .3 .3|-|-|-
slab pallet board-1-cracked L@softwood|.122 .144 -.4 -.3 .4 -.3 .4 -.2 -.4 -.2 -.4 -.23 -.33 -.248 -.4 -.265|.1 .144 -.4 -.3 .4 -.3 .4 -.2 -.4 -.2 -.4 -.225 -.33 -.248 -.4 -.27|-|-
slab pallet board-2 H@softwood|.122 .144 -.4 -.175 .4 -.175 .4 -.075 -.4 -.075|-|-|-
slab pallet board-3 L@softwood|.122 .144 -.4 -.05 .4 -.05 .4 .05 -.4 .05|.1 .144 -.4 -.17 .4 -.17 .4 .17 -.4 .17|-|-
slab pallet board-4 H@softwood|.122 .144 -.4 .075 .4 .075 .4 .175 -.4 .175|-|-|-
slab pallet board-5 L@softwood|.122 .144 -.4 .2 .4 .2 .4 .3 -.4 .3|.1 .144 -.4 .2 .4 .2 .4 .3 -.4 .3|-|-
slab pallet deck L@softwood|-|-|.1 .144 -.4 -.3 .4 -.3 .4 .3 -.4 .3|-
cross pallet strap-under M@steel-strap|.14 .16 .144 -.31 .144 -.3 .122 -.3 .122 .3 .144 .3 .144 .31 .114 .31 .114 -.31|.135 .165 .144 -.312 .144 -.3 .1 -.3 .1 .3 .144 .3 .144 .312 .088 .312 .088 -.312|-|-
cross strap-left strap-left-band M@steel-strap|-.01 .01 0 .01 .198 .085 .232 .085 .306 .054 .4 -.096 .457 -.237 .457 -.3 .441 -.3 .441 -.245 .386 -.109 .296 .037 .23 .071 .2 .071 0 0|-.015 .015 0 .012 .198 .084 .237 .084 .306 .054 .409 -.102 .455 -.239 .455 -.3 .431 -.3 .431 -.25 .39 -.122 .292 .032 .235 .063 .2 .063 0 0|-.025 .025 0 .02 .198 .083 .245 .083 .316 .046 .409 -.092 .46 -.244 .46 -.3 .425 -.3 .425 -.27 .385 -.12 .285 .03 .24 .05 .2 .05 0 0|-.0375 .0375 0 .03 .2 .086 .29 .068 .411 -.083 .468 -.25 .468 -.3 .435 -.3 .435 -.262 .385 -.112 .26 .04 .205 .05 0 0
cross strap-right strap-right-band M@steel-strap|-.01 .01 0 -.01 .198 -.085 .232 -.085 .306 -.054 .4 .096 .457 .237 .457 .3 .441 .3 .441 .245 .386 .109 .296 -.037 .23 -.071 .2 -.071 0 0|-.015 .015 0 -.012 .198 -.084 .237 -.084 .306 -.054 .409 .102 .455 .239 .455 .3 .431 .3 .431 .25 .39 .122 .292 -.032 .235 -.063 .2 -.063 0 0|-.025 .025 0 -.02 .198 -.083 .245 -.083 .316 -.046 .409 .092 .46 .244 .46 .3 .425 .3 .425 .27 .385 .12 .285 -.03 .24 -.05 .2 -.05 0 0|-.0375 .0375 0 -.03 .2 -.086 .29 -.068 .411 .083 .468 .25 .468 .3 .435 .3 .435 .262 .385 .112 .26 -.04 .205 -.05 0 0
slab strap-left strap-seal C@steel-strap|.457 .463 -.016 -.288 .016 -.288 .016 -.25 -.016 -.25|-|-|-
facet sling-left sling-left-run O@polyester-webbing|-.012 .012 -.298 -.024 .298 -.024 .298 -.012 -.298 -.012|-.015 .015 -.296 -.024 .296 -.024 .296 -.012 -.296 -.012|-|-
facet sling-left sling-left-leg-front O@polyester-webbing|-.012 .012 .31 -.024 .361 .186 .361 .219 .318 .293 .169 .387 .13 .406 .13 .392 .16 .375 .307 .282 .347 .216 .347 .188 .298 -.012 .298 -.024|-.015 .015 .312 -.024 .365 .186 .365 .225 .322 .294 .158 .397 .13 .408 .13 .383 .148 .373 .3 .278 .345 .22 .345 .188 .296 -.012 .296 -.024|-.025 .025 0 -.026 .312 -.026 .374 .186 .374 .234 .325 .306 .17 .398 .13 .41 .13 .373 .15 .363 .295 .288 .344 .228 .344 .193 .288 -.012 0 -.012|-
facet sling-left sling-left-leg-rear O@polyester-webbing|-.012 .012 -.31 -.024 -.361 .186 -.361 .219 -.318 .293 -.169 .387 -.13 .406 -.13 .392 -.16 .375 -.307 .282 -.347 .216 -.347 .188 -.298 -.012 -.298 -.024|-.015 .015 -.312 -.024 -.365 .186 -.365 .225 -.322 .294 -.158 .397 -.13 .408 -.13 .383 -.148 .373 -.3 .278 -.345 .22 -.345 .188 -.296 -.012 -.296 -.024|-.025 .025 0 -.026 -.312 -.026 -.374 .186 -.374 .234 -.325 .306 -.17 .398 -.13 .41 -.13 .373 -.15 .363 -.295 .288 -.344 .228 -.344 .193 -.288 -.012 0 -.012|-
facet sling-right sling-right-run O@polyester-webbing|-.012 .012 -.298 -.048 .298 -.048 .298 -.036 -.298 -.036|-.015 .015 -.296 -.048 .296 -.048 .296 -.036 -.296 -.036|-|-
facet sling-right sling-right-leg-front O@polyester-webbing|-.012 .012 .31 -.048 .361 .162 .361 .195 .318 .269 .169 .363 .13 .382 .13 .368 .16 .351 .307 .258 .347 .192 .347 .164 .298 -.036 .298 -.048|-.015 .015 .312 -.048 .365 .162 .365 .201 .322 .27 .158 .373 .13 .384 .13 .359 .148 .349 .3 .254 .345 .196 .345 .164 .296 -.036 .296 -.048|-.025 .025 0 -.05 .312 -.05 .374 .162 .374 .21 .325 .282 .17 .374 .13 .386 .13 .349 .15 .339 .295 .264 .344 .204 .344 .169 .288 -.036 0 -.036|-
facet sling-right sling-right-leg-rear O@polyester-webbing|-.012 .012 -.31 -.048 -.361 .162 -.361 .195 -.318 .269 -.169 .363 -.13 .382 -.13 .368 -.16 .351 -.307 .258 -.347 .192 -.347 .164 -.298 -.036 -.298 -.048|-.015 .015 -.312 -.048 -.365 .162 -.365 .201 -.322 .27 -.158 .373 -.13 .384 -.13 .359 -.148 .349 -.3 .254 -.345 .196 -.345 .164 -.296 -.036 -.296 -.048|-.025 .025 0 -.05 -.312 -.05 -.374 .162 -.374 .21 -.325 .282 -.17 .374 -.13 .386 -.13 .349 -.15 .339 -.295 .264 -.344 .204 -.344 .169 -.288 -.036 0 -.036|-
facet sling-left-eye sling-left-bight O@polyester-webbing|-.01 0 -.145 0 -.025 .25 .025 .25 .145 0 .115 0 .006 .226 -.006 .226 -.115 0|-.012 0 -.148 0 -.03 .265 .03 .265 .148 0 .112 0 .008 .232 -.008 .232 -.112 0|-.015 0 -.155 0 -.04 .255 .04 .255 .155 0 .1 0 .01 .205 -.01 .205 -.1 0|-
facet sling-right-eye sling-right-bight O@polyester-webbing|0 .01 -.145 0 -.025 .25 .025 .25 .145 0 .115 0 .006 .226 -.006 .226 -.115 0|0 .012 -.148 0 -.03 .265 .03 .265 .148 0 .112 0 .008 .232 -.008 .232 -.112 0|0 .015 -.155 0 -.04 .255 .04 .255 .155 0 .1 0 .01 .205 -.01 .205 -.1 0|-
facet sling-left-eye sling-link C|-.014 .004 .03 .263 .03 .2744 .0124 .292 -.0124 .292 -.03 .2744 -.03 .2496 -.0124 .232 .0124 .232 .03 .2496 .03 .261 .016 .261 .016 .2554 .0066 .246 -.0066 .246 -.016 .2554 -.016 .2686 -.0066 .278 .0066 .278 .016 .2686 .016 .263|-|-|-
slab unit screw-front-l C|.03 .042 .289 .2692 .289 .2808 .2808 .289 .2692 .289 .261 .2808 .261 .2692 .2692 .261 .2808 .261|.03 .05 .2935 .268 .2935 .2935 .268 .2935 .254 .268 .268 .254|-|-
slab unit screw-front-r C|.03 .042 .289 -.2692 .289 -.2808 .2808 -.289 .2692 -.289 .261 -.2808 .261 -.2692 .2692 -.261 .2808 -.261|.03 .05 .2935 -.268 .2935 -.2935 .268 -.2935 .254 -.268 .268 -.254|-|-
slab unit screw-rear-l C|.03 .042 -.289 .2692 -.289 .2808 -.2808 .289 -.2692 .289 -.261 .2808 -.261 .2692 -.2692 .261 -.2808 .261|.03 .05 -.2935 .268 -.2935 .2935 -.268 .2935 -.254 .268 -.268 .254|-|-
slab unit screw-rear-r C|.03 .042 -.289 -.2692 -.289 -.2808 -.2808 -.289 -.2692 -.289 -.261 -.2808 -.261 -.2692 -.2692 -.261 -.2808 -.261|.03 .05 -.2935 -.268 -.2935 -.2935 -.268 -.2935 -.254 -.268 -.268 -.254|-|-
facet unit post-front-l D|.18 .2 .18 .03 .2 .03 .2 .225 .18 .225|-|-|-
facet unit post-front-r D|-.2 -.18 .18 .03 .2 .03 .2 .225 .18 .225|-|-|-
facet unit post-rear-l D|.18 .2 -.2 .03 -.18 .03 -.18 .225 -.2 .225|-|-|-
facet unit post-rear-r D|-.2 -.18 -.2 .03 -.18 .03 -.18 .225 -.2 .225|-|-|-
facet guard bar-1 D|.113 .127 .276 .03 .29 .03 .29 .225 .276 .225|-|-|-
facet guard bar-2 D|-.127 -.113 .276 .03 .29 .03 .29 .225 .276 .225|-|-|-
facet guard bar-3 D|.113 .127 -.29 .03 -.276 .03 -.276 .225 -.29 .225|-|-|-
facet guard bar-4 D|-.127 -.113 -.29 .03 -.276 .03 -.276 .225 -.29 .225|-|-|-
facet guard bar-5 D|.276 .29 .113 .03 .127 .03 .127 .225 .113 .225|-|-|-
facet guard bar-6 D|.276 .29 -.127 .03 -.113 .03 -.113 .225 -.127 .225|-|-|-
facet guard bar-7 D|-.29 -.276 .113 .03 .127 .03 .127 .225 .113 .225|-|-|-
facet guard bar-8 D|-.29 -.276 -.127 .03 -.113 .03 -.113 .225 -.127 .225|-|-|-
facet guard stay-front D|-|-.0125 .0125 .265 .03 .29 .03 .29 .23 .265 .23|-.025 .025 .24 .03 .29 .03 .29 .235 .24 .235|-
facet guard stay-rear D|-|-.0125 .0125 -.29 .03 -.265 .03 -.265 .23 -.29 .23|-.025 .025 -.29 .03 -.24 .03 -.24 .235 -.29 .235|-
facet guard stay-left D|-|.265 .29 -.0125 .03 .0125 .03 .0125 .23 -.0125 .23|.24 .29 -.025 .03 .025 .03 .025 .235 -.025 .235|-
facet guard stay-right D|-|-.29 -.265 -.0125 .03 .0125 .03 .0125 .23 -.0125 .23|-.29 -.24 -.025 .03 .025 .03 .025 .235 -.025 .235|-
turn impeller wheel O|-|1 -.02 .15 .015 .2 .12 .2|1 -.03 .2 .125 .2|1 -.045 .27 .1 .27
turn impeller back-plate L|1 .1 .2 .113 .2|-|-|-
turn impeller hub D|1 .02 .04 .1 .05|-|-|-
cross unit switch-bracket D|.2975 .3015 0 -.045 .165 -.045 .165 .045 0 .045|-|-|-
facet unit switch-box L@grey-plastic|-.04 .04 .3015 .055 .355 .055 .3655 .0655 .3655 .1445 .355 .155 .3015 .155|-.045 .045 .29 .03 .355 .03 .37 .045 .37 .14 .355 .155 .29 .155|-.05 .05 .29 0 .386 0 .386 .115 .346 .155 .29 .155|-.075 .075 .27 0 .39 0 .39 .16 .27 .16
cross unit switch-knob C@grey-plastic|.3655 .3855 .083 -.0091 .083 .0091 .0959 .022 .1141 .022 .127 .0091 .127 -.0091 .1141 -.022 .0959 -.022|.37 .387 .065 -.0124 .065 .0124 .0826 .03 .1074 .03 .125 .0124 .125 -.0124 .1074 -.03 .0826 -.03|-|-
facet unit cable-tail D@cable-sheath|.014 .026 .327 .055 .327 .02 .339 .01 .339 .055|-|-|-
facet unit cable-motor D@cable-sheath|-.026 -.014 .327 .155 .339 .155 .339 .23 .327 .23|-|-|-
cross unit chalk-side O|-.09 .01 .3225 -.3285 .3765 -.2668 .368 -.259 .314 -.3205|-.1 .02 .318 -.337 .388 -.257 .374 -.247 .304 -.327|-|-
facet unit chalk-front O|.03 .1 .3285 .3225 .2668 .3765 .259 .368 .3205 .314|-|-|-
facet unit grease-side V|-.381 -.373 -.135 .206 -.135 .178 -.122 .16 -.108 .182 -.094 .148 -.08 .178 -.08 .206|-|-|-
cross unit grease-front V|.373 .381 .206 .055 .176 .06 .156 .072 .18 .086 .166 .1 .206 .106|-|-|-
""")

tray(fine, "curb", "curb-flange", "hull-deep", ZINC, square(.42, .02), square(.245), 0, .012)
tray(fine, "curb", "curb-wall", "hull", ZINC, square(.293, .012), square(.245), .012, .398)
tray(fine, "curb", "curb-frame", "cyan", "softwood", square(.293, .012), square(.245), .398, .428)
tray(fine, "unit", "base-plate", "hull-lift", ZINC, square(.2975, .01), octa(0, 0, .155), 0, .03)
tier(fine, "inlet-nozzle", "hull", ZINC, .03, .155, .09, .12, .012)
tier(fine, "carrier", "hull", ZINC, .225, .36, .24, .36)
tier(fine, "motor", "hull-deep", "motor-housing", .24, .08, .44, .08)
tray(fine, "guard", "hoop-1", "hull-deep", ZINC, octa(0, 0, .29), octa(0, 0, .276), .062, .076)
tray(fine, "guard", "hoop-2", "hull-deep", ZINC, octa(0, 0, .29), octa(0, 0, .276), .11, .124)
tray(fine, "guard", "hoop-3", "hull-deep", ZINC, octa(0, 0, .29), octa(0, 0, .276), .158, .172)
shroud(fine, 0, .012, .2, .125)
blades(fine, .012, .1, [(.125, 0), (.165, 22), (.198, 50), (.19, 55), (.155, 31), (.118, 9)])
tier(fine, "cowl-rim", "cyan", HAT, .2, .375, .23, .375, .012)
tier(fine, "cowl-shoulder", "hull-lift", HAT, .23, .375, .3, .345, .012)
tier(fine, "cowl-slope", "hull", HAT, .3, .345, .392, .24, .012)
tier(fine, "cowl-cap", "hull-lift", HAT, .392, .24, .455, .125, .012)
tier(fine, "cowl-crown", "holo", HAT, .455, .125, .48, .045)

tray(half, "curb", "curb-flange", "hull-deep", ZINC, square(.42, .03), square(.24), 0, .02)
tray(half, "curb", "curb-wall", "hull", ZINC, square(.293, .02), square(.24), .02, .365)
tray(half, "curb", "curb-frame", "cyan", "softwood", square(.293, .02), square(.24), .365, .4)
tray(half, "unit", "base-plate", "hull-lift", ZINC, square(.2975), octa(0, 0, .15), 0, .03)
tray(half, "guard", "hoop-1", "hull-deep", ZINC, octa(0, 0, .29), octa(0, 0, .265), .07, .095)
tray(half, "guard", "hoop-2", "hull-deep", ZINC, octa(0, 0, .29), octa(0, 0, .265), .14, .165)
tier(half, "cowl-rim", "cyan", HAT, .2, .375, .235, .375, .02)
tier(half, "cowl-shoulder", "hull-lift", HAT, .235, .375, .3, .345, .02)
tier(half, "cowl-slope", "hull", HAT, .3, .345, .4, .23, .02)
tier(half, "cowl-cap", "hull-lift", HAT, .4, .23, .48, .06)

tray(coarse, "curb", "curb-flange", "hull-deep", ZINC, square(.42, .04), square(.235), 0, .04)
tray(coarse, "curb", "curb-wall", "hull", ZINC, square(.293), square(.235), .04, .345)
tray(coarse, "curb", "curb-frame", "cyan", "softwood", square(.293), square(.235), .345, .4)
tray(coarse, "unit", "base-plate", "hull", ZINC, square(.2975), octa(0, 0, .15), 0, .035)
tray(coarse, "guard", "hoop", "hull-deep", ZINC, octa(0, 0, .29), octa(0, 0, .24), .095, .14)
tier(coarse, "cowl-rim", "cyan", HAT, .2, .375, .245, .375, .04)
tier(coarse, "cowl-shoulder", "hull-lift", HAT, .245, .375, .31, .338, .04)
tier(coarse, "cowl-slope", "hull", HAT, .31, .338, .4, .23, .04)
tier(coarse, "cowl-cap", "hull-lift", HAT, .4, .23, .48, .06)

tray(speck, "curb", "curb-flange", "hull-deep", ZINC, square(.42, .06), square(.2), 0, .1)
tray(speck, "curb", "curb-wall", "hull", ZINC, square(.293), square(.2), .1, .4)
tier(speck, "base-plate", "hull", ZINC, 0, .2975, .06, .2975)
tier(speck, "cowl-rim", "cyan", HAT, .195, .375, .285, .355)
tier(speck, "cowl-slope", "hull-lift", HAT, .285, .355, .4, .225)
tier(speck, "cowl-cap", "hull", HAT, .4, .225, .48, .06)

s.finish(
    ["A used roof exhaust fan as a small docked saucer: an octagonal hat with a cyan rim over an open dark cage, a holo wheel glowing inside, one magenta steel strap over the crown, cut cyan screws at the plate corners, and the new curb with its cyan landing frame beside the pallet.",
     "Ein gebrauchter Dachventilator als kleine angedockte Untertasse: ein achteckiger Hut mit zyanblauem Rand über einem offenen dunklen Käfig, darin ein leuchtendes Holo-Rad, ein magentafarbenes Stahlband über dem Scheitel, abgetrennte zyanblaue Schrauben an den Plattenecken und neben der Palette der neue Sockel mit seinem zyanblauen Landerahmen.",
     "Hat 750 mm across and 280 mm high, cage 580 mm, base plate 595 mm, wheel 400 mm, fan 480 mm high on a pallet of 800 by 600 by 144 mm; curb 586 mm with a flange of 840 mm, 1.78 m long together.",
     "Hut 750 mm breit und 280 mm hoch, Käfig 580 mm, Grundplatte 595 mm, Laufrad 400 mm, Ventilator 480 mm hoch auf einer Palette von 800 mal 600 mal 144 mm; Sockel 586 mm mit einem Flansch von 840 mm, zusammen 1,78 m lang."],
    [["The spun hat is five hollow octagonal tiers, the bird guard three octagonal hoops on eight bars of 14 mm, the wheel seven swept blades with one cyan marker between ring and back plate; blocks and bottom boards of the pallet are three notched skids; chalky patches are holo plates on the slope, grease runs visor teeth at the rim; strap, webbing and eyes are thickened inward.",
      "Der gedrückte Hut besteht aus fünf hohlen achteckigen Stufen, das Vogelschutzgitter aus drei achteckigen Reifen auf acht Stäben von 14 mm, das Laufrad aus sieben gepfeilten Schaufeln mit einer zyanblauen Marke zwischen Ring und Bodenscheibe; Klötze und Bodenbretter der Palette sind drei gekerbte Kufen; kreidige Flecken sind Holo-Platten auf der Schräge, Fettläufer Visierzähne am Rand; Band, Gurte und Augen sind nach innen verdickt.",
      "Four of seven hoops, half of the wires, brackets of the hat, shaft, mineral wool in the curb, washers and grinder marks, bird dropping, scratch of the strap, split bottom board.",
      "Vier von sieben Reifen, die Hälfte der Drähte, Halter des Huts, Welle, Mineralwolle im Sockel, Scheiben und Schleifspuren, Vogelkot, Kratzer des Bands, gespaltenes Bodenbrett."],
     ["Hat of four tiers, cage of two hoops on four stays of 25 mm, the wheel one holo drum with a chamfered inlet, deck of three plates with the gaps for the webbing, screws as larger cyan facets, strap and webbing 30 mm wide, one chalky patch.",
      "Hut aus vier Stufen, Käfig aus zwei Reifen auf vier Streben von 25 mm, das Laufrad eine Holo-Trommel mit gefastem Einlauf, Deck aus drei Platten mit den Fugen für die Gurte, Schrauben als grössere zyanblaue Facetten, Band und Gurte 30 mm breit, ein kreidiger Fleck.",
      "Blades, nozzle, posts, carrier plate and motor, seal of the strap, steel link, cables, switch bracket, grease runs, stringers.",
      "Schaufeln, Düse, Stützen, Trägerplatte und Motor, Plombe des Bands, Stahlglied, Kabel, Schalterhalter, Fettläufer, Querhölzer."],
     ["Pallet of a deck on one block of three feet, cage of one hoop of 45 mm on four stays of 50 mm, webbing in halves with their share of the under-run, strap and webbing 50 mm wide, switch one wedge.",
      "Palette aus einem Deck auf einem Block mit drei Füssen, Käfig aus einem Reifen von 45 mm auf vier Streben von 50 mm, Gurte als Hälften mit ihrem Anteil am Unterlauf, Band und Gurte 50 mm breit, der Schalter ein Keil.",
      "Screws, knob, deck boards, strap under the deck, chalky patch.",
      "Schrauben, Drehgriff, Deckbretter, Band unter dem Deck, kreidiger Fleck."],
     ["A dark pallet block, a base slab, the wheel as a holo drum of 540 mm that stands for wheel and cage, a hat of a 90 mm cyan rim and two tiers, the strap 75 mm wide, the switch one nub, the curb a wall on a flange.",
      "Ein dunkler Palettenblock, eine Grundplatte, das Laufrad als Holo-Trommel von 540 mm, die für Rad und Käfig steht, ein Hut aus einem zyanblauen Rand von 90 mm und zwei Stufen, das Band 75 mm breit, der Schalter ein Höcker, der Sockel eine Wand auf einem Flansch.",
      "Cage, lifting webbing, timber frame of the curb, feet of the pallet; the hat is filled.",
      "Käfig, Hebegurte, Holzrahmen des Sockels, Füsse der Palette; der Hut ist gefüllt."]])
fine_lines(s, {50: 0.1, 100: 0.08, 200: 0.06, 500: 0.04}, {50: 0.1, 100: 0.08, 200: 0.06, 500: 0.04})
paint_order(s)
