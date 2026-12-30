"""🎒 Used Highland bagpipes on the dealer's shelf: the bag a pitched navy hull whose flanks slide out when it is blown, three drones in a fan with cyan rings, the magenta cord between them, one bell without its cap.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import re
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import octa, r4
import engine
from fine_lines import fine_lines
from paint_order import paint_order

TONES = dict(D="hull-deep", H="hull", L="hull-lift", V="visor", O="holo", C="cyan", M="magenta")


HULLS = {}


def shells(plant, design):
    """🐚 `hull` (v0 v1 s0 s1 drawn, then u w pairs) is a pitched plate scaled by `s0` and `s1` at its ends and drawn as a slab of the scale `drawn`, `horn` (wall, then u r pairs) an open octagonal shell about its bone, `throat` (u0 u1 r, then u r of the rim) the dark floor of a horn, drawn as the opening its rim leaves."""
    for line in design.strip().splitlines():
        label, *cells = line.split("|")
        kind, bone, name, finish = label.split()
        tone, _, material = finish.partition("@")
        swatch, mat = TONES[tone], material or None
        for sheet, cell in zip(plant.sheets, cells, strict=True):
            if cell.strip() == "-":
                continue
            first, *rest = map(float, cell.split())
            if kind == "hull":
                v1, s0, s1, drawn, *flat = rest
                ring = list(zip(flat[::2], flat[1::2]))
                sheet._solid(bone, name, swatch, mat, "body", {"kind": "extrude", "plane": "zx", "profile": [[w, u] for u, w in ring], "from": first, "to": v1, "taperTo": [s0, s1]})
                twice = [p[0] * q[1] - q[0] * p[1] for p, q in zip(ring, ring[1:] + ring[:1])]
                centre = [sum((p[a] + q[a]) * t for p, q, t in zip(ring, ring[1:] + ring[:1], twice)) / (3 * sum(twice)) for a in (0, 1)]
                HULLS[sheet.scale, name] = [(v, [[centre[a] + (p[a] - centre[a]) * s for a in (0, 1)] for p in ring]) for v, s in ((first, s0), (v1, s1))]
                points = [[r4(centre[a] + (p[a] - centre[a]) * drawn) for a in (0, 1)] for p in ring]
                sheet._shape(bone, name, swatch, "body", sheet._order(bone, [[u, v, w] for u, w in points for v in (first, v1)], 0), {"kind": "poly", "points": points, "closed": True, "solid": {"kind": "extruded", "sweep": "v", "z0": first, "z1": v1}}, "efp" if name.startswith("neck") else "ep")
                continue
            ring = lambda r: [[r4(p), r4(q)] for p, q in octa(0, 0, r)]
            if kind == "throat":
                u1, r, rim, reach = rest
                sheet._solid(bone, name, swatch, mat, "body", {"kind": "extrude", "plane": "yz", "profile": ring(r), "from": first, "to": u1})
                steps = [(r4(rim - 0.001), reach), (rim, reach)]
            else:
                steps = list(zip(rest[::2], rest[1::2]))
                for i, ((u0, r0), (u1, r1)) in enumerate(reversed(list(zip(steps, steps[1:])))):
                    big = max(r0, r1)
                    sheet._solid(bone, f"{name}-{i}" if i else name, swatch, mat, "body", {"kind": "extrude", "plane": "yz", "profile": ring(big), "holes": [ring(big - first)[::-1]], "from": u0, "to": u1, **({} if r0 == r1 else {"taperTo": [r4(r0 / big), r4(r1 / big)]})})
            order = sheet._order(bone, [[u, p, q] for u, r in steps for p in (-r, r) for q in (-r, r)], 0)
            half = [[steps[0][0], 0], *map(list, steps), [steps[-1][0], 0]]
            sheet._shape(bone, name, swatch, "body", order, {"kind": "poly", "points": half, "closed": True, "solid": {"kind": "revolved", "axisBone": bone, "axis": "u", "axisX": 0.0, "axisZ": 0.0, "mirror": True}})


def wedge(sheet, name, bone, swatch, parts, side, end):
    """🛸 The pitched profile of a stack of hulls: a polygon in the plane of the bone kept to the narrow lateral band `side`, and in the front one across the bone kept to the length `end`, so that the slabs hide it wherever the hull is seen flat; the front polygon stands for the whole stack and bears the name of its last hull. The widest outline lies between wedge and slabs as a thin rim."""
    levels = sorted((level for part in parts for level in HULLS[sheet.scale, part]), key=lambda level: level[0])
    reach = lambda a: [[r4(v), r4(min(p[a] for p in ring)), r4(max(p[a] for p in ring))] for v, ring in levels]
    long, across = reach(0), reach(1)
    lateral = sheet.fig.frames[bone]["o"][2]
    order = sheet._order(bone, [[u, v, w] for v, *us in long for u in us for w in side], 0, grow=False)
    length = {"kind": "poly", "points": [[a, v] for v, a, _ in long] + [[b, v] for v, _, b in reversed(long)], "closed": True, "solid": {"kind": "extruded", "sweep": "w", "z0": r4(lateral + side[0]), "z1": r4(lateral + side[1])}}
    width = {"kind": "poly", "points": [[v, a] for v, a, _ in across] + [[v, b] for v, _, b in reversed(across)], "closed": True, "solid": {"kind": "extruded", "sweep": "u", "z0": end[0], "z1": end[1]}}
    sheet._shape(bone, name, swatch, "body", order, length, "ep")
    sheet._shape(bone, parts[-1], swatch, "body", order, width, "f")
    v, widest = max(levels, key=lambda level: max(p[0] for p in level[1]) - min(p[0] for p in level[1]))
    sheet._shape(bone, f"{name}-rim", swatch, "body", order, {"kind": "poly", "points": [[r4(a), r4(b)] for a, b in widest], "closed": True, "solid": {"kind": "extruded", "sweep": "v", "z0": r4(v - 0.002), "z1": r4(v + 0.002)}}, "ep")


def seat(plant, rims, stacks, bands):
    """👄 Ranks what `paint_order` cannot, because no solid or no shared pixel tells it: every throat of `rims` (its views, its possible rims) directly above the rim it is seen through, every wedge of `stacks` directly below the hulls it belongs to, every ring of `bands` directly above the pipe it lies around when it was ranked below it."""
    file = engine.rendition(plant.fig.folder, "futuristic")[1]
    lines, end, view, block = file.read_text(encoding="utf-8").split("\n"), None, "", {}
    rank = re.compile(r'"z": (-?[\d.]+)')

    def settle():
        for throat, (views, names) in rims.items():
            if view in views and throat in block:
                top = max(float(rank.search(lines[block[name]]).group(1)) for name in names if name in block)
                lines[block[throat]] = rank.sub(f'"z": {round(top + 0.01, 2)}', lines[block[throat]], count=1)

        for name, parts in stacks.items():
            if name in block:
                low = min(float(rank.search(lines[block[part]]).group(1)) for part in parts if part in block)
                for part, step in ((name, 0.02), (f"{name}-rim", 0.01)):
                    lines[block[part]] = rank.sub(f'"z": {round(low - step, 2)}', lines[block[part]], count=1)
        for band, pipe in bands.items():
            if band in block and pipe in block:
                own, under = (float(rank.search(lines[block[name]]).group(1)) for name in (band, pipe))
                if own <= under:
                    lines[block[band]] = rank.sub(f'"z": {round(under + 0.01, 2)}', lines[block[band]], count=1)

    for i, line in enumerate(lines):
        if line.startswith('    "volumes"'):
            break
        heading = re.match(r'\s*"(elevation|front|plan)": \[', line)
        if heading:
            view, block = heading.group(1), {}
        shape = re.match(r'\s*\{"id": "([a-z0-9-]+)"', line)
        if shape and view:
            block[shape.group(1)] = i
        if line.startswith("          ]") and view:
            settle()
            view = ""
    file.write_text("\n".join(lines), encoding="utf-8")


s = Plant("used-bagpipes", "blackwood", "imitation-ivory", "🪑️objects")
shells(s, """
hull bag bag-keel H@tartan-cover|-.037 -.012 .86 1 .88 -.31 -.03 -.25 -.103 -.17 -.125 -.02 -.125 .105 -.07 .212 .034 .212 .112 .15 .106 -.02 .125 -.17 .125 -.25 .103 -.31 .03|-.036 0 .82 1 .9 -.31 -.03 -.25 -.103 -.17 -.125 -.02 -.125 .105 -.07 .212 .034 .212 .112 -.02 .125 -.17 .125 -.25 .103 -.31 .03|-.035 0 .8 1 .9 -.31 -.04 -.23 -.125 0 -.125 .205 .03 .205 .108 0 .125 -.23 .125 -.31 .04|-.033 0 .8 1 .9 -.31 -.05 -.22 -.125 0 -.125 .2 .02 .2 .11 0 .125 -.22 .125 -.31 .05
hull bag bag-deck H@tartan-cover|.012 .0365 1 .86 .88 -.31 -.03 -.25 -.103 -.17 -.125 -.02 -.125 .105 -.07 .212 .034 .212 .112 .15 .106 -.02 .125 -.17 .125 -.25 .103 -.31 .03|0 .036 1 .82 .9 -.31 -.03 -.25 -.103 -.17 -.125 -.02 -.125 .105 -.07 .212 .034 .212 .112 -.02 .125 -.17 .125 -.25 .103 -.31 .03|0 .035 1 .8 .9 -.31 -.04 -.23 -.125 0 -.125 .205 .03 .205 .108 0 .125 -.23 .125 -.31 .04|0 .033 1 .8 .9 -.31 -.05 -.22 -.125 0 -.125 .2 .02 .2 .11 0 .125 -.22 .125 -.31 .05
hull cheek-outer flank-outer-low H@tartan-cover|-.024 .004 1 .86 .86 -.285 -.03 -.235 -.092 -.16 -.11 -.02 -.11 .09 -.065 .165 .01 .16 .085 .06 .1 -.02 .108 -.16 .108 -.235 .09 -.285 .028|-.024 .008 1 .85 .85 -.285 -.03 -.235 -.092 -.16 -.11 -.02 -.11 .09 -.065 .165 .01 .16 .085 -.02 .108 -.16 .108 -.235 .09 -.285 .028|-|-
hull cheek-outer flank-outer H@tartan-cover|.004 .0375 .86 .68 .68 -.285 -.03 -.235 -.092 -.16 -.11 -.02 -.11 .09 -.065 .165 .01 .16 .085 .06 .1 -.02 .108 -.16 .108 -.235 .09 -.285 .028|.008 .037 .85 .68 .68 -.285 -.03 -.235 -.092 -.16 -.11 -.02 -.11 .09 -.065 .165 .01 .16 .085 -.02 .108 -.16 .108 -.235 .09 -.285 .028|-.024 .036 1 .66 .74 -.28 -.035 -.21 -.11 0 -.11 .15 .01 .15 .09 0 .108 -.21 .108 -.28 .035|-.024 .034 1 .68 .76 -.27 -.04 -.2 -.11 0 -.11 .14 0 .14 .09 0 .108 -.2 .108 -.27 .04
hull cheek-inner flank-inner-low D@tartan-cover|-.004 .024 .86 1 .86 -.285 -.03 -.235 -.092 -.16 -.11 -.02 -.11 .09 -.065 .165 .01 .16 .085 .06 .1 -.02 .108 -.16 .108 -.235 .09 -.285 .028|-.008 .024 .85 1 .85 -.285 -.03 -.235 -.092 -.16 -.11 -.02 -.11 .09 -.065 .165 .01 .16 .085 -.02 .108 -.16 .108 -.235 .09 -.285 .028|-|-
hull cheek-inner flank-inner D@tartan-cover|-.04 -.004 .68 .86 .68 -.285 -.03 -.235 -.092 -.16 -.11 -.02 -.11 .09 -.065 .165 .01 .16 .085 .06 .1 -.02 .108 -.16 .108 -.235 .09 -.285 .028|-.04 -.008 .68 .85 .68 -.285 -.03 -.235 -.092 -.16 -.11 -.02 -.11 .09 -.065 .165 .01 .16 .085 -.02 .108 -.16 .108 -.235 .09 -.285 .028|-.04 .024 .66 1 .74 -.28 -.035 -.21 -.11 0 -.11 .15 .01 .15 .09 0 .108 -.21 .108 -.28 .035|-.04 .024 .68 1 .76 -.27 -.04 -.2 -.11 0 -.11 .14 0 .14 .09 0 .108 -.2 .108 -.27 .04
hull bag neck-keel L@tartan-cover|-.034 0 .82 1 .94 .143 .078 .187 .02 .234 .058 .272 .106 .283 .135 .216 .161 .207 .137 .186 .112|-|-|-
hull bag neck-deck L@tartan-cover|0 .034 1 .82 .94 .143 .078 .187 .02 .234 .058 .272 .106 .283 .135 .216 .161 .207 .137 .186 .112|-|-|-
horn chanter chanter-bell L|.006 .37 .0145 .395 .019 .412 .025|.007 .36 .0155 .405 .026|.009 .34 .018 .4 .03|-
horn chanter chanter-sole C|.015 .412 .03 .42 .03|.014 .405 .03 .42 .03|.012 .4 .03 .42 .03|-
horn drones-top drones-bell L|.006 .165 .0145 .195 .0225 .222 .0275|.007 .16 .0155 .213 .0275|-|-
horn drones-top drones-cap C|.009 .222 .0295 .232 .0295|.0095 .213 .03 .232 .03|-|-
horn tenor-outer-top tenor-bell L|.006 .165 .0145 .195 .0225 .222 .0275|.007 .16 .0155 .222 .0275|-|-
horn bass-top bass-bell L|.006 .215 .0155 .25 .0235 .29 .029|.007 .21 .0165 .281 .029|-|-
horn bass-top bass-cap C|.01 .29 .03 .3 .03|.0105 .281 .03 .3 .03|-|-
horn drones drones-bell L|-|-|.009 .44 .018 .5 .029|-
horn drones drones-cap C|-|-|.01 .5 .03 .53 .03|-
horn tenor-outer tenor-bell L|-|-|.009 .44 .018 .517 .029|-
horn bass bass-bell L|-|-|.009 .79 .018 .865 .029|-
horn bass bass-cap C|-|-|.01 .865 .03 .895 .03|-
throat chanter chanter-throat D|.392 .397 .0125 .42 .015|.382 .388 .014 .42 .016|.37 .38 .015 .42 .018|-
throat drones-top drones-throat D|.188 .194 .015 .232 .0205|.184 .19 .014 .232 .0205|-|-
throat tenor-outer-top tenor-throat D|.188 .194 .015 .222 .0215|.184 .19 .014 .222 .0205|-|-
throat bass-top bass-throat D|.24 .248 .0155 .3 .02|.238 .246 .0145 .3 .0195|-|-
throat drones drones-throat D|-|-|.475 .485 .0165 .53 .02|-
throat tenor-outer tenor-throat D|-|-|.475 .485 .0165 .517 .02|-
throat bass bass-throat D|-|-|.83 .84 .0165 .895 .02|-
""")
s.cut("""
slab bag bag-girdle D@tartan-cover|-.012 .012 -.31 -.03 -.25 -.103 -.17 -.125 -.02 -.125 .105 -.07 .212 .034 .212 .112 .15 .106 -.02 .125 -.17 .125 -.25 .103 -.31 .03|-|-|-
slab cheek-outer cover-panel V@tartan-cover|.0375 .0388 -.212 -.015 -.178 -.056 -.128 -.068 -.036 -.068 .035 -.039 .085 .01 .082 .056 .016 .067 -.036 .072 -.128 .072 -.178 .06 -.212 .024|.037 .0385 -.212 -.015 -.178 -.056 -.128 -.068 -.036 -.068 .035 -.039 .085 .01 .082 .056 -.036 .072 -.128 .072 -.178 .06 -.212 .024|.036 .038 -.205 -.02 -.16 -.066 -.02 -.066 .078 .01 .078 .06 -.02 .072 -.16 .072 -.205 .024|.034 .04 -.205 -.03 -.155 -.07 -.02 -.07 .07 .005 .07 .065 -.02 .075 -.155 .075 -.205 .035
slab cheek-outer worn-patch O@tartan-worn|.0388 .04 -.18 -.012 -.15 -.044 -.055 -.05 -.018 -.012 -.03 .03 -.065 .042 -.145 .038|.0385 .04 -.18 -.012 -.15 -.046 -.05 -.05 -.01 -.012 -.03 .034 -.065 .046 -.145 .042|.038 .04 -.18 -.015 -.15 -.05 -.04 -.05 0 -.015 -.02 .035 -.06 .05 -.15 .045|-
slab cheek-outer sett L@tartan-cover|.0388 .0395 -.17 .052 .012 .052 .012 -.044 .022 -.044 .022 .052 .042 .052 .042 -.022 .052 -.022 .052 .062 -.17 .062|-|-|-
slab bag neck L@tartan-cover|-|-.034 .034 .143 .078 .187 .02 .234 .058 .283 .135 .216 .161 .186 .112|-.034 .034 .13 .08 .18 .005 .234 .058 .29 .16 .235 .185 .186 .112|-.038 .038 .13 .09 .17 -.01 .236 .058 .297 .16 .23 .188 .18 .115
slab bag neck-collar O@leather|-.031 .031 .2148 .1425 .2772 .1175 .2925 .161 .2345 .184|-.031 .031 .2148 .1425 .2772 .1175 .2925 .161 .2345 .184|-|-
slab bag fringe-tail V@tartan-cover|-.04 -.034 -.24 .07 -.24 .16 -.22 .14 -.2 .162 -.18 .14 -.16 .162 -.14 .14 -.12 .162 -.112 .105 -.106 .07|-.04 -.032 -.24 .07 -.24 .16 -.21 .136 -.18 .162 -.15 .136 -.12 .162 -.112 .07|-|-
slab bag fringe-neck V@tartan-cover|-.04 -.034 -.066 .07 -.062 .135 -.045 .162 -.025 .14 -.005 .162 .015 .14 .035 .162 .06 .14 .06 .07|-.04 -.032 -.064 .07 -.062 .136 -.03 .162 0 .136 .03 .162 .06 .136 .06 .07|-|-
slab bag fringe V@tartan-cover|-|-|-.04 -.03 -.24 .07 -.24 .158 .06 .158 .06 .07|-
turn chanter chanter-stock D|1 -.06 .0175 .03 .0175|1 -.06 .0175 .03 .0175 .047 .021|-|-
turn chanter chanter-collar O@nickel-silver|1 .03 .0205 .047 .0205|-|-|-
turn chanter chanter-bulb L|1 .047 .0145 .058 .0175 .072 .0175 .09 .0115|-|-|-
turn chanter chanter-body H|1 .09 .0115 .37 .0145|1 .047 .017 .075 .0185 .095 .0135 .36 .0155|1 -.05 .0195 .34 .018|-
facet chanter hole-1 C|-.005 .005 .123 .0105 .123 .0155 .126 .0175 .13 .0175 .133 .0155 .133 .0105|-|-|-
facet chanter hole-2 C|-.005 .005 .153 .0105 .153 .0155 .156 .0175 .16 .0175 .163 .0155 .163 .0105|-|-|-
facet chanter hole-3 C|-.005 .005 .183 .0105 .183 .0155 .186 .0175 .19 .0175 .193 .0155 .193 .0105|-|-|-
facet chanter hole-4 C|-.005 .005 .213 .0105 .213 .0155 .216 .0175 .22 .0175 .223 .0155 .223 .0105|-|-|-
facet chanter hole-5 C|-.005 .005 .243 .0105 .243 .0155 .246 .0175 .25 .0175 .253 .0155 .253 .0105|-|-|-
facet chanter hole-6 C|-.005 .005 .273 .0105 .273 .0155 .276 .0175 .28 .0175 .283 .0155 .283 .0105|-|-|-
facet chanter hole-7 C|-.005 .005 .303 .0105 .303 .0155 .306 .0175 .31 .0175 .313 .0155 .313 .0105|-|-|-
turn chanter worn-ring-1 O@blackwood|1 .138 .0133 .148 .0133|-|-|-
turn chanter worn-ring-2 O@blackwood|1 .168 .0136 .178 .0136|-|-|-
turn chanter worn-ring-3 O@blackwood|1 .198 .0139 .208 .0139|-|-|-
turn chanter worn-ring-4 O@blackwood|1 .228 .0143 .238 .0143|-|-|-
turn chanter worn-ring-5 O@blackwood|1 .258 .0146 .268 .0146|-|-|-
turn chanter worn-ring-6 O@blackwood|1 .288 .0149 .298 .0149|-|-|-
facet chanter hole-rail C|-|-.0075 .0075 .115 .012 .115 .017 .128 .021 .21 .021 .222 .017 .232 .017 .244 .021 .318 .021 .33 .017 .33 .012|-.015 .015 .1 .012 .1 .024 .115 .029 .295 .029 .31 .024 .31 .012|-
cross chanter chanter-rod D|-|-|-|-.015 .36 -.03 -.0155 -.0145 -.031 .029 -.031 .0445 -.0155 .0445 .0155 .029 .031 -.0145 .031 -.03 .0155
cross chanter chanter-sole C|-|-|-|.36 .42 -.03 -.0166 -.0066 -.04 .0236 -.04 .047 -.0166 .047 .0166 .0236 .04 -.0066 .04 -.03 .0166
turn blowpipe blowpipe-stock D|1 0 .0165 .09 .0165|1 0 .0165 .09 .0165 .105 .02|1 0 .0185 .39 .0066|-
turn blowpipe blowpipe-collar O@nickel-silver|1 .09 .019 .107 .019|-|-|-
turn blowpipe blowpipe-mount C|1 .107 .0195 .117 .0225 .13 .0185|1 .105 .021 .115 .0235 .132 .019|1 .095 .0225 .13 .0225|-
turn blowpipe blowpipe-tube H|1 .13 .012 .322 .0112|1 .132 .0135 .335 .0115|-|-
turn blowpipe blowpipe-tape V@plastic-black|1 .165 .0145 .205 .0145|1 .165 .0162 .21 .0158|-|-
turn blowpipe blowpipe-tip O@nickel-silver|1 .322 .0122 .335 .0114|-|-|-
turn blowpipe mouthpiece L@plastic-black|1 .335 .0095 .375 .008 .39 .0062|1 .335 .0105 .39 .0062|-|-
facet blowpipe blowpipe-rod D|-|-|-|-.034 .034 0 -.03 .02 -.034 .39 .004 .39 .058 .37 .068 0 .038
turn drones drones-stock D|1 -.03 .0165 .09 .0165|1 -.03 .0165 .09 .0165 .105 .02|-|-
turn drones drones-collar O@nickel-silver|1 .09 .0195 .107 .0195|-|-|-
turn drones drones-mount C|1 .107 .0195 .118 .0235 .13 .019|1 .105 .021 .115 .0245 .132 .02|1 .1 .0265 .135 .0265|-
turn drones drones-joint H|1 .13 .013 .262 .013|1 .132 .0145 .272 .0145|1 -.03 .0185 .44 .017|-
turn drones drones-ferrule O@nickel-silver|1 .262 .015 .275 .015|-|-|-
turn drones drones-pin L|1 .275 .0095 .296 .0095|1 .272 .0105 .296 .0105|-|-
turn drones-top drones-top-ferrule O@nickel-silver|1 0 .0165 .014 .0165|-|-|-
turn drones-top drones-top-mount C|1 .014 .0195 .025 .0235 .037 .019|1 0 .0195 .012 .0245 .034 .0205|-|-
turn drones-top drones-wrap M@cord-wool|1 .039 .021 .053 .021|-|-|-
turn drones-top drones-top-joint H|1 .037 .0135 .165 .0145|1 .034 .0145 .16 .0155|-|-
turn drones drones-mount-top C|-|-|1 .3 .0265 .335 .0265|-
cross drones drones-rod L|-|-|-|-.015 .45 -.029 -.0155 -.0135 -.031 .029 -.031 .0445 -.0155 .0445 .0155 .029 .031 -.0135 .031 -.029 .0155
cross drones drones-light C|-|-|-|.45 .527 -.03 -.0166 -.0066 -.04 .0236 -.04 .047 -.0166 .047 .0166 .0236 .04 -.0066 .04 -.03 .0166
slab drones cord M@cord-wool|-.005 .005 .3315 .1123 .335 0 .3624 -.1232 .3724 -.1232 .345 0 .3415 .1123|-.0075 .0075 .328 .1123 .332 0 .3594 -.1232 .3754 -.1232 .348 0 .344 .1123|-.0125 .0125 .345 .1123 .345 0 .3724 -.1232 .3974 -.1232 .37 0 .37 .1123|-
turn tenor-outer tenor-stock D|1 -.03 .0165 .09 .0165|1 -.03 .0165 .09 .0165 .105 .02|-|-
turn tenor-outer tenor-collar O@nickel-silver|1 .09 .0195 .107 .0195|-|-|-
turn tenor-outer tenor-mount C|1 .107 .0195 .118 .0235 .13 .019|1 .105 .021 .115 .0245 .132 .02|1 .1 .0265 .135 .0265|-
turn tenor-outer tenor-joint H|1 .13 .013 .262 .013|1 .132 .0145 .272 .0145|1 -.03 .0185 .44 .017|-
turn tenor-outer tenor-ferrule O@nickel-silver|1 .262 .015 .275 .015|-|-|-
turn tenor-outer tenor-pin L|1 .275 .0095 .296 .0095|1 .272 .0105 .296 .0105|-|-
turn tenor-outer-top tenor-top-ferrule O@nickel-silver|1 0 .0165 .014 .0165|-|-|-
turn tenor-outer-top tenor-top-mount C|1 .014 .0195 .025 .0235 .037 .019|1 0 .0195 .012 .0245 .034 .0205|-|-
turn tenor-outer-top tenor-wrap M@cord-wool|1 .039 .021 .053 .021|-|-|-
turn tenor-outer-top tenor-top-joint H|1 .037 .0135 .165 .0145|1 .034 .0145 .16 .0155|-|-
turn tenor-outer tenor-mount-top C|-|-|1 .3 .0265 .335 .0265|-
cross tenor-outer tenor-rod H|-|-|-|-.015 .517 -.03 -.0155 -.0145 -.0365 .029 -.0365 .045 -.0155 .045 .0155 .029 .0365 -.0145 .0365 -.03 .0155
turn bass bass-stock D|1 -.03 .0165 .1 .0165|1 -.03 .0165 .1 .0165 .115 .02|-|-
turn bass bass-collar O@nickel-silver|1 .1 .0195 .117 .0195|-|-|-
turn bass bass-mount C|1 .117 .0205 .128 .0245 .14 .02|1 .115 .022 .125 .0255 .142 .021|1 .11 .0275 .145 .0275|-
turn bass bass-joint H|1 .14 .0135 .292 .0135|1 .142 .015 .302 .015|1 -.03 .0185 .79 .017|-
turn bass bass-ferrule O@nickel-silver|1 .292 .0155 .305 .0155|-|-|-
turn bass bass-pin L|1 .305 .0095 .326 .0095|1 .302 .0105 .326 .0105|-|-
turn bass bass-mount-mid C|-|-|1 .33 .0275 .365 .0275|-
turn bass bass-mount-top C|-|-|1 .595 .0275 .63 .0275|-
cross bass bass-rod H|-|-|-|-.015 .8 -.03 -.0155 -.0145 -.0365 .029 -.0365 .045 -.0155 .045 .0155 .029 .0365 -.0145 .0365 -.03 .0155
cross bass bass-light C|-|-|-|.8 .895 -.03 -.0166 -.0066 -.04 .0236 -.04 .047 -.0166 .047 .0166 .0236 .04 -.0066 .04 -.03 .0166
turn bass-mid bass-mid-ferrule O@nickel-silver|1 0 .017 .014 .017|-|-|-
turn bass-mid bass-mid-mount C|1 .014 .0205 .025 .0245 .037 .02|1 0 .0205 .012 .0255 .034 .0215|-|-
turn bass-mid bass-wrap M@cord-wool|1 .041 .0215 .055 .0215|-|-|-
turn bass-mid bass-mid-joint H|1 .037 .014 .232 .014|1 .034 .0155 .242 .0155|-|-
turn bass-mid bass-mid-tip O@nickel-silver|1 .232 .0155 .245 .0155|-|-|-
turn bass-mid bass-mid-pin L|1 .245 .0095 .271 .0095|1 .242 .0105 .271 .0105|-|-
turn bass-top bass-top-ferrule O@nickel-silver|1 0 .017 .014 .017|-|-|-
turn bass-top bass-top-mount C|1 .014 .0205 .025 .0245 .037 .02|1 0 .0205 .012 .0255 .034 .0215|-|-
turn bass-top bass-top-joint H|1 .037 .014 .215 .0155|1 .034 .0155 .21 .0165|-|-
turn tassel-a tassel-a-cord M@cord-wool|1 0 .005 .195 .005|1 0 .0065 .2 .0065|-|-
turn tassel-a tassel-a-skirt M@cord-wool|1 .195 .006 .208 .0115 .3 .0125|1 .2 .0125 .3 .0125|-|-
turn tassel-b tassel-b-cord M@cord-wool|1 0 .005 .175 .005|1 0 .0065 .18 .0065|-|-
turn tassel-b tassel-b-skirt M@cord-wool|1 .175 .006 .188 .0115 .27 .0125|1 .18 .0125 .27 .0125|-|-
""")
for sheet in s.sheets:
    core = ["bag-keel", "bag-deck"]
    outer, inner = [[n for n in (f"{flank}-low", flank) if (sheet.scale, n) in HULLS] for flank in ("flank-outer", "flank-inner")]
    wedge(sheet, "bag-wedge", "bag", "hull", core, (.034, .046), (-.17, -.02))
    wedge(sheet, "flank-outer-wedge", "cheek-outer", "hull", outer, (.012, .026), (-.15, -.03))
    wedge(sheet, "flank-inner-wedge", "cheek-inner", "hull-deep", inner, (.012, .026), (-.15, -.03))
s.finish(
    ["The bagpipes lie on the shelf like a docked craft: a pitched navy hull with a visor panel, three drones in a fan with cyan rings, one magenta cord between them; when the bag is blown its two flanks slide out of the hull.",
     "Der Dudelsack liegt wie ein angedocktes Schiff im Regal: ein geneigter marineblauer Rumpf mit Visierfeld, drei Bordune im Fächer mit zyanblauen Ringen, dazwischen eine Kordel in Magenta; wird der Sack geblasen, gleiten seine zwei Flanken aus dem Rumpf.",
     "Hull 0.52 by 0.25 m and 80 mm high, 0.19 m thick when blown; bass drone 0.90 m and tenors 0.53 m from the root of the stock, 65 mm apart and 8 and 9 degrees off; pipes 26 mm, rings 47 mm, bells 55 to 60 mm.",
     "Rumpf 0,52 mal 0,25 m und 80 mm hoch, geblasen 0,19 m dick; Bassbordun 0,90 m und Tenöre 0,53 m ab der Wurzel des Stocks, 65 mm auseinander und um 8 und 9 Grad gespreizt; Rohre 26 mm, Ringe 47 mm, Becher 55 bis 60 mm."],
    [["Bag as keel, girdle and deck with one sliding flank a side, tartan as one comb-shaped plate, threadbare patch in holo, fringe as chevron teeth with its torn gap; pipes as octagonal turnings with holo ferrules and faceted cyan mounts, open bells with a dark throat, seven finger holes each a cyan stud of its own with a worn holo ring between every two, tape in visor blue; the outer tenor ends in bare wood without the cyan cap.",
      "Sack als Kiel, Gürtel und Deck mit je einer gleitenden Flanke, Tartan als eine kammförmige Platte, abgewetzte Stelle in Holo, Fransen als Winkelzähne mit ihrer ausgerissenen Lücke; Rohre als achteckige Drehformen mit Holo-Zwingen und facettierten zyanblauen Ringen, offene Becher mit dunkler Kehle, sieben Grifflöcher je ein eigener zyanblauer Knopf mit einem blanken Holo-Ring zwischen je zweien, Klebeband in Visierblau; der äussere Tenor endet in blossem Holz ohne die zyanblaue Kappe.",
      "Combed rings of the wood, thumb hole, knots of the tassels, the fine lines of the tartan.",
      "Kammrillen im Holz, Daumenloch, Knoten der Quasten, die feinen Linien des Tartans."],
     ["Bag as two pitched halves, neck as one elbow, stock and collar one turning, mounts 49 mm wide, fringe with fewer and broader teeth, finger rail in two groups, tassels as one stem and one weight.",
      "Sack als zwei geneigte Hälften, Hals als ein Knie, Stock und Zwinge als eine Drehform, Ringe 49 mm breit, Fransen mit weniger und breiteren Zähnen, Griffschiene in zwei Gruppen, Quasten als ein Stiel und ein Gewicht.",
      "Tartan plate, girdle, holo ferrules, cord wraps, separate bulb of the chanter.",
      "Tartanplatte, Gürtel, Holo-Zwingen, Kordelwicklungen, eigene Birne der Spielpfeife."],
     ["Every pipe one shaft of 36 mm with cyan rings of 53 mm, bells open, the cord a band of 25 mm, finger holes one cyan ridge, blowpipe a single tapering spike, fringe one skirt.",
      "Jedes Rohr ein Schaft von 36 mm mit zyanblauen Ringen von 53 mm, Becher offen, die Kordel ein Band von 25 mm, Grifflöcher ein zyanblauer Grat, Anblasrohr ein einziger spitzer Dorn, Fransen ein Saum.",
      "Tassels, tape, collar of the neck, torn gap of the fringe, tuning pins.",
      "Quasten, Klebeband, Kragen am Hals, ausgerissene Lücke der Fransen, Stimmzapfen."],
     ["A faceted hull with visor panel and moving flanks, five chamfered rods of 75 mm; middle tenor, bass and chanter end in a cyan block, the outer tenor stays dark because its cap is lost.",
      "Ein facettierter Rumpf mit Visierfeld und beweglichen Flanken, fünf gefaste Stäbe von 75 mm; mittlerer Tenor, Bass und Spielpfeife enden in einem zyanblauen Block, der äussere Tenor bleibt dunkel, weil seine Kappe fehlt.",
      "Rings along the pipes, cord, tassels, fringe, worn patch, openings of the bells.",
      "Ringe an den Rohren, Kordel, Quasten, Fransen, abgewetzte Stelle, Öffnungen der Becher."]])
fine_lines(s, {50: 0.05, 100: 0.045, 200: 0.035, 500: 0.03}, {50: 0.05, 100: 0.04, 200: 0.035, 500: 0.03})
paint_order(s)
seat(s, {"drones-throat": (("elevation", "front", "plan"), ("drones-cap", "drones-bell")), "tenor-throat": (("elevation", "front", "plan"), ("tenor-bell",)), "bass-throat": (("elevation", "front", "plan"), ("bass-cap", "bass-bell")), "chanter-throat": (("front",), ("chanter-sole", "chanter-bell"))}, {"bag-wedge": ("bag-keel", "bag-girdle", "bag-deck"), "flank-outer-wedge": ("flank-outer-low", "flank-outer"), "flank-inner-wedge": ("flank-inner-low", "flank-inner")}, {f"worn-ring-{n}": "chanter-body" for n in range(1, 7)})
