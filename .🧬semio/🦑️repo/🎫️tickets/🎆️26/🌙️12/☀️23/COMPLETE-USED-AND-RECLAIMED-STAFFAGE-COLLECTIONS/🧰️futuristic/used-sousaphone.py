"""🐘 A sousaphone lies on the floor of the band room: an octagonal helix of plates that thickens over one and a half turns, the hollow bell beside it as the one big cyan light with the worn rim as magenta ring and the tarnished throat as its dark eye.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import re
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import octa, r4
from fine_lines import fine_lines
from paint_order import paint_order
import engine

TONES = dict(D="hull-deep", H="hull", L="hull-lift", V="visor", O="holo", C="cyan", M="magenta")


def brass(plant, design):
    """🎷 Hollow octagonal tubes: `shell` (wall, then u r pairs) about the axis of its bone, `bell` the same drawn as a funnel one looks into, `stub` (wall u w r v0 v1) a socket along the normal of its bone."""
    for line in design.strip().splitlines():
        label, *cells = line.split("|")
        kind, bone, name, finish = label.split()
        tone, _, material = finish.partition("@")
        for sheet, cell in zip(plant.sheets, cells, strict=True):
            if cell.strip() == "-":
                continue
            values = list(map(float, cell.split()))
            swatch, mat = TONES[tone], material or None
            if kind == "stub":
                wall, cu, cw, r, v0, v1 = values
                ring = lambda q: [[r4(b), r4(a)] for a, b in octa(cu, cw, q)]
                sheet._solid(bone, name, swatch, mat, "body", {"kind": "extrude", "plane": "zx", "profile": ring(r), "holes": [ring(r - wall)[::-1]], "from": v0, "to": v1})
                order = sheet._order(bone, [[a, v, b] for a, b in octa(cu, cw, r) for v in (v0, v1)], 0)
                sheet._shape(bone, name, swatch, "body", order, {"kind": "poly", "points": [[r4(a), r4(b)] for a, b in octa(cu, cw, r)], "closed": True, "solid": {"kind": "extruded", "sweep": "v", "z0": r4(v0), "z1": r4(v1)}})
                continue
            wall, *pairs = values
            steps = list(zip(pairs[::2], pairs[1::2]))
            for i, ((u0, r0), (u1, r1)) in enumerate(zip(steps, steps[1:])):
                ring = lambda r: [[r4(a), r4(b)] for a, b in octa(0, 0, r)]
                sheet._solid(bone, f"{name}-{i}" if i else name, swatch, mat, "body", {"kind": "extrude", "plane": "yz", "profile": ring(r1), "holes": [ring(r1 - wall)[::-1]], "from": u0, "to": u1, **({} if abs(r0 - r1) < 1e-9 else {"taperTo": [r4(r0 / r1), 1]})})
            order = sheet._order(bone, [[u, a, b] for u, r in steps for a, b in octa(0, 0, r)], 0)
            half = [[steps[0][0], 0]] + [[u, r] for u, r in steps]
            if kind == "bell":
                inner = [[u, r - wall * (r / steps[1][1] if i == 0 else 1)] for i, (u, r) in enumerate(steps)]
                inner[0][0] += 0.0005
                half += inner[::-1] + [[inner[0][0], 0]]
            else:
                half += [[steps[-1][0], 0]]
            sheet._shape(bone, name, swatch, "body", order, {"kind": "poly", "points": [[r4(u), r4(r)] for u, r in half], "closed": True, "solid": {"kind": "revolved", "axisBone": bone, "axis": "u", "axisX": 0.0, "axisZ": 0.0, "mirror": True}})


def mouth_on(plant, rings):
    """🎯 The front view looks into the bell, where every ring of a funnel is drawn as a full disc: paints `rings` last and from the widest to the narrowest, so the rim, the worn band, the flare and the dark throat stand inside each other."""
    file = engine.rendition(plant.fig.folder, "futuristic")[1]
    drawings, volumes = file.read_text(encoding="utf-8").split('    "volumes": {', 1)
    head, *views = drawings.split('"front": [')
    for i, view in enumerate(views):
        block, rest = view.split('"plan": [', 1)
        top = max(float(z) for z in re.findall(r'"z": ([\d.]+)', block))
        for rank, ring in enumerate(rings, 1):
            block = re.sub(rf'("id": "{ring}",.*?"z": )[\d.]+', rf"\g<1>{round(top + 0.05 * rank, 2)}", block)
        views[i] = block + '"plan": [' + rest
    file.write_text('"front": ['.join([head, *views]) + '    "volumes": {' + volumes, encoding="utf-8")


s = Plant("used-sousaphone", "nickel-plate", "brass-lacquer", "🪑️objects")
s.cut("""
cross body seg-00 L@brass-lacquer|.3471 .3729 .1251 0 .1196 -.1438 .1499 -.1438 .1509 0|-|-|-
slab body seg-01 L@brass-lacquer|.1196 .149 .3471 -.1438 .3729 -.1438 .3729 -.1545 .1583 -.3821 .14 -.3821 .14 -.3379|-|-|-
facet body seg-02 L@brass-lacquer|-.3821 -.3379 .14 .1085 -.14 .0974 -.14 .1461 .14 .148|-|-|-
slab body seg-03 L@brass-lacquer|.0974 .1452 -.14 -.3379 -.14 -.3821 -.1583 -.3821 -.3913 -.1621 -.3913 -.1362 -.3287 -.1362|-|-|-
cross body seg-04 O|-.3913 -.3287 .0863 -.1362 .0727 .1362 .1398 .1362 .1442 -.1362|-|-|-
slab body seg-05 O|.0727 .1364 -.3287 .1362 -.3913 .1362 -.3913 .1621 -.1659 .4005 -.1323 .4005 -.1323 .3195|-|-|-
facet body seg-06 O|.3195 .4005 -.1323 .0566 .1323 .0405 .1323 .126 -.1323 .1329|-|-|-
slab body seg-07 O|.0405 .1226 .1323 .3195 .1323 .4005 .1659 .4005 .4097 .1697 .4097 .1285 .3103 .1285|-|-|-
cross body seg-08 O|.3103 .4097 .03 .1285 .0058 -.1285 .1097 -.1285 .1191 .1285|-|-|-
slab body seg-09 O|.0058 .1038 .3103 -.1285 .4097 -.1285 .4097 -.1697 .3242 -.2598 .2964 -.2601 .2492 -.31 .2495 -.3387 .1735 -.4189 .1247 -.4189 .1247 -.3011|-|-|-
facet body seg-10 O|-.4189 -.3011 .1247 -.0153 -.1247 -.0364 -.1247 .0859 .1247 .0978|-|-|-
slab body seg-11 O|-.0364 .08 -.1247 -.3011 -.1247 -.4189 -.1735 -.4189 -.4281 -.1773 -.4281 -.1209 -.2919 -.1209|-|-|-
cross body seg-12 O|-.4281 -.2919 -.0575 -.1209 -.0681 0 .0681 0 .074 -.1209|-|-|-
slab body turn-small-a L@brass-lacquer|-|.1251 .1509 .3729 0 .3752 -.1554 .1573 -.3798 0 -.3821 0 -.3379 .1409 -.3402 .3448 -.1428 .3471 0|.114 .16 .385 0 .385 -.1595 .1595 -.385 -.1595 -.385 -.389 -.1611 -.3913 0 -.3287 0 -.331 -.1371 -.1388 -.335 .1388 -.335 .335 -.1388 .335 0|-
slab body turn-small-b L@brass-lacquer|-|.1029 .1471 0 -.3821 -.1592 -.3844 -.389 -.1611 -.3913 0 -.3287 0 -.331 -.1371 -.139 -.3356 0 -.3379|-|-
slab body turn-middle-a O|-|.0807 .1433 -.3913 0 -.3936 .163 -.1649 .3982 0 .4005 0 .3195 -.1333 .3218 -.3264 .1352 -.3287 0|.05 .14 -.3913 0 -.3936 .163 -.1649 .3982 .1668 .4028 .4074 .1687 .4097 0 .3103 0 .3126 .1295 .1314 .3172 -.1333 .3218 -.3264 .1352 -.3287 0|-
slab body turn-middle-b O|-|.0485 .1295 0 .4005 .1668 .4028 .4074 .1687 .4097 0 .3103 0 .3126 .1295 .1314 .3172 0 .3195|-|-
slab body turn-large-a O|-|.0163 .1157 .4097 0 .412 -.1706 .3323 -.2524 .2903 -.2527 .2424 -.3019 .2426 -.3446 .1726 -.4166 0 -.4189 0 -.3011 .1257 -.3034 .308 -.1276 .3103 0|.0163 .112 .4097 0 .412 -.1706 .3393 -.2453 .2832 -.2456 .2353 -.2948 .2356 -.3518 .1726 -.4166 0 -.4189 0 -.3011 .1257 -.3034 .308 -.1276 .3103 0|-
slab body turn-large-b O|-|-.0259 .0919 0 -.4189 -.1745 -.4212 -.4258 -.1764 -.4281 0 -.2919 0 -.2942 -.1219 -.1238 -.2988 0 -.3011|-.0259 .0919 0 -.4189 -.1745 -.4212 -.4258 -.1764 -.4281 0 -.2919 0 -.2942 -.1219 -.1238 -.2988 0 -.3011|-
slab body coil-front O|-|-|-|.04 .15 0 -.4225 .175 -.4225 .4225 -.175 .4225 .175 .175 .4225 0 .4225 0 .2975 .1232 .2975 .2975 .1232 .2975 -.1232 .1232 -.2975 0 -.2975
slab body coil-back O|-|-|-|.02 .15 0 .4225 -.175 .4225 -.4225 .175 -.4225 -.175 -.175 -.4225 0 -.4225 0 -.2975 -.1232 -.2975 -.2975 -.1232 -.2975 .1232 -.1232 .2975 0 .2975
slab body patch C@brass-patch|-.0394 .083 -.1849 -.4119 -.2773 -.3245 -.1896 -.2268 -.1302 -.2912|-.0299 .0959 -.1887 -.4126 -.2827 -.3213 -.1927 -.2215 -.1306 -.2863|-.0319 .0979 -.1895 -.4144 -.2993 -.3079 -.2014 -.2096 -.1298 -.2845|.01 .16 -.2424 -.369 -.3109 -.3008 -.2067 -.1999 -.1613 -.2456
cross body ferrule-small L|-.3933 -.3267 .0775 -.0125 .144 -.0125 .144 .0125 .0775 .0125|-|-|-
cross body ferrule-middle L|.3083 .4117 .0159 -.0125 .1164 -.0125 .1164 .0125 .0159 .0125|-|-|-
cross body ferrule-neck L|-.4301 -.2899 -.066 -.022 .072 -.022 .072 .003 -.066 .003|-.4311 -.2889 -.066 -.03 .074 -.03 .074 0 -.066 0|-|-
facet body wear-shoulder C@brass-worn|.3175 .4025 -.11 .0532 .11 .0399 .11 .1286 -.11 .1343|-|-|-
slab body wear-top C@brass-worn|-|.044 .148 -.11 .3155 .11 .3155 .11 .4045 -.11 .4045|-|-
cross body wear-hand C@brass-worn|.3083 .4117 .0136 -.025 .0046 -.12 .112 -.12 .1157 -.025|-|-|-
cross body neck-bend O|-.428 -.292 -.06 0 -.058 .084 -.042 .158 -.011 .218 .036 .282 .144 .198 .105 .148 .084 .108 .072 .072 .068 0|-.428 -.292 -.06 0 -.056 .09 -.038 .165 -.005 .225 .036 .282 .144 .198 .10 .14 .078 .075 .068 0|-.43 -.29 -.06 0 -.055 .09 -.03 .175 .211 .509 .321 .423 .10 .135 .075 .07 .07 0|-.4225 -.2975 -.06 0 -.05 .10 -.02 .19 .242 .549 .352 .463 .105 .13 .075 0
slab body main-slide O|.128 .152 .205 -.09 .314 -.09 .324 -.08 .324 .116 .35 .116 .35 0 .374 0 .374 .128 .362 .14 .312 .14 .30 .128 .30 -.066 .205 -.066|.126 .152 .20 -.095 .315 -.095 .327 -.083 .327 .11 .347 .11 .347 0 .373 0 .373 .128 .361 .14 .314 .14 .302 .128 .302 -.07 .20 -.07|.12 .17 .19 -.10 .30 -.10 .335 -.065 .335 .02 .285 .02 .285 -.05 .19 -.05|-
facet body brace-upper C@nickel-plate|.014 .0265 .184 .133 .311 .09 .311 .0775 .184 .1205|-|-|-
slab body brace-lower C@nickel-plate|.062 .0745 .20 -.049 .297 -.074 .297 -.0865 .20 -.0615|-|-|-
cross body slide-1 O@nickel-plate|.192 .222 .0913 .0129 -.0017 -.0691 -.011 -.0665 -.0143 -.0549 .0787 .0271|.187 .227 .094 .009 -.001 -.073 -.012 -.069 -.016 -.052 .076 .031|-|-
cross body slide-2 O@nickel-plate|.2107 .2407 .1261 -.0107 .0331 -.0927 .0238 -.0901 .0205 -.0785 .1135 .0035|.2057 .2457 .1288 -.0146 .0338 -.0966 .0228 -.0926 .0188 -.0756 .1108 .0074|-|-
cross body slide-3 O@nickel-plate|.2294 .2594 .1609 -.0343 .0679 -.1163 .0586 -.1137 .0553 -.1021 .1483 -.0201|.2244 .2644 .1636 -.0382 .0686 -.1202 .0576 -.1162 .0536 -.0992 .1456 -.0162|-|-
cross body slide-deck O@nickel-plate|-|-|.185 .26 .09 .03 .165 -.02 .065 -.125 -.005 -.07|-
facet body tuning-bits C@nickel-plate|.203 .223 .158 .266 .232 .245 .232 .225 .158 .246|-|-|-
facet body lead-crook O|.18 .203 .232 .244 .246 .236 .254 .218 .254 .196 .244 .176 .228 .164 .166 .13 .16 .147 .22 .18 .236 .20 .236 .214 .23 .226|.185 .215 .158 .268 .236 .247 .252 .236 .262 .216 .262 .194 .25 .172 .232 .158 .168 .123 .158 .146 .218 .178 .237 .20 .237 .212 .228 .224 .158 .243|.16 .21 .14 .255 .25 .255 .27 .235 .27 .14 .25 .12 .16 .12 .16 .17 .22 .17 .22 .205 .14 .205|-
cross body lead-drop O|.14 .158 .133 .184 .147 .172 .05 .056 .05 .042 .074 .02 .066 .008 .034 .036 .03 .062|.136 .161 .128 .188 .148 .17 .055 .058 .055 .045 .078 .024 .066 .006 .03 .034 .026 .066|-|-
turn mouthpiece mouthpiece O@silver-plate|1 0 .0065 .045 .009 .085 .0215|1 0 .0125 .085 .0215|1 0 .025 .085 .03|-
turn valve-1 casing-1 L|1 -.076 .018 .066 .018|1 -.076 .0205 .066 .0205|-|-
turn valve-2 casing-2 L|1 -.076 .018 .066 .018|1 -.076 .0205 .066 .0205|-|-
turn valve-3 casing-3 L|1 -.076 .018 .066 .018|1 -.076 .0205 .066 .0205|-|-
cross valve-2 valve-block L|-|-|-.076 .066 -.022 -.058 -.012 -.068 .012 -.068 .022 -.058 .022 .058 .012 .068 -.012 .068 -.022 .058|-.07 .075 -.05 -.05 -.03 -.07 .03 -.07 .05 -.05 .05 .05 .03 .07 -.03 .07 -.05 .05
turn piston-1 button-1 C@nickel-plate|1 0 .0065 .0225 .0065 .0345 .012|1 0 .0125 .0345 .015|-|-
turn piston-2 button-2 C@nickel-plate|1 0 .0065 .0225 .0065 .0345 .012|1 0 .0125 .0345 .015|-|-
turn piston-3 button-3 C@nickel-plate|1 0 .0065 .0225 .0065 .0345 .012|1 0 .0125 .0345 .015|-|-
cross piston-2 button-bar C@nickel-plate|-|-|0 .045 -.02 -.066 .02 -.066 .02 .066 -.02 .066|-
cross neck collar-screws C|.0115 .0245 -.00625 -.104 .00625 -.104 .00625 .104 -.00625 .104|-|-|-
turn bell bell-throat D|1 -.012 .097 -.004 .097|1 -.02 .092 -.006 .092|1 -.03 .085 -.01 .085|1 0 .088 .03 .088
turn bell elbow-back O|1 -.272 .058 -.21 .092 -.107 .098|1 -.27 .062 -.107 .098|1 -.27 .065 -.107 .10|1 -.27 .07 0 .105
""")
brass(s, """
shell neck neck-tube O|.006 0 .078 .36 .074|.01 0 .078 .36 .074|-|-
shell neck collar L|.008 0 .086 .036 .086|.01 0 .088 .04 .088|-|-
shell neck collar-band C@nickel-plate|-|-|.015 0 .09 .05 .09|-
stub bell bell-spigot L@brass-lacquer|.006 -.19 0 .077 -.35 -.07|.01 -.19 0 .077 -.35 -.07|.018 -.19 0 .078 -.35 -.07|.03 -.19 0 .08 -.35 -.07
shell bell elbow-throat O|.007 -.107 .098 0 .103|.012 -.107 .098 0 .103|.02 -.107 .10 0 .103|-
bell bell bell-flare C|.007 0 .103 .12 .128 .225 .188 .297 .267|.012 0 .103 .14 .138 .30 .27|.02 0 .103 .19 .165 .31 .28|.03 0 .105 .19 .165 .354 .326
shell bell rim-wear M@brass-worn|.007 .297 .267 .34 .318|.012 .30 .27 .335 .308|.02 .31 .28 .324 .294|-
shell bell bell-rim C|.007 .34 .318 .354 .328|.012 .335 .308 .354 .326|.02 .324 .294 .354 .326|-
""")
s.finish(
    ["A sousaphone lies on the floor: an octagonal helix of brass plates that thickens over one and a half turns, the hollow faceted bell beside it as the one big cyan light.",
     "Ein Sousaphon liegt auf dem Boden: eine achteckige Wendel aus Messingplatten, die über anderthalb Windungen dicker wird, daneben der hohle facettierte Schallbecher als das eine grosse zyanblaue Licht.",
     "The coil of 0.72 m with the thin lifted turn lying over the thick one, the neck that leaves it at the back and climbs out of its plane, the bell of 0.66 m as elbow and flare beside the ring, and the small valve cluster with its three buttons inside.",
     "Die Windung von 0,72 m mit der dünnen, hellen Lage über der dicken, der Hals, der sie hinten verlässt und aus ihrer Ebene steigt, der Becher von 0,66 m als Knie und Trichter neben dem Ring und die kleine Maschine mit ihren drei Knöpfen darin."],
    [["Coil as thirteen plates on an octagon, each with the height and width of its place, the straight ones tapering; the small turn lifted navy, the rest holo; neck as bent plate and hollow octagonal tube with collar; bell as hollow socket, knee, throat and flare in three rings, the tarnished throat as a navy floor, the worn rim as the one magenta ring; valves as drums with cyan buttons, slides as tongues, braces and tuning bits as cyan lines; patch and the two bare bands as cyan sleeves, the dent as a notch in the front bow.",
      "Windung als dreizehn Platten auf einem Achteck, jede mit Höhe und Breite ihres Orts, die geraden verjüngt; die kleine Lage marineblau abgehoben, der Rest holo; Hals als geknickte Platte und hohles Achteckrohr mit Zwinge; Becher als hohle Muffe, Knie, Kehle und Trichter in drei Ringen, die angelaufene Kehle als marineblauer Boden, der blanke Rand als der eine Magentaring; Ventile als Trommeln mit zyanblauen Knöpfen, Züge als Zungen, Stützen und Stimmbögen als Zyanlinien; Flicken und die zwei blanken Bänder als zyanblaue Hülsen, die Beule als Kerbe im vorderen Bogen.",
      "Knuckles between the casings, valve caps, the two legs of each slide, thumb screws as single parts (one bar), rim bead.",
      "Knie zwischen den Büchsen, Ventildeckel, die zwei Schenkel jedes Zugs, Flügelschrauben als Einzelteile (ein Stab), Randwulst."],
     ["Coil as six quarter plates that step down like a stair, tubes at least 25 mm; one ferrule at the neck; bell flare in two rings with the magenta band of 35 mm behind a cyan rim, the throat floor navy; slides as tongues of 40 mm, buttons as cones of 30 mm; leadpipe as one hairpin and a drop; the bare top bow as one cyan sleeve of 220 mm, the patch 4 mm proud.",
      "Windung als sechs Viertelplatten, die wie eine Treppe absteigen, Rohre mindestens 25 mm; eine Zwinge am Hals; Trichter in zwei Ringen mit dem Magentaband von 35 mm hinter einem zyanblauen Rand, der Kehlboden marineblau; Züge als Zungen von 40 mm, Knöpfe als Kegel von 30 mm; Mundrohr als eine Haarnadel und ein Fallstück; der blanke obere Bogen als eine Zyanhülse von 220 mm, der Flicken 4 mm vorstehend.",
      "Braces, tuning bits, collar screws, two ferrules, the bare band under the left hand, rim bead.",
      "Stützen, Stimmbögen, Zwingenschrauben, zwei Zwingen, das blanke Band unter der linken Hand, Randwulst."],
     ["Coil as two half rings of 50 mm above two thick quarter plates; neck one bent plate into a cyan collar socket; valves one block under one cyan button bar, slides one deck, main slide one hook, leadpipe one hairpin of 50 mm; bell as socket, knee, throat, flare in two rings, navy throat floor, magenta band and cyan rim of 30 mm; patch as cyan band of 120 mm.",
      "Windung als zwei Halbringe von 50 mm über zwei dicken Viertelplatten; Hals eine geknickte Platte in eine zyanblaue Zwingenmuffe; Ventile ein Block unter einem zyanblauen Knopfbalken, Züge ein Deck, Hauptstimmzug ein Haken, Mundrohr eine Haarnadel von 50 mm; Becher als Muffe, Knie, Kehle, Trichter in zwei Ringen, marineblauer Kehlboden, Magentaband und Zyanrand von 30 mm; Flicken als Zyanband von 120 mm.",
      "Ferrules, both bare bands, the hollow of the neck, single valves, pistons and slides, leadpipe drop.",
      "Zwingen, beide blanken Bänder, die Höhlung des Halses, einzelne Ventile, Pumpen und Züge, Fallstück des Mundrohrs."],
     ["Coil as one level octagonal ring of 125 mm in two halves, the patch as the cyan band that tells of the repair; neck one bent plate; bell as socket, knee and hollow cyan flare round a navy throat floor; valves one block.",
      "Windung als ein ebener Achteckring von 125 mm in zwei Hälften, der Flicken als das Zyanband, das von der Reparatur erzählt; Hals eine geknickte Platte; Becher als Muffe, Knie und hohler zyanblauer Trichter um einen marineblauen Kehlboden; Ventile ein Block.",
      "Leadpipe, mouthpiece, main slide, slides and buttons, collar, the worn rim, the dent, the second turn of the coil.",
      "Mundrohr, Mundstück, Hauptstimmzug, Züge und Knöpfe, Zwinge, der blanke Rand, die Beule, die zweite Lage der Windung."]])
fine_lines(s, {50: 0.12, 100: 0.1, 200: 0.08, 500: 0.04}, {200: 0.07, 500: 0.05})
paint_order(s)
mouth_on(s, ["bell-rim", "rim-wear", "bell-flare", "bell-throat"])
