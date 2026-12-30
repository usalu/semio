"""🪨 Reclaimed roof slates stand on edge in a slatted crate on a Euro pallet: teal combs behind navy slats, the fifteen slates of the patch as ribs of light between their teeth, the middle course in cyan and the nail holes in magenta.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import json
import re
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
import engine
from fine_lines import fine_lines
from paint_order import paint_order


def n(value):
    """🔢 A length in metres without float noise."""
    return f"{round(value, 4) + 0.0:g}"


def slits(first, pitch, count, width):
    """🎼 The two edges of every slit between the teeth of a comb."""
    return [(first + pitch * i - width / 2, first + pitch * i + width / 2) for i in range(count)]


FINE = slits(-.4487, .0506, 19, .028)
MEDIUM = slits(-.4482, .1012, 10, .036)
WIDE = slits(-.4447, .1012, 9, .044)


def comb(rail, root, tip, cuts):
    """🪮 A comb across the 1045 mm of a row: closed edge at `rail`, slits from `root` to the free edge at `tip`."""
    return " ".join([f"{rail} -.5225 {rail} .5225 {tip} .5225", *(f"{tip} {n(b)} {root} {n(b)} {root} {n(a)} {tip} {n(a)}" for a, b in reversed(cuts)), f"{tip} -.5225"])


PLAIN = ("0 0 .3 0 .3 .2 0 .2",) * 3
TAIL = ("0 0 .3 0 .3 .155 .262 .2 0 .2", "0 0 .3 0 .3 .15 .255 .2 0 .2", "0 0 .3 0 .3 .2 0 .2")
SHOULDER = ("0 .03 .022 0 .268 0 .3 .036 .3 .2 0 .2", "0 0 .255 0 .3 .05 .3 .2 0 .2", "0 0 .235 0 .3 .07 .3 .2 0 .2")
PATCH = (
    ("c0-0", "O", PLAIN), ("c0-1", "V", SHOULDER), ("c0-2", "O", PLAIN),
    ("c1-0", "V", PLAIN), ("c1-1", "O", TAIL), ("c1-2", "V", PLAIN),
    ("c2-0", "C", PLAIN), ("c2-1", "C", SHOULDER), ("c2-2", "C", PLAIN),
    ("c3-0", "V", PLAIN), ("c3-1", "O", TAIL), ("c3-2", "V", PLAIN),
    ("c4-0", "O", PLAIN), ("c4-1", "V", SHOULDER), ("c4-2", "O", PLAIN),
)


def slates():
    """🪨 The fifteen slates of the patch, each on its own bone: 20, 25 and 40 mm thick (the weather side is −w), the lost corners cut large."""
    for key, swatch, (fine, medium, wide) in PATCH:
        yield f"facet slate-{key} leaf-{key} {swatch}|-.006 .014 {fine}|-.008 .017 {medium}|-.012 .028 {wide}|-"
    for column in range(3):
        yield f"facet slate-c4-{column} nail-{column}-low M|-.011 -.006 .072 .03 .09 .012 .108 .03 .09 .048|-|-|-"
        yield f"facet slate-c4-{column} nail-{column}-high M|-.011 -.006 .072 .17 .09 .152 .108 .17 .09 .188|-|-|-"
        yield f"facet slate-c4-{column} nail-line-{column} M|-|-.014 -.002 .075 .025 .105 .025 .105 .175 .075 .175|-.02 0 .065 .03 .115 .03 .115 .17 .065 .17|-"


def cut_at(points, at, keep):
    """✂️ The part of a slate outline between two distances from its head."""
    for limit, sign in ((at, 1), (keep, -1)):
        out = []
        for (u0, v0), (u1, v1) in zip(points, points[1:] + points[:1]):
            a, b = sign * (u0 - limit), sign * (u1 - limit)
            if a >= 0:
                out.append([u0, v0])
            if a * b < 0:
                out.append([limit, round(v0 + (v1 - v0) * a / (a - b), 4)])
        points = out
    return points


def bond(plant):
    """🧱 Draws the slates of the three lower courses in the front view in three parts, because the product ranks a gently turned plate by its nearest point only and would paint their covered heads over the courses above."""
    file = engine.rendition(plant.fig.folder, "futuristic")[1]
    out, view = [], ""
    for line in file.read_text(encoding="utf-8").split("\n"):
        heading = re.match(r'\s*"(elevation|front|plan)": \[', line)
        view = heading[1] if heading else view
        if view == "front" and re.match(r'\s*\{"id": "leaf-c[012]-', line):
            shape = json.loads(line.strip().rstrip(","))
            parts = [{**shape, "id": f"{shape['id']}{part}", "points": cut_at(shape["points"], a, b)} for part, a, b in (("-top", 0, .1), ("-middle", .1, .2), ("", .2, .3))]
            out += [line[:len(line) - len(line.lstrip())] + json.dumps(part, ensure_ascii=False) + "," for part in parts]
            if not line.rstrip().endswith(","):
                out[-1] = out[-1][:-1]
        else:
            out.append(line)
    file.write_text("\n".join(out), encoding="utf-8")


s = Plant("reclaimed-slate-crate", "crate-timber", "slate-weathered", "🧱️components")
s.cut(f"""
cross pallet runner-rear D@pallet-timber|0 .1 -.144 -.6 -.144 .6 -.044 .6 -.044 .455 -.104 .455 -.122 .437 -.122 .09 -.104 .0725 -.044 .0725 -.044 -.0725 -.104 -.0725 -.122 -.09 -.122 -.437 -.104 -.455 -.044 -.455 -.044 -.6|0 .1 -.144 -.6 -.144 .6 -.044 .6 -.044 .45 -.084 .45 -.114 .42 -.114 .105 -.084 .075 -.044 .075 -.044 -.075 -.084 -.075 -.114 -.105 -.114 -.42 -.084 -.45 -.044 -.45 -.044 -.6|0 .12 -.144 -.6 -.144 -.45 -.064 -.43 -.064 -.1 -.144 -.08 -.144 .08 -.064 .1 -.064 .43 -.144 .45 -.144 .6 -.044 .6 -.044 -.6|-
cross pallet runner-middle D@pallet-timber|.3275 .4725 -.144 -.6 -.144 .6 -.044 .6 -.044 .455 -.104 .455 -.122 .437 -.122 .09 -.104 .0725 -.044 .0725 -.044 -.0725 -.104 -.0725 -.122 -.09 -.122 -.437 -.104 -.455 -.044 -.455 -.044 -.6|.325 .475 -.144 -.6 -.144 .6 -.044 .6 -.044 .45 -.084 .45 -.114 .42 -.114 .105 -.084 .075 -.044 .075 -.044 -.075 -.084 -.075 -.114 -.105 -.114 -.42 -.084 -.45 -.044 -.45 -.044 -.6|.325 .475 -.144 -.6 -.144 -.45 -.064 -.43 -.064 -.1 -.144 -.08 -.144 .08 -.064 .1 -.064 .43 -.144 .45 -.144 .6 -.044 .6 -.044 -.6|-
cross pallet runner-front D@pallet-timber|.7 .8 -.144 -.6 -.144 .6 -.044 .6 -.044 .455 -.104 .455 -.122 .437 -.122 .09 -.104 .0725 -.044 .0725 -.044 -.0725 -.104 -.0725 -.122 -.09 -.122 -.437 -.104 -.455 -.044 -.455 -.044 -.6|.7 .8 -.144 -.6 -.144 .6 -.044 .6 -.044 .45 -.084 .45 -.114 .42 -.114 .105 -.084 .075 -.044 .075 -.044 -.075 -.084 -.075 -.114 -.105 -.114 -.42 -.084 -.45 -.044 -.45 -.044 -.6|.68 .8 -.144 -.6 -.144 -.45 -.064 -.43 -.064 -.1 -.144 -.08 -.144 .08 -.064 .1 -.064 .43 -.144 .45 -.144 .6 -.044 .6 -.044 -.6|-
sail pallet cross-board-right H@pallet-timber|-.6 -.455 0 .1 .8 .1 .8 .122 0 .122|-|-|-
sail pallet cross-board-centre H@pallet-timber|-.0725 .0725 0 .1 .8 .1 .8 .122 0 .122|-|-|-
sail pallet cross-board-left H@pallet-timber|.455 .6 0 .1 .8 .1 .8 .122 0 .122|-|-|-
slab pallet deck-board-1 L@pallet-timber|-.022 0 0 -.6 .145 -.6 .145 .6 0 .6|-|-|-
slab pallet deck-board-2 H@pallet-timber|-.022 0 .186 -.6 .286 -.6 .286 .6 .186 .6|-|-|-
slab pallet deck-board-3 L@pallet-timber|-.022 0 .3275 -.6 .4725 -.6 .4725 .56 .44 .6 .3275 .6|-|-|-
slab pallet deck-board-4 H@pallet-timber|-.022 0 .514 -.6 .614 -.6 .614 .6 .514 .6|-|-|-
slab pallet deck-board-5 L@pallet-timber|-.022 0 .655 -.6 .8 -.6 .8 .6 .655 .6|-|-|-
slab pallet deck H@pallet-timber|-|-.044 0 .02 -.6 .78 -.6 .8 -.58 .8 .58 .78 .6 .02 .6 0 .58 0 -.58|-.044 0 .04 -.6 .76 -.6 .8 -.56 .8 .56 .76 .6 .04 .6 0 .56 0 -.56|-
cross pallet pallet-slab D@pallet-timber|-|-|-|0 .8 -.144 -.6 -.144 -.38 -.074 -.35 -.074 -.21 -.144 -.18 -.144 .18 -.074 .21 -.074 .35 -.144 .38 -.144 .6 0 .6 0 -.6
slab crate post-rear-right L|0 .445 .042 -.57 .125 -.57 .125 -.545 .055 -.545 .055 -.5 .03 -.5 .03 -.558|0 .445 .046 -.57 .125 -.57 .125 -.54 .06 -.54 .06 -.5 .03 -.5 .03 -.554|-|-
slab crate post-front-right L|0 .445 .758 -.57 .675 -.57 .675 -.545 .745 -.545 .745 -.5 .77 -.5 .77 -.558|0 .445 .754 -.57 .675 -.57 .675 -.54 .74 -.54 .74 -.5 .77 -.5 .77 -.554|-|-
slab crate post-rear-left L|0 .445 .042 .57 .125 .57 .125 .545 .055 .545 .055 .5 .03 .5 .03 .558|0 .445 .046 .57 .125 .57 .125 .54 .06 .54 .06 .5 .03 .5 .03 .554|-|-
slab crate post-front-left L|0 .445 .758 .57 .675 .57 .675 .545 .745 .545 .745 .5 .77 .5 .77 .558|0 .445 .754 .57 .675 .57 .675 .54 .74 .54 .74 .5 .77 .5 .77 .554|-|-
slab crate cleat-rear L|0 .445 .03 -.023 .03 .023 .042 .035 .055 .035 .055 -.035 .042 -.035|0 .445 .03 -.024 .03 .024 .046 .04 .06 .04 .06 -.04 .046 -.04|-|-
slab crate cleat-front L|0 .445 .77 -.023 .77 .023 .758 .035 .745 .035 .745 -.035 .758 -.035|0 .445 .77 -.024 .77 .024 .754 .04 .74 .04 .74 -.04 .754 -.04|-|-
cross crate slat-rear-low H|.055 .075 0 -.525 0 .525 .115 .525 .115 .5 .095 .48 .095 .055 .115 .035 .115 -.035 .095 -.055 .095 -.48 .115 -.5 .115 -.525|-|-|-
cross crate slat-rear-middle H|.055 .075 .205 -.525 .205 -.5 .193 -.48 .193 -.055 .205 -.035 .205 .035 .193 .055 .193 .48 .205 .5 .205 .525 .288 .525 .288 -.525|-|-|-
cross crate slat-rear-top H|.055 .075 .33 -.525 .33 -.5 .35 -.48 .35 -.055 .33 -.035 .33 .035 .35 .055 .35 .48 .33 .5 .33 .525 .445 .525 .445 -.525|-|-|-
cross crate slat-front-low H|.725 .745 0 -.525 0 .525 .115 .525 .115 .5 .095 .48 .095 .055 .115 .035 .115 -.035 .095 -.055 .095 -.48 .115 -.5 .115 -.525|-|-|-
cross crate slat-front-middle H|.725 .745 .205 -.525 .205 -.5 .193 -.48 .193 -.055 .205 -.035 .205 .035 .193 .055 .193 .48 .205 .5 .205 .525 .288 .525 .288 -.525|-|-|-
cross crate slat-front-top H|.725 .745 .33 -.525 .33 -.5 .35 -.48 .35 -.055 .33 -.035 .33 .035 .35 .055 .35 .24 .405 .46 .35 .4 .35 .48 .33 .5 .33 .525 .445 .525 .445 -.525|-|-|-
sail crate slat-right-low H|-.545 -.525 .055 .144 .745 .144 .745 .259 .675 .259 .655 .239 .145 .239 .125 .259 .055 .259|-|-|-
sail crate slat-right-middle H|-.545 -.525 .055 .349 .125 .349 .145 .337 .655 .337 .675 .349 .745 .349 .745 .432 .055 .432|-|-|-
sail crate slat-right-top H|-.545 -.525 .055 .474 .125 .474 .145 .494 .655 .494 .675 .474 .745 .474 .745 .589 .055 .589|-|-|-
sail crate slat-left-low H|.525 .545 .055 .144 .745 .144 .745 .259 .675 .259 .655 .239 .145 .239 .125 .259 .055 .259|-|-|-
sail crate slat-left-middle H|.525 .545 .055 .349 .125 .349 .145 .337 .655 .337 .675 .349 .745 .349 .745 .432 .055 .432|-|-|-
sail crate slat-left-top H|.525 .545 .055 .474 .125 .474 .145 .494 .655 .494 .675 .474 .745 .474 .745 .589 .055 .589|-|-|-
cross crate wall-rear H|-|.055 .08 0 .54 0 -.54 .1 -.54 .1 .5 .193 .5 .193 -.54 .288 -.54 .288 .5 .355 .5 .355 -.54 .445 -.54 .445 .54|.03 .075 0 .57 0 -.525 .09 -.525 .09 .495 .18 .495 .18 -.525 .275 -.525 .275 .495 .35 .495 .35 -.525 .445 -.525 .445 .57|-
cross crate wall-front H|-|.72 .745 0 -.54 0 .54 .1 .54 .1 -.5 .193 -.5 .193 .54 .288 .54 .288 -.5 .355 -.5 .355 .54 .445 .54 .445 -.54|.725 .77 0 -.57 0 .525 .09 .525 .09 -.495 .18 -.495 .18 .525 .275 .525 .275 -.495 .35 -.495 .35 .525 .445 .525 .445 -.57|-
sail crate wall-right H|-|-.545 -.52 .055 .144 .745 .144 .745 .244 .1 .244 .1 .337 .745 .337 .745 .432 .1 .432 .1 .499 .745 .499 .745 .589 .055 .589|-|-
sail crate wall-left H|-|.52 .545 .745 .144 .055 .144 .055 .244 .7 .244 .7 .337 .055 .337 .055 .432 .7 .432 .7 .499 .055 .499 .055 .589 .745 .589|-|-
sail crate wall-right-frame L|-|-|-.57 -.525 .03 .144 .725 .144 .725 .234 .105 .234 .105 .324 .725 .324 .725 .419 .105 .419 .105 .494 .725 .494 .725 .589 .03 .589|-
sail crate wall-left-frame L|-|-|.525 .57 .77 .144 .075 .144 .075 .234 .695 .234 .695 .324 .075 .324 .075 .419 .695 .419 .695 .494 .075 .494 .075 .589 .77 .589|-
slab crate wall-base H|-|-|-|0 .16 .06 -.57 .74 -.57 .77 -.54 .77 .54 .74 .57 .06 .57 .03 .54 .03 -.54
slab crate rim-rear L|-|-|-|.27 .445 .03 .57 .03 -.54 .06 -.57 .695 -.57 .695 -.495 .105 -.495 .105 .57
slab crate rim-front H|-|-|-|.27 .445 .77 -.57 .77 .54 .74 .57 .105 .57 .105 .495 .695 .495 .695 -.57
slab laths laths-rear L@lath-timber|.2 .215 .128 -.52 .328 -.52 .328 .52 .128 .52|-|-|-
slab laths laths-front L@lath-timber|.2 .215 .472 -.52 .672 -.52 .672 .52 .472 .52|-|-|-
slab row-t1-a pack-low-rear D@slate-clean|0 .2 .015 -.5225 .3 -.5225 .3 .5225 .015 .5225|0 .215 .02 -.5225 .3 -.5225 .3 .5225 .02 .5225|0 .215 0 -.5225 .3 -.5225 .3 .5225 0 .5225|-
slab row-t1-a pack-glint-rear V@slate-clean|-|-|-|.15 .27 .005 -.52 .3 -.52 .3 .52 .005 .52
slab row-t1-b pack-low-front D@slate-clean|0 .2 0 -.5225 .285 -.5225 .285 .5225 0 .5225|0 .215 0 -.5225 .28 -.5225 .28 .5225 0 .5225|0 .215 0 -.5225 .3 -.5225 .3 .5225 0 .5225|-
slab row-t1-b pack-glint-front V@slate-clean|-|-|-|.15 .27 0 -.52 .295 -.52 .295 .52 0 .52
slab row-t2-a pack-high-rear D@slate-clean|0 .165 .015 -.5225 .3 -.5225 .3 .5225 .015 .5225|0 .155 .02 -.5225 .3 -.5225 .3 .5225 .02 .5225|0 .14 .02 -.5225 .3 -.5225 .3 .5225 .02 .5225|.055 .185 .005 -.52 .3 -.52 .3 .52 .005 .52
slab row-t2-b pack-high-front D@slate-clean|0 .165 0 -.5225 .285 -.5225 .285 .5225 0 .5225|0 .155 0 -.5225 .28 -.5225 .28 .5225 0 .5225|0 .14 0 -.5225 .28 -.5225 .28 .5225 0 .5225|.055 .185 .006 -.52 .295 -.52 .295 .52 .006 .52
slab row-t2-a crest-rear V@slate-clean|.165 .19 {comb(.3, .27, .015, FINE)}|.155 .185 {comb(.3, .26, .02, MEDIUM)}|.14 .18 {comb(.3, .24, .02, WIDE)}|-
slab row-t2-b crest-front V@slate-clean|.165 .19 {comb(0, .03, .285, FINE)}|.155 .185 {comb(0, .04, .28, MEDIUM)}|.14 .18 {comb(0, .06, .28, WIDE)}|-
cross row-t1-a edges-low-rear V@slate-clean|0 .015 {comb(0, .03, .2, FINE)}|0 .02 {comb(0, .04, .2, MEDIUM)}|-|-
cross row-t1-b edges-low-front V@slate-clean|.285 .3 {comb(0, .03, .2, FINE)}|.28 .3 {comb(0, .04, .2, MEDIUM)}|-|-
cross row-t2-a edges-high-rear V@slate-clean|0 .015 {comb(0, .03, .19, FINE)}|0 .02 {comb(0, .04, .185, MEDIUM)}|-|-
cross row-t2-b edges-high-front V@slate-clean|.285 .3 {comb(0, .03, .19, FINE)}|.28 .3 {comb(0, .04, .185, MEDIUM)}|-|-
facet row-t1-a hole-rear M|-.535 -.5225 .07 .172 .09 .152 .11 .172 .09 .192|-.54 -.5225 .062 .15 .09 .122 .118 .15 .09 .178|-.56 -.5225 .055 .135 .09 .1 .125 .135 .09 .17|-
facet row-t1-b hole-front M|-.535 -.5225 .07 .172 .09 .152 .11 .172 .09 .192|-.54 -.5225 .062 .15 .09 .122 .118 .15 .09 .178|-.56 -.5225 .055 .135 .09 .1 .125 .135 .09 .17|-
slab board-0 plank-0 H@sarking-timber|-.022 0 0 -.505 .015 -.52 .125 -.52 .14 -.505 .14 .505 .125 .52 .015 .52 0 .505|-.03 0 0 -.5 .02 -.52 .12 -.52 .14 -.5 .14 .5 .12 .52 .02 .52 0 .5|-.045 0 0 -.52 .142 -.52 .142 .52 0 .52|-.04 .01 0 -.52 .142 -.52 .142 .52 0 .52
slab board-1 plank-1 D@sarking-timber|-.022 0 0 -.505 .015 -.52 .125 -.52 .14 -.505 .14 .45 .085 .52 .015 .52 0 .505|-.03 0 0 -.5 .02 -.52 .12 -.52 .14 -.5 .14 .44 .075 .52 .02 .52 0 .5|-.045 0 0 -.52 .142 -.52 .142 .44 .07 .52 0 .52|-.04 .01 0 -.52 .142 -.52 .142 .52 0 .52
slab board-2 plank-2 H@sarking-timber|-.022 0 0 -.505 .015 -.52 .125 -.52 .14 -.505 .14 .505 .125 .52 .015 .52 0 .505|-.03 0 0 -.5 .02 -.52 .12 -.52 .14 -.5 .14 .5 .12 .52 .02 .52 0 .5|-.045 0 0 -.52 .142 -.52 .142 .52 0 .52|-.04 .01 0 -.52 .142 -.52 .142 .52 0 .52
slab board-3 plank-3 D@sarking-timber|-.022 0 0 -.505 .015 -.52 .06 -.52 .072 -.44 .084 -.52 .125 -.52 .14 -.505 .14 .505 .125 .52 .015 .52 0 .505|-.03 0 0 -.5 .02 -.52 .05 -.52 .07 -.43 .09 -.52 .12 -.52 .14 -.5 .14 .5 .12 .52 .02 .52 0 .5|-.045 0 0 -.52 .142 -.52 .142 .52 0 .52|-.04 .01 0 -.52 .142 -.52 .142 .52 0 .52
slab board-4 plank-4 H@sarking-timber|-.022 0 0 -.505 .015 -.52 .125 -.52 .14 -.505 .14 .505 .125 .52 .015 .52 0 .505|-.03 0 0 -.5 .02 -.52 .12 -.52 .14 -.5 .14 .5 .12 .52 .02 .52 0 .5|-.045 0 0 -.52 .14 -.52 .14 .52 0 .52|-.04 .01 0 -.52 .14 -.52 .14 .52 0 .52
slab fillet fillet L@sarking-timber|0 .012 0 -.52 .045 -.5 .045 .5 0 .52|0 .014 0 -.52 .045 -.49 .045 .49 0 .52|-|-
slab board-0 cover-0 O|-|-|-|.01 .07 0 -.353 .142 -.353 .142 .254 0 .254
slab board-1 cover-1 V|-|-|-|.01 .07 0 -.254 .142 -.254 .142 .353 0 .353
slab board-2 cover-2 C|-|-|-|.01 .07 0 -.353 .142 -.353 .142 .254 0 .254
slab board-3 cover-3 V|-|-|-|.01 .07 0 -.254 .142 -.254 .142 .353 0 .353
slab board-4 cover-4 O|-|-|-|.01 .07 0 -.353 .14 -.353 .14 .254 0 .254
""" + "\n".join(slates()))
s.finish(
    ["Reclaimed roof slates stand on edge in a slatted crate on a Euro pallet: teal combs behind navy slats, the fifteen slates that go back on a roof stand between the teeth as ribs of light, their middle course cyan.",
     "Gebrauchte Dachschiefer stehen hochkant in einer Lattenkiste auf einer Europalette: petrolfarbene Kämme hinter marineblauen Latten, die fünfzehn Schiefer, die wieder aufs Dach kommen, stehen als Lichtrippen zwischen den Zähnen, ihr mittleres Gebinde in Zyan.",
     "The dense comb of slate edges on top and behind the gaps of three slats per wall, pale corner posts outside, the row of sarking boards through the middle; laid again, a stepped patch in broken bond with chipped corners floating at 30 degrees over bare board ends, the nail holes in magenta.",
     "Der dichte Kamm der Schieferkanten oben und hinter den Fugen der drei Latten je Wand, helle Eckpfosten aussen, die Reihe der Schalbretter durch die Mitte; wieder verlegt eine gestufte Fläche im Verband mit abgeschlagenen Ecken, die unter 30 Grad über nackten Brettenden schwebt, die Nagellöcher in Magenta."],
    [["Every row as a dark pack with a crest and an edge comb of twenty teeth of 23 mm, slits of 28 mm; patch slates 20 mm thick, 10 mm proud of the crest, corners cut 30 to 45 mm; nail holes as diamonds of 36 mm; slats with gussets of 20 mm beside angled corner posts, one split along its lower edge; pallet as three combs, three cross boards and five deck boards.",
      "Jede Reihe als dunkles Paket mit einem First- und einem Kantenkamm aus zwanzig Zähnen von 23 mm, Schlitze 28 mm; Schiefer der Fläche 20 mm dick, 10 mm über dem First, Ecken 30 bis 45 mm abgeschnitten; Nagellöcher als Rauten von 36 mm; Latten mit Zwickeln von 20 mm neben abgewinkelten Eckpfosten, eine an der Unterkante gerissen; Palette als drei Kämme, drei Querbretter und fünf Deckbretter.",
      "Single slates of the stack, lichen, lap lines, slat nails, fork scuffs; the four tier laths are two layers.",
      "Einzelne Schiefer des Stapels, Flechten, Überdeckungslinien, Lattennägel, Gabelschrammen; die vier Lagenlatten sind zwei Schichten."],
     ["Combs of eleven teeth of about 65 mm with slits of 36 mm; patch slates 25 mm thick and 15 mm proud; each wall one comb of three slats whose back hides behind the posts; nail holes of a slate joined to one magenta line; boards 30 mm; pallet as three combs under one plate.",
      "Kämme aus elf Zähnen von rund 65 mm mit Schlitzen von 36 mm; Schiefer der Fläche 25 mm dick und 15 mm vorstehend; jede Wand ein Kamm aus drei Latten, dessen Rücken hinter den Pfosten liegt; Nagellöcher eines Schiefers zu einer Linie in Magenta verbunden; Bretter 30 mm; Palette als drei Kämme unter einer Platte.",
      "Gussets and the split slat, tier laths, cross boards and deck gaps.",
      "Zwickel und gerissene Latte, Lagenlatten, Querbretter und Deckfugen."],
     ["Crate as four wall combs of 45 mm closed as a pinwheel, two gaps each; crests of ten teeth, slits of 44 mm; patch slates 40 mm thick and 20 mm proud, three of them with a lost corner; boards 45 mm; pallet as a deck on three arched runners.",
      "Kiste als vier Wandkämme von 45 mm, im Windrad geschlossen, je zwei Fugen; Firste aus zehn Zähnen, Schlitze 44 mm; Schiefer der Fläche 40 mm dick und 20 mm vorstehend, drei davon mit verlorener Ecke; Bretter 45 mm; Palette als Deck auf drei Bogenkufen.",
      "Posts and cleats, edge combs behind the gaps, tier laths, tilting fillet, bottom boards.",
      "Pfosten und Leisten, Kantenkämme hinter den Fugen, Lagenlatten, Aufschiebling, Bodenbretter."],
     ["Crate as a closed base and an angled rim of 75 mm in two halves with one slot of 110 mm between; two slate packs, teal where the slot shows them; each board 50 mm with a slate strip of 60 mm, the strips shifted by half a slate, the middle one cyan and visible beside the boards from above; pallet one slab with two shallow fork pockets.",
      "Kiste als geschlossener Sockel und abgewinkelter Rand von 75 mm in zwei Hälften mit einem Schlitz von 110 mm dazwischen; zwei Schieferpakete, petrolfarben, wo der Schlitz sie zeigt; jedes Brett 50 mm mit einem Schieferstreifen von 60 mm, die Streifen um einen halben Schiefer versetzt, der mittlere zyanblau und von oben neben den Brettern sichtbar; Palette eine Platte mit zwei flachen Gabeltaschen.",
      "Single slates and combs, slats, nail holes, fillet, laths, the lower packs inside the base.",
      "Einzelne Schiefer und Kämme, Latten, Nagellöcher, Aufschiebling, Lagenlatten, die unteren Pakete im Sockel."]])
fine_lines(s, {50: 0.08, 100: 0.08, 200: 0.06, 500: 0.04}, {50: 0.08, 100: 0.07, 200: 0.06, 500: 0.05})
paint_order(s)
bond(s)
