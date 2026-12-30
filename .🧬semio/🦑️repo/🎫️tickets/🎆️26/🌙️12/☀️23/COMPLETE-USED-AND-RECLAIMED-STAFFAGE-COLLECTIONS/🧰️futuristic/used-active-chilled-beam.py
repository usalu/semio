"""🧊 Two active chilled beams stacked face up on bearers: long navy tubs with a pale face frame, two cyan air blades glowing beside the dark finned coil, the holo front plate standing open with its six slots, a holo spigot in a cyan halo and magenta stubs of the cut suspension rods.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import box, octa, r4
from fine_lines import fine_lines
from paint_order import paint_order

rings = lambda loops: " ".join("M " + " L ".join(f"{r4(a)} {r4(b)}" for a, b in loop) + " Z" for loop in loops)


def tray(sheet, bone, sid, swatch, material, outline, holes, v0, v1):
    """🕳️ A plate with openings lying in the face of its bone: the outline (u, w) without its `holes`, pushed along the normal from `v0` to `v1`; front and plan show the openings, the elevation its edge."""
    order = sheet._order(bone, [[a, v, b] for a, b in outline for v in (v0, v1)], 0)
    flip = lambda loop: [[r4(b), r4(a)] for a, b in loop]
    sheet._solid(bone, sid, swatch, material, "body", {"kind": "extrude", "plane": "zx", "profile": flip(outline), "holes": [flip(hole) for hole in holes], "from": r4(v0), "to": r4(v1)})
    placed = {"solid": {"kind": "extruded", "sweep": "v", "z0": r4(v0), "z1": r4(v1)}}
    solid = {"kind": "poly", "points": [[r4(a), r4(b)] for a, b in outline], "closed": True, **placed}
    pierced = {"kind": "path", "d": rings([outline, *holes]), **placed}
    sheet._shape(bone, sid, swatch, "body", order, pierced, "p")
    sheet._shape(bone, sid, swatch, "body", order, pierced if bone == "plate-b" else solid, "f")
    sheet._shape(bone, sid, swatch, "body", order, solid, "e")


def pane(sheet, bone, sid, swatch, material, outline, holes, w0, w1):
    """⭕ A plate or pipe across the beam: the section (u, v) with its `holes` pushed along the beam from `w0` to `w1`; the elevation looks through it."""
    order = sheet._order(bone, [[a, b, w] for a, b in outline for w in (w0, w1)], 0)
    even = lambda loop: [[r4(a), r4(b)] for a, b in loop]
    sheet._solid(bone, sid, swatch, material, "body", {"kind": "extrude", "plane": "xy", "profile": even(outline), "holes": [even(hole) for hole in holes], "from": r4(w0), "to": r4(w1)})
    placed = {"solid": {"kind": "extruded", "sweep": "w", "z0": r4(w0), "z1": r4(w1)}}
    sheet._shape(bone, sid, swatch, "body", order, {"kind": "path", "d": rings([outline, *holes]), **placed}, "e")
    sheet._shape(bone, sid, swatch, "body", order, {"kind": "poly", "points": even(outline), "closed": True, **placed}, "fp")


s = Plant("used-active-chilled-beam", "painted-steel", "aluminium", "🧱️components")
fine, half, coarse, speck = s.sheets
s.cut("""
facet bearers bearer-rear D@softwood|-.94 -.86 -.35 .012 -.338 0 .338 0 .35 .012 .35 .068 .338 .08 -.338 .08 -.35 .068|-.94 -.86 -.35 .02 -.33 0 .33 0 .35 .02 .35 .08 -.35 .08|-.96 -.84 -.35 .03 -.32 0 .32 0 .35 .03 .35 .08 -.35 .08|-.975 -.825 -.35 .04 -.31 0 .31 0 .35 .04 .35 .08 -.35 .08
facet bearers bearer-front D@softwood|.86 .94 -.35 .012 -.338 0 .338 0 .35 .012 .35 .068 .338 .08 -.338 .08 -.35 .068|.86 .94 -.35 .02 -.33 0 .33 0 .35 .02 .35 .08 -.35 .08|.84 .96 -.35 .03 -.32 0 .32 0 .35 .03 .35 .08 -.35 .08|.825 .975 -.35 .04 -.31 0 .31 0 .35 .04 .35 .08 -.35 .08
facet foam foam-rear V@pe-foam|-.95 -.85 -.3 0 .3 0 .3 .02 .288 .04 .3 .06 .3 .08 -.3 .08 -.3 .06 -.288 .04 -.3 .02|-.95 -.85 -.3 0 .3 0 .28 .04 .3 .08 -.3 .08 -.28 .04|-.96 -.84 -.3 0 .3 0 .3 .08 -.3 .08|-.975 -.825 -.3 0 .3 0 .3 .08 -.3 .08
facet foam foam-front V@pe-foam|.85 .95 -.3 0 .3 0 .3 .02 .288 .04 .3 .06 .3 .08 -.3 .08 -.3 .06 -.288 .04 -.3 .02|.85 .95 -.3 0 .3 0 .28 .04 .3 .08 -.3 .08 -.28 .04|.84 .96 -.3 0 .3 0 .3 .08 -.3 .08|.825 .975 -.3 0 .3 0 .3 .08 -.3 .08
facet beam-a a-tub H|-1.5 1.5 -.3 -.075 -.27 -.105 .27 -.105 .3 -.075 .3 .075 .28 .075 .28 -.068 .262 -.085 -.262 -.085 -.28 -.068 -.28 .075 -.3 .075|-1.5 1.5 -.3 -.065 -.26 -.105 .26 -.105 .3 -.065 .3 .07 .27 .07 .27 -.053 .248 -.075 -.248 -.075 -.27 -.053 -.27 .07 -.3 .07|-1.5 1.5 -.3 -.055 -.25 -.105 .25 -.105 .3 -.055 .3 .055 .25 .055 .25 -.035 .23 -.055 -.23 -.055 -.25 -.035 -.25 .055 -.3 .055|-1.5 1.5 -.3 -.055 -.25 -.105 .25 -.105 .3 -.055 .3 .105 -.3 .105
facet beam-b b-tub H|-1.5 1.5 -.3 -.075 -.27 -.105 .27 -.105 .3 -.075 .3 .075 .28 .075 .28 -.068 .262 -.085 -.262 -.085 -.28 -.068 -.28 .075 -.3 .075|-1.5 1.5 -.3 -.065 -.26 -.105 .26 -.105 .3 -.065 .3 .07 .27 .07 .27 -.053 .248 -.075 -.248 -.075 -.27 -.053 -.27 .07 -.3 .07|-1.5 1.5 -.3 -.055 -.25 -.105 .25 -.105 .3 -.055 .3 .055 .25 .055 .25 -.035 .23 -.055 -.23 -.055 -.25 -.035 -.25 .055 -.3 .055|-1.5 1.5 -.3 -.055 -.25 -.105 .25 -.105 .3 -.055 .3 0 -.3 0
facet beam-a a-cap-plain L|1.47 1.492 -.28 -.068 -.262 -.085 .262 -.085 .28 -.068 .28 .075 -.28 .075|1.46 1.49 -.27 -.053 -.248 -.075 .248 -.075 .27 -.053 .27 .07 -.27 .07|1.42 1.48 -.25 -.035 -.23 -.055 .23 -.055 .25 -.035 .25 .055 -.25 .055|-
facet beam-b b-cap-plain L|1.47 1.492 -.28 -.068 -.262 -.085 .262 -.085 .28 -.068 .28 .075 -.28 .075|1.46 1.49 -.27 -.053 -.248 -.075 .248 -.075 .27 -.053 .27 .07 -.27 .07|1.42 1.48 -.25 -.035 -.23 -.055 .23 -.055 .25 -.035 .25 .055 -.25 .055|-
facet beam-a a-cap-connection D|-|-1.49 -1.46 -.27 -.053 -.248 -.075 .248 -.075 .27 -.053 .27 .07 -.27 .07|-1.48 -1.42 -.25 -.035 -.23 -.055 .23 -.055 .25 -.035 .25 .055 -.25 .055|-
facet beam-b b-cap-connection D|-|-1.49 -1.46 -.27 -.053 -.248 -.075 .248 -.075 .27 -.053 .27 .07 -.27 .07|-1.48 -1.42 -.25 -.035 -.23 -.055 .23 -.055 .25 -.035 .25 .055 -.25 .055|-
facet beam-a a-plenum V@galvanised-steel|-1.44 1.44 -.11 -.08 .11 -.08 .11 .005 .09 .025 -.09 .025 -.11 .005|-|-|-
facet beam-b b-plenum V@galvanised-steel|-1.44 1.44 -.11 -.08 .11 -.08 .11 .005 .09 .025 -.09 .025 -.11 .005|-|-|-
facet beam-a a-bracket-rear O@galvanised-steel|-1.025 -.975 -.327 -.107 -.272 -.107 -.272 -.097 .272 -.097 .272 -.107 .327 -.107 .327 -.085 -.327 -.085|-|-|-
facet beam-a a-bracket-front O@galvanised-steel|.975 1.025 -.327 -.107 -.272 -.107 -.272 -.097 .272 -.097 .272 -.107 .327 -.107 .327 -.085 -.327 -.085|-|-|-
facet beam-b b-bracket-rear O@galvanised-steel|-1.025 -.975 -.327 -.107 -.272 -.107 -.272 -.097 .272 -.097 .272 -.107 .327 -.107 .327 -.085 -.327 -.085|-|-|-
facet beam-b b-bracket-front O@galvanised-steel|.975 1.025 -.327 -.107 -.272 -.107 -.272 -.097 .272 -.097 .272 -.107 .327 -.107 .327 -.085 -.327 -.085|-|-|-
facet beam-a a-rods-rear M@zinc-plated-steel|-1.0125 -.9875 -.323 -.155 -.303 -.155 -.303 -.095 .303 -.095 .303 -.155 .323 -.155 .323 -.065 .303 -.065 .303 -.088 -.303 -.088 -.303 -.065 -.323 -.065|-1.0175 -.9825 -.328 -.155 -.301 -.155 -.301 -.1 .301 -.1 .301 -.155 .328 -.155 .328 -.045 .301 -.045 .301 -.085 -.301 -.085 -.301 -.045 -.328 -.045|-1.035 -.965 -.335 -.135 -.29 -.135 -.29 -.1 .29 -.1 .29 -.135 .335 -.135 .335 -.035 .295 -.035 .295 -.07 -.295 -.07 -.295 -.035 -.335 -.035|-
facet beam-a a-rods-front M@zinc-plated-steel|.9875 1.0125 -.323 -.155 -.303 -.155 -.303 -.095 .303 -.095 .303 -.155 .323 -.155 .323 -.065 .303 -.065 .303 -.088 -.303 -.088 -.303 -.065 -.323 -.065|.9825 1.0175 -.328 -.155 -.301 -.155 -.301 -.1 .301 -.1 .301 -.155 .328 -.155 .328 -.045 .301 -.045 .301 -.085 -.301 -.085 -.301 -.045 -.328 -.045|.965 1.035 -.335 -.135 -.29 -.135 -.29 -.1 .29 -.1 .29 -.135 .335 -.135 .335 -.035 .295 -.035 .295 -.07 -.295 -.07 -.295 -.035 -.335 -.035|-
facet beam-b b-rods-rear M@zinc-plated-steel|-1.0125 -.9875 -.323 -.155 -.303 -.155 -.303 -.095 .303 -.095 .303 -.155 .323 -.155 .323 -.065 .303 -.065 .303 -.088 -.303 -.088 -.303 -.065 -.323 -.065|-1.0175 -.9825 -.328 -.155 -.301 -.155 -.301 -.1 .301 -.1 .301 -.155 .328 -.155 .328 -.045 .301 -.045 .301 -.085 -.301 -.085 -.301 -.045 -.328 -.045|-1.035 -.965 -.335 -.135 -.29 -.135 -.29 -.1 .29 -.1 .29 -.135 .335 -.135 .335 -.035 .295 -.035 .295 -.07 -.295 -.07 -.295 -.035 -.335 -.035|-1.05 -.95 -.33 -.1 .33 -.1 .33 0 -.33 0
facet beam-b b-rods-front M@zinc-plated-steel|.9875 1.0125 -.323 -.155 -.303 -.155 -.303 -.095 .303 -.095 .303 -.155 .323 -.155 .323 -.065 .303 -.065 .303 -.088 -.303 -.088 -.303 -.065 -.323 -.065|.9825 1.0175 -.328 -.155 -.301 -.155 -.301 -.1 .301 -.1 .301 -.155 .328 -.155 .328 -.045 .301 -.045 .301 -.085 -.301 -.085 -.301 -.045 -.328 -.045|.965 1.035 -.335 -.135 -.29 -.135 -.29 -.1 .29 -.1 .29 -.135 .335 -.135 .335 -.035 .295 -.035 .295 -.07 -.295 -.07 -.295 -.035 -.335 -.035|.95 1.05 -.33 -.1 .33 -.1 .33 0 -.33 0
facet beam-a a-blade-left C@galvanised-steel|-1.45 1.45 .143 .018 .264 .055 .264 .071 .143 .034|-|-|-
facet beam-a a-blade-right C@galvanised-steel|-1.45 1.45 -.143 .018 -.264 .055 -.264 .071 -.143 .034|-|-|-
facet beam-b b-blade-left C@galvanised-steel|-1.45 1.45 .143 .018 .264 .055 .264 .071 .143 .034|-|-|-
facet beam-b b-blade-right C@galvanised-steel|-1.45 1.45 -.143 .018 -.264 .055 -.264 .071 -.143 .034|-|-|-
facet beam-a a-air-bed C@galvanised-steel|-|-1.45 1.45 -.265 .052 -.265 .03 -.15 -.01 .15 -.01 .265 .03 .265 .052 .15 .015 -.15 .015|-1.41 1.41 -.245 .05 -.245 .01 -.15 -.025 .15 -.025 .245 .01 .245 .05 .15 .015 -.15 .015|-
facet beam-b b-air-bed C@galvanised-steel|-|-1.45 1.45 -.265 .052 -.265 .03 -.15 -.01 .15 -.01 .265 .03 .265 .052 .15 .015 -.15 .015|-1.41 1.41 -.245 .05 -.245 .01 -.15 -.025 .15 -.025 .245 .01 .245 .05 .15 .015 -.15 .015|-1.4 1.4 -.2 0 .2 0 .2 .05 -.2 .05
slab beam-b coil-pack D@aluminium-fin|.03 .074 -.14 -1.36 .14 -1.36 .14 1.36 -.14 1.36|.015 .06 -.145 -1.37 .145 -1.37 .145 1.37 -.145 1.37|-|-
slab beam-b coil-block L@aluminium-fin|-|-|.015 .062 -.11 -1.39 .11 -1.39 .13 -1.37 .13 1.37 .11 1.39 -.11 1.39 -.13 1.37 -.13 -1.37|-
slab beam-b coil-header C@copper|.05 .086 -.125 -1.385 -.125 -1.41 -.11 -1.425 .11 -1.425 .125 -1.41 .125 -1.385|.03 .076 -.13 -1.385 -.13 -1.43 .13 -1.43 .13 -1.385|-|-
slab beam-b coil-bends C@copper|.05 .086 -.125 1.38 .125 1.38 .125 1.41 .11 1.425 .095 1.41 .085 1.395 .07 1.41 .055 1.425 .04 1.41 .015 1.395 0 1.425 -.015 1.395 -.04 1.41 -.055 1.425 -.07 1.41 -.085 1.395 -.095 1.41 -.11 1.425 -.125 1.41|-|-|-
slab beam-b bent-fins O@aluminium-fin|.085 .089 -.045 .47 -.01 .35 .035 .39 .1 .34 .115 .5 .08 .56 .105 .66 .04 .72 .01 .66 -.05 .7 -.03 .58|.075 .08 -.06 .45 -.01 .32 .115 .34 .09 .54 .115 .7 .02 .75 -.06 .68|.06 .068 -.13 .3 .13 .42 .13 .78 -.13 .66|-
facet beam-b hinge-rear D@zinc-plated-steel|-1.25 -1.15 -.282 .1 -.275 .093 -.265 .093 -.258 .1 -.258 .11 -.265 .117 -.275 .117 -.282 .11|-|-|-
facet beam-b hinge-middle D@zinc-plated-steel|-.05 .05 -.282 .1 -.275 .093 -.265 .093 -.258 .1 -.258 .11 -.265 .117 -.275 .117 -.282 .11|-|-|-
facet beam-b hinge-front D@zinc-plated-steel|1.15 1.25 -.282 .1 -.275 .093 -.265 .093 -.258 .1 -.258 .11 -.265 .117 -.275 .117 -.282 .11|-|-|-
cross beam-a a-type-plate C@aluminium|.299 .303 -.03 -1.33 .02 -1.33 .03 -1.32 .03 -1.2 -.02 -1.2 -.03 -1.21|.299 .306 -.035 -1.34 .035 -1.34 .035 -1.2 -.035 -1.2|-|-
cross beam-b b-type-plate C@aluminium|.299 .303 -.03 -1.33 .02 -1.33 .03 -1.32 .03 -1.2 -.02 -1.2 -.03 -1.21|.299 .306 -.035 -1.34 .035 -1.34 .035 -1.2 -.035 -1.2|-|-
cross beam-a a-side-dust O@painted-steel|.299 .302 .066 -.92 .03 -.82 .012 -.7 .038 -.57 .024 -.48 .066 -.38|.299 .304 .06 -.92 .02 -.8 .005 -.68 .03 -.55 .06 -.38|-|-
cross beam-a a-side-dust-small O@painted-steel|.299 .302 .066 .2 .02 .36 .04 .5 .026 .62 .066 .74|-|-|-
cross beam-b b-side-dust O@painted-steel|.299 .302 .066 -.79 .038 -.66 .026 -.53 0 -.41 .03 -.29 .066 -.17|.299 .304 .06 -.8 .03 -.65 -.01 -.42 .025 -.28 .06 -.16|-|-
cross beam-b b-side-dust-small O@painted-steel|.299 .302 .066 .34 .034 .47 .008 .6 .042 .73 .066 .83|.299 .304 .06 .32 .03 .46 0 .6 .035 .74 .06 .86|-|-
slab plate-b b-rib-rear H@perforated-steel|-.022 -.012 .06 -.505 .075 -.52 .465 -.52 .48 -.505 .48 -.475 .465 -.46 .075 -.46 .06 -.475|-|-|-
slab plate-b b-rib-front H@perforated-steel|-.022 -.012 .06 .475 .075 .46 .465 .46 .48 .475 .48 .505 .465 .52 .075 .52 .06 .505|-|-|-
slab plate-b b-dust-hinge V@perforated-steel|-.0165 .001 .046 -1.43 .1 -1.29 .118 -1.08 .09 -.86 .105 -.7 .046 -.55|-.028 .003 .066 -1.42 .13 -1.2 .115 -.9 .14 -.7 .066 -.45|-|-
slab plate-b b-dust-latch V@perforated-steel|-.0165 .001 .494 -.42 .44 -.24 .415 -.03 .45 .16 .494 .4|-.028 .003 .474 -.4 .41 -.15 .43 .1 .474 .38|-|-
slab plate-b b-dust-tail V@perforated-steel|-.0165 .001 .494 .55 .455 .7 .43 .92 .4 1.15 .44 1.3 .494 1.43|-.028 .003 .474 .55 .42 .75 .375 1.15 .43 1.3 .474 1.43|-|-
slab beam-a a-dust-hinge V@perforated-steel|.09 .107 -.224 -1.4 -.17 -1.18 -.152 -.94 -.185 -.7 -.224 -.55|.082 .108 -.204 -1.4 -.14 -1.1 -.16 -.75 -.204 -.5|-|-
slab beam-a a-dust-latch V@perforated-steel|.09 .107 .224 .56 .175 .74 .16 1.03 .18 1.22 .224 1.4|-|-|-
facet plate-b b-plate-slab O@perforated-steel|-|-|-|-1.497 1.497 0 0 0 -.045 .03 -.075 .515 -.075 .54 -.05 .54 0
facet beam-a a-spigot C@galvanised-steel|-|-|-|-1.575 -1.49 .07 -.059 .07 -.001 .029 .04 -.029 .04 -.07 -.001 -.07 -.059 -.029 -.1 .029 -.1
facet beam-b b-spigot C@galvanised-steel|-|-|-|-1.575 -1.49 .07 -.059 .07 -.001 .029 .04 -.029 .04 -.07 -.001 -.07 -.059 -.029 -.1 .029 -.1
facet beam-a a-pipes C@copper|-|-|-1.56 -1.47 -.15 .018 .15 .018 .15 .05 -.15 .05|-
facet beam-b b-pipes C@copper|-|-|-1.56 -1.47 -.15 .018 .15 .018 .15 .05 -.15 .05|-
""")

for k in "ab":
    beam = f"beam-{k}"
    tray(fine, beam, f"{k}-face-frame", "hull-lift", None, box(-.3, -1.5, .3, 1.5), [box(-.271, -1.47, .271, 1.47)], .075, .105)
    tray(half, beam, f"{k}-face-frame", "hull-lift", None, box(-.3, -1.5, .3, 1.5), [box(-.27, -1.46, .27, 1.46)], .07, .105)
    tray(coarse, beam, f"{k}-face-frame", "hull-lift", None, box(-.3, -1.5, .3, 1.5), [box(-.27, -1.45, .27, 1.45)], .055, .105)
    pane(fine, beam, f"{k}-cap-connection", "hull-deep", None, [[-.28, -.068], [-.262, -.085], [.262, -.085], [.28, -.068], [.28, .075], [-.28, .075]], [octa(0, -.0395, .044)], -1.492, -1.47)
    pane(fine, beam, f"{k}-spigot", "holo", "galvanised-steel", octa(0, -.0395, .0625), [octa(0, -.0395, .046)], -1.56, -1.47)
    pane(fine, beam, f"{k}-tape-halo", "cyan", "aluminium-tape", octa(0, -.0395, .074), [octa(0, -.0395, .0625)], -1.528, -1.492)
    pane(half, beam, f"{k}-spigot", "holo", "galvanised-steel", octa(0, -.0395, .066), [octa(0, -.0395, .04)], -1.56, -1.47)
    pane(coarse, beam, f"{k}-spigot", "holo", "galvanised-steel", octa(0, -.0395, .066), [octa(0, -.0395, .033)], -1.56, -1.45)
    for name, u, v in (("flow", -.14, .046), ("return", .14, .053)):
        fine.plate(beam, f"{k}-stub-{name}", "holo", octa(u, v, .0125), -1.545, -1.48, mat="copper", role="body")
        fine.plate(beam, f"{k}-stub-cap-{name}", "cyan", octa(u, v, .018), -1.565, -1.535, mat="cap-plastic", role="body")
        half.plate(beam, f"{k}-stub-{name}", "cyan", octa(u, v - .006, .022), -1.565, -1.48, mat="copper", role="body")

tray(fine, "beam-b", "coil-fins", "hull-lift", "aluminium-fin", box(-.14, -1.36, .14, 1.36), [box(-.115, .175 * i - .055, .115, .175 * i + .055) for i in range(-7, 8)], .074, .085)
tray(half, "beam-b", "coil-fins", "hull-lift", "aluminium-fin", box(-.145, -1.37, .145, 1.37), [box(-.105, .3 * i - .09, .105, .3 * i + .09) for i in range(-4, 5)], .06, .075)

bays = ((-1.44, -.53), (-.45, .45), (.53, 1.44))
for sheet_bone, k, u, v in (("plate-b", "b", 0, 0), ("beam-a", "a", -.27, .105)):
    tray(fine, sheet_bone, f"{k}-plate-frame", "hull", "perforated-steel", box(u, -1.497, u + .54, 1.497), [box(u + .014, -1.483, u + .526, 1.483)], v - .018, v)
    tray(fine, sheet_bone, f"{k}-plate-field", "holo", "perforated-steel", box(u + .014, -1.483, u + .526, 1.483), [box(u + a, lo, u + b, hi) for a, b in ((.024, .046), (.494, .516)) for lo, hi in bays], v - .0145, v - .002)
    tray(half, sheet_bone, f"{k}-plate", "holo", "perforated-steel", box(u, -1.497, u + .54, 1.497), [box(u + a, lo, u + b, hi) for a, b in ((.03, .066), (.474, .51)) for lo, hi in ((-1.44, -.04), (.04, 1.44))], v - .025, v)
    tray(coarse, sheet_bone, f"{k}-plate", "holo", "perforated-steel", box(u, -1.497, u + .54, 1.497), [box(u + a, -1.4, u + b, 1.4) for a, b in ((.05, .105), (.435, .49))], v - .04, v)

tray(speck, "beam-b", "b-face-frame", "hull-lift", None, box(-.3, -1.5, .3, 1.5), [box(-.2, -1.4, .2, 1.4)], 0, .105)

s.finish(
    ["Two used active chilled beams lie face up in a stack: long navy tubs with a pale face frame, two cyan air blades glowing on either side of the dark finned coil, the holo front plate of the upper beam standing open with its discharge slots, a holo spigot at the end and magenta stubs where the suspension rods were cut.",
     "Zwei gebrauchte aktive Kühlbalken liegen mit der Sichtseite nach oben im Stapel: lange marineblaue Wannen mit hellem Rahmen, zwei zyanblaue Luftblätter leuchten beiderseits des dunklen Lamellenregisters, die Holo-Frontplatte des oberen Balkens steht mit ihren Schlitzen offen, am Ende ein Holo-Stutzen und magentafarbene Stummel der abgeschnittenen Gewindestangen.",
     "Each beam 3.0 by 0.6 by 0.21 m with cut lower corners, on two bearers and two foam blocks of 80 mm; the plate of 0.54 m stands 10 degrees past the vertical and reaches 1.11 m; spigot 125 mm across.",
     "Jeder Balken 3,0 mal 0,6 mal 0,21 m mit gekappten unteren Kanten, auf zwei Kanthölzern und zwei Schaumstoffblöcken von 80 mm; die 0,54 m breite Platte steht 10 Grad über die Senkrechte hinaus und reicht bis 1,11 m; Stutzen 125 mm dick."],
    [["Each tub is one folded section of 20 mm, open to its face, with recessed end caps, dark at the connections and pale at the plain end; the guide plates are two cyan blades that shine through the slots of a closed plate; 907 fins become a grid of sixteen bars over a dark pack, the return bends one toothed strip; each pair of rod stubs is one magenta part joined inside the back panel; dust beside the slots and on the sides lies as faceted flakes, a tape remnant is the cyan halo of the spigot.",
      "Jede Wanne ist ein gefaltetes Profil von 20 mm, zur Sichtseite offen, mit zurückgesetzten Endkappen, dunkel an den Anschlüssen und hell am glatten Ende; die Leitbleche sind zwei zyanblaue Blätter, die durch die Schlitze einer geschlossenen Platte leuchten; 907 Lamellen werden ein Raster aus sechzehn Stegen über einem dunklen Paket, die Rohrbögen ein gezahnter Streifen; je zwei Stangenstummel sind ein magentafarbenes Teil, in der Rückwand verbunden; Staub neben den Schlitzen und an den Seiten liegt als facettierte Schuppen, ein Klebebandrest ist der zyanblaue Hof des Stutzens.",
      "Nozzles, single tubes, nuts, lip seal, latches, perforation, the coil of the closed lower beam.",
      "Düsen, einzelne Rohre, Muttern, Lippendichtung, Verschlüsse, Lochung, das Register des geschlossenen unteren Balkens."],
     ["Walls 30 mm; both blades become one folded cyan bed under the coil, whose grid has ten bars; the plate is one holo tray of 25 mm with four slots of 36 mm; bracket and rod are one magenta hook of 35 mm; the pipe stubs are 44 mm across.",
      "Wände 30 mm; beide Blätter werden ein gefaltetes zyanblaues Bett unter dem Register, dessen Raster zehn Stege hat; die Platte ist eine Holo-Wanne von 25 mm mit vier Schlitzen von 36 mm; Halter und Stange sind ein magentafarbener Haken von 35 mm; die Rohrstummel sind 44 mm dick.",
      "Plenum, ribs and fold frame of the plate, hinges, tape, return bends, two of the dust flakes.",
      "Luftkasten, Rippen und Kantrahmen der Platte, Scharniere, Klebeband, Rohrbögen, zwei der Staubschuppen."],
     ["Walls 50 mm, coil one pale block of 0.26 m with a slanted holo scar for the bent fins, the plate 40 mm with two long slots of 55 mm, both pipe stubs one cyan bar over the spigot, hooks 70 mm wide, bearers and foam 120 mm.",
      "Wände 50 mm, Register ein heller Block von 0,26 m mit schräger Holo-Narbe für die verbogenen Lamellen, die Platte 40 mm mit zwei langen Schlitzen von 55 mm, beide Rohrstummel ein zyanblauer Balken über dem Stutzen, Haken 70 mm breit, Kanthölzer und Schaumstoff 120 mm.",
      "Fin grid, header, dust, type plates.",
      "Lamellenraster, Sammler, Staub, Typenschilder."],
     ["Thirteen parts: the lower beam one block, the upper a block under a pale frame around one sunk cyan bed, the open plate a faceted slab of 75 mm, both spigots cyan octagons of 140 mm, the cut rods of the upper beam two magenta bands of 100 mm, bearers and foam 150 mm.",
      "Dreizehn Teile: der untere Balken ein Block, der obere ein Block unter hellem Rahmen um ein versenktes zyanblaues Bett, die offene Platte eine facettierte Tafel von 75 mm, beide Stutzen zyanblaue Achtecke von 140 mm, die abgeschnittenen Stangen des oberen Balkens zwei magentafarbene Bänder von 100 mm, Kanthölzer und Schaumstoff 150 mm.",
      "Slots, coil, pipe stubs, end caps, the rods of the lower beam, every other trace.",
      "Schlitze, Register, Rohrstummel, Endkappen, die Stangen des unteren Balkens, jede andere Spur."]])
fine_lines(s, {50: 0.12, 100: 0.1, 200: 0.07, 500: 0.04}, {50: 0.1, 100: 0.08, 200: 0.06, 500: 0.05})
paint_order(s)
