"""🎶 A clarinet lies in five dark hulls in its open double case: a line of cyan pads along both joints, the bell an open horn with a cyan rim, the recesses of the second instrument empty.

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

TONES = dict(D="hull-deep", H="hull", L="hull-lift", V="visor", O="holo", C="cyan", M="magenta")


def fittings(plant, design):
    """🎼 `deck` (y0 y1, then world x z pairs) lies in the case, `pads` (v0 v1 r, then u w pairs) are octagonal key cups, `horn` (wall, then u r pairs) is an open octagonal bell, `mouth` (u0 u1 r) its dark opening in the drawings."""
    for line in design.strip().splitlines():
        label, *cells = line.split("|")
        kind, bone, name, finish = label.split()
        tone, _, material = finish.partition("@")
        swatch, mat = TONES[tone], material or None
        for sheet, cell in zip(plant.sheets, cells, strict=True):
            if cell.strip() == "-":
                continue
            a, b, *rest = map(float, cell.split())
            if kind == "deck":
                o = plant.fig.frames[bone]["o"]
                sheet.slab(bone, name, swatch, [(x - o[0], z - o[2]) for x, z in zip(rest[::2], rest[1::2])], a - o[1], b - o[1], role="body", mat=mat)
            elif kind == "pads":
                r, *at = rest
                for i, (u, w) in enumerate(zip(at[::2], at[1::2]), 1):
                    sheet.slab(bone, f"{name}-{i}", swatch, octa(u, w, r), a, b, role="body", mat=mat)
            else:
                steps = [(a, rest[0]), (b, rest[0])] if kind == "mouth" else list(zip([b, *rest[1::2]], rest[::2]))
                if kind == "horn":
                    for i, ((u0, r0), (u1, r1)) in enumerate(zip(steps, steps[1:])):
                        big = max(r0, r1)
                        ring = lambda r: [[r4(p), r4(q)] for p, q in octa(0, 0, r)]
                        sheet._solid(bone, f"{name}-{i}" if i else name, swatch, mat, "body", {"kind": "extrude", "plane": "yz", "profile": ring(big), "holes": [ring(big - a)[::-1]], "from": u0, "to": u1, "taperTo": [r4(r0 / big), r4(r1 / big)]})
                order = sheet._order(bone, [[u, p, q] for u, r in steps for p in (-r, r) for q in (-r, r)], 0)
                half = [[steps[0][0], 0], *map(list, steps), [steps[-1][0], 0]]
                sheet._shape(bone, name, swatch, "body", order, {"kind": "poly", "points": half, "closed": True, "solid": {"kind": "revolved", "axisBone": bone, "axis": "u", "axisX": 0.0, "axisZ": 0.0, "mirror": True}})


s = Plant("used-clarinet", "case-ply-leatherette", "silver-plate-worn", "🪑️objects")
s.cut("""
sail case tray D|-.133 .133 -.2125 .01 -.2025 0 .2025 0 .2125 .01 .2125 .062 .2005 .062 .2005 .007 -.2005 .007 -.2005 .062 -.2125 .062|-.129 .129 -.2125 .016 -.1965 0 .1965 0 .2125 .016 .2125 .062 .1965 .062 .1965 .007 -.1965 .007 -.1965 .062 -.2125 .062|-.123 .123 -.2125 .02 -.1925 0 .1925 0 .2125 .02 .2125 .062 .1905 .062 .1905 .007 -.1905 .007 -.1905 .062 -.2125 .062|-.145 .145 -.2125 .03 -.1825 0 .1825 0 .2125 .03 .2125 .06 -.2125 .06
sail case front-wall H|-.145 -.133 -.2125 .01 -.2025 0 .2025 0 .2125 .01 .2125 .062 -.2125 .062|-.145 -.129 -.2125 .016 -.1965 0 .1965 0 .2125 .016 .2125 .062 -.2125 .062|-.145 -.123 -.2125 .02 -.1925 0 .1925 0 .2125 .02 .2125 .062 -.2125 .062|-
sail case back-wall H|.133 .145 -.2125 .01 -.2025 0 .2025 0 .2125 .01 .2125 .062 -.2125 .062|.129 .145 -.2125 .016 -.1965 0 .1965 0 .2125 .016 .2125 .062 -.2125 .062|.123 .145 -.2125 .02 -.1925 0 .1925 0 .2125 .02 .2125 .062 -.2125 .062|-
sail case scuff O@leatherette-scuffed|-.1465 -.145 -.2125 .01 -.2025 0 -.118 0 -.134 .008 -.184 .011 -.196 .027 -.2125 .032|-.148 -.145 -.2125 .016 -.1965 0 -.11 0 -.13 .015 -.18 .018 -.192 .034 -.2125 .038|-|-
sail case sticker-ghost O@leatherette-scuffed|-.1465 -.145 .146 .024 .151 .019 .182 .022 .186 .027 .184 .046 .179 .051 .148 .048 .144 .043|-|-|-
sail case sticker-scrap C@paper-label|-.1475 -.1465 .144 .043 .145 .034 .152 .036 .157 .042 .163 .043 .162 .0495 .148 .048|-|-|-
sail case latch-1 C@nickel-hardware|-.151 -.145 -.142 .036 -.137 .031 -.113 .031 -.108 .036 -.108 .061 -.142 .061|-.153 -.145 -.145 .036 -.139 .03 -.111 .03 -.105 .036 -.105 .062 -.145 .062|-|-
sail case latch-2 C@nickel-hardware|-.151 -.145 .108 .036 .113 .031 .137 .031 .142 .036 .142 .061 .108 .061|-.153 -.145 .105 .036 .111 .03 .139 .03 .145 .036 .145 .062 .105 .062|-|-
sail case hinge-1 O@nickel-hardware|.145 .151 -.147 .044 -.103 .044 -.103 .064 -.147 .064|-|-|-
sail case hinge-2 O@nickel-hardware|.145 .151 .103 .044 .147 .044 .147 .064 .103 .064|-|-|-
slab case handle D@handle-leather|-.008 .008 .143 .022 .148 .002 .158 -.008 .267 -.008 .277 .002 .282 .022 .266 .022 .262 .008 .163 .008 .159 .022|-.0125 .0125 .138 .022 .145 .002 .156 -.009 .269 -.009 .28 .002 .287 .022 .264 .022 .26 .012 .165 .012 .161 .022|-.016 .016 .148 .022 .158 -.008 .267 -.008 .277 .022|-.03 .026 .1575 .022 .1575 .01 .1775 -.01 .2475 -.01 .2675 .01 .2675 .022
cross case handle-tape M@cloth-tape|.19 .235 -.0105 -.0045 -.0045 -.0098 .0045 -.0098 .0105 -.0045 .0105 .0045 .0045 .0105 -.0045 .0105 -.0105 .0045|.187 .238 -.0155 -.005 -.009 -.0098 .009 -.0098 .0155 -.005 .0155 .009 .009 .0145 -.009 .0145 -.0155 .009|.185 .24 -.0185 -.004 -.013 -.0098 .013 -.0098 .0185 -.004 .0185 .022 -.0185 .022|-
slab lid lid-shell L|.033 .045 0 0 0 -.276 .014 -.29 .411 -.29 .425 -.276 .425 0|.032 .045 0 0 0 -.27 .02 -.29 .405 -.29 .425 -.27 .425 0|.03 .045 0 0 0 -.262 .028 -.29 .397 -.29 .425 -.262 .425 0|-.008 .045 0 0 0 -.255 .035 -.29 .39 -.29 .425 -.255 .425 0
slab lid lid-rim H|0 .033 0 0 0 -.276 .014 -.29 .411 -.29 .425 -.276 .425 0 .413 0 .413 -.271 .406 -.278 .019 -.278 .012 -.271 .012 0|0 .032 0 0 0 -.27 .02 -.29 .405 -.29 .425 -.27 .425 0 .409 0 .409 -.263 .398 -.274 .027 -.274 .016 -.263 .016 0|0 .03 0 0 0 -.262 .028 -.29 .397 -.29 .425 -.262 .425 0 .401 0 .401 -.252 .387 -.266 .038 -.266 .024 -.252 .024 0|-
slab lid lid-heel D|0 .033 .012 -.012 .413 -.012 .413 0 .012 0|0 .032 .016 -.016 .409 -.016 .409 0 .016 0|0 .03 .024 -.026 .401 -.026 .401 0 .024 0|-
slab lid lid-lining V@plush-lining|.028 .033 .012 -.012 .012 -.271 .019 -.278 .406 -.278 .413 -.271 .413 -.012|.026 .032 .016 -.016 .016 -.263 .027 -.274 .398 -.274 .409 -.263 .409 -.016|.022 .03 .024 -.026 .024 -.252 .038 -.266 .387 -.266 .401 -.252 .401 -.026|-.03 -.008 .05 -.05 .05 -.215 .075 -.24 .35 -.24 .375 -.215 .375 -.05
slab lid inventory-label C@paper-label|.0265 .028 .298 -.158 .305 -.151 .38 -.151 .387 -.158 .387 -.199 .38 -.206 .305 -.206 .298 -.199|.023 .026 .29 -.155 .3 -.145 .382 -.145 .392 -.155 .392 -.202 .382 -.212 .3 -.212 .29 -.202|.016 .022 .285 -.135 .385 -.135 .385 -.205 .285 -.205|-
slab lid hasp-1 C@nickel-hardware|.002 .02 .0735 -.29 .0735 -.2955 .1015 -.2955 .1015 -.29|-|-|-
slab lid hasp-2 C@nickel-hardware|.002 .02 .3235 -.29 .3235 -.2955 .3515 -.2955 .3515 -.29|-|-|-
turn cork-grease grease-tube L@pp-tube|1 0 .0095 .04 .0095|1 0 .0115 .062 .0115|-|-
turn cork-grease grease-cap C@pp-tube|1 .04 .0105 .062 .0105|-|-|-
facet mouthpiece beak D@ebonite|-.0095 .0095 0 -.0125 .046 -.014 .046 .014 .034 .0105 0 -.0075|-.0125 .0125 0 -.0135 .04 -.0155 .04 .0155 .026 .009 0 -.006|-.02 .02 0 -.013 .036 -.02 .036 .02 .024 .012 0 -.002|-
facet mouthpiece tooth-marks O@ebonite|-.0105 .0105 .006 -.0063 .018 0 .018 .004 .006 -.0023|-|-|-
facet mouthpiece reed O@cane-reed|-.0065 .0065 0 -.015 .027 -.0165 .027 -.0135 0 -.0125|-|-|-
turn mouthpiece ligature C|1 .025 .0145 .046 .0162|1 .02 .016 .042 .0178|-|-
turn mouthpiece shank D@ebonite|1 .046 .0135 .06 .0148 .072 .0148|1 .042 .016 .072 .016|1 .036 .02 .089 .02|-
turn mouthpiece mouthpiece-cork O@cork-greased|1 .072 .0113 .089 .0113|1 .072 .0125 .089 .0125|-|-
cross mouthpiece mouthpiece-block L@ebonite|-|-|-|0 .085 -.022 -.0175 -.006 -.0375 .037 -.0375 .053 -.0175 .053 .0175 .037 .0375 -.006 .0375 -.022 .0175
turn barrel barrel-body H@grenadilla|1 .0075 .0158 .0325 .0188 .0575 .0158|1 0 .0165 .0325 .0195 .065 .0165|1 0 .02 .0325 .0225 .065 .02|-
turn barrel barrel-ring-1 O|1 0 .0175 .0075 .0175|-|-|-
turn barrel barrel-ring-2 O|1 .0575 .0175 .065 .0175|-|-|-
cross barrel barrel-block H@grenadilla|-|-|-|-.005 .07 -.022 -.0175 -.006 -.0375 .037 -.0375 .053 -.0175 .053 .0175 .037 .0375 -.006 .0375 -.022 .0175
turn upper-joint upper-body D@grenadilla|1 0 .0146 .185 .0146|1 0 .016 .185 .016|1 0 .02 .185 .02|-
turn upper-joint upper-cork-top O@cork-greased|1 -.017 .0113 0 .0113|1 -.017 .0125 0 .0125|-|-
turn upper-joint upper-cork-low O@cork-greased|1 .185 .0113 .203 .0113|1 .185 .0125 .203 .0125|-|-
facet upper-joint upper-rail O|-.004 .004 .088 .0146 .176 .0146 .176 .0166 .088 .0166|-|-|-
facet upper-joint trill-levers O|-.0195 -.0146 .044 .001 .052 -.003 .189 -.003 .189 .003 .096 .009 .044 .009|-|-|-
slab upper-joint csharp-touch O@nickel-silver-bare|.006 .01 .14 .0135 .145 .0225 .161 .0225 .161 .0135|-|-|-
slab upper-joint upper-keys C|-|.016 .0205 .032 -.0075 .06 -.0075 .066 -.004 .086 -.004 .09 -.0075 .13 -.0075 .134 -.004 .154 -.004 .158 -.0075 .178 -.0075 .178 .0075 .158 .0075 .154 .004 .134 .004 .13 .0075 .09 .0075 .086 .004 .066 .004 .06 .0075 .032 .0075|.02 .027 .03 -.015 .165 -.015 .165 .015 .03 .015|-
cross upper-joint upper-block D@grenadilla|-|-|-|0 .185 -.022 -.0175 -.006 -.0375 .037 -.0375 .053 -.0175 .053 .0175 .037 .0375 -.006 .0375 -.022 .0175
slab a-key a-paddle C|-.001 .003 -.026 -.0035 -.0225 -.0075 -.0135 -.0075 -.01 -.0035 .01 -.0035 .013 -.0065 .025 -.0065 .025 .0065 .013 .0065 .01 .0035 -.01 .0035 -.0135 .0075 -.0225 .0075 -.026 .0035|-|-|-
slab register-key register-paddle C|-.0035 .0015 -.052 -.0035 -.049 -.006 -.042 -.006 -.039 -.003 .022 -.003 .026 -.007 .042 -.007 .042 .007 .026 .007 .022 .003 -.039 .003 -.042 .006 -.049 .006 -.052 .0035|-|-|-
turn lower-joint lower-body D@grenadilla|1 .0075 .0172 .016 .0152 .237 .0152|1 0 .0185 .014 .0165 .237 .0165|1 0 .0215 .237 .0205|-
turn lower-joint lower-ring O|1 0 .0185 .0075 .0185|-|-|-
turn lower-joint lower-cork O@cork-greased|1 .237 .0113 .255 .0113|1 .237 .0125 .255 .0125|-|-
facet lower-joint lower-rail O|-.004 .004 .022 .0152 .228 .0152 .228 .0172 .022 .0172|-|-|-
facet lower-joint little-finger-levers O|.0152 .0202 -.008 -.004 .188 -.004 .188 .001 .166 .007 -.008 .007|-|-|-
slab lower-joint left-touches C@nickel-silver-bare|.007 .011 -.008 .0125 -.008 .0235 .014 .0235 .019 .0185 .019 .0125|-|-|-
slab lower-joint right-touches O@nickel-silver-bare|.0085 .0125 .112 -.007 .112 -.019 .118 -.0215 .147 -.0215 .147 -.007|-|-|-
facet lower-joint thumb-rest C|-.007 .007 .06 -.0146 .086 -.0146 .086 -.0265 .079 -.0265 .079 -.0185 .06 -.0185|-.0085 .0085 .055 -.016 .09 -.016 .09 -.0265 .078 -.0265 .078 -.022 .055 -.022|-|-
cross lower-joint thumb-polish L@grenadilla-polished|.03 .058 -.0071 -.0172 -.0172 -.0071 -.0172 .0071 -.0071 .0172|-|-|-
slab lower-joint lower-keys C|-|.0165 .021 .034 -.0075 .116 -.0075 .121 -.004 .146 -.004 .152 -.01 .228 -.01 .228 .01 .152 .01 .146 .004 .121 .004 .116 .0075 .034 .0075|.0205 .0275 .035 -.015 .215 -.015 .215 .015 .035 .015|-
cross lower-joint lower-block D@grenadilla|-|-|-|0 .237 -.022 -.0375 .045 -.0375 .045 .0375 -.022 .0375
cross lower-joint key-light C|-|-|-|.02 .215 .045 -.0375 .06 -.0375 .06 .0375 .045 .0375
turn bell bell-ring O|1 0 .0185 .0075 .0185|-|-|-
cross bell bell-block L@grenadilla|-|-|-|0 .101 -.045 -.0207 -.0207 -.045 .03 -.045 .05 -.025 .05 .025 .03 .045 -.0207 .045 -.045 .0207
""")
fittings(s, """
deck case floor-pad V@plush-lining|.007 .012 -.2005 -.133 .2005 -.133 .2005 .133 -.2005 .133|.007 .012 -.1965 -.129 .1965 -.129 .1965 .129 -.1965 .129|.007 .012 -.1905 -.123 .1905 -.123 .1905 .123 -.1905 .123|-
deck case bed-spine O@plush-lining|.012 .034 -.2005 -.077 .07 -.077 .07 -.133 .088 -.133 .088 -.05 -.2005 -.05|.012 .034 -.1965 -.076 .07 -.076 .07 -.129 .088 -.129 .088 -.052 -.1965 -.052|-|-
deck case bed-comb O@plush-lining|.012 .034 -.2005 -.005 .2005 -.005 .2005 .006 -.046 .006 -.046 .044 -.058 .044 -.058 .006 -.124 .006 -.124 .044 -.136 .044 -.136 .006 -.2005 .006|-|-|-
deck case bed-second O@plush-lining|.012 .034 -.2005 .044 .2005 .044 .2005 .08 -.088 .08 -.088 .133 -.1 .133 -.1 .054 -.2005 .054|.012 .034 -.1965 -.006 .1965 -.006 .1965 .01 -.05 .01 -.05 .046 .1965 .046 .1965 .078 -.08 .078 -.08 .129 -.1 .129 -.1 .062 -.1965 .062 -.1965 .046 -.07 .046 -.07 .01 -.1965 .01|.012 .034 -.1905 .01 .1905 .01 .1905 .034 .02 .034 .02 .123 -.02 .123 -.02 .034 -.1905 .034|-
deck case swab L@cotton-swab|.012 .03 -.19 .072 -.18 .062 -.128 .062 -.11 .076 -.114 .112 -.126 .122 -.172 .118 -.19 .104|.012 .03 -.19 .08 -.178 .068 -.126 .068 -.11 .082 -.114 .114 -.126 .124 -.174 .12 -.19 .106|-|-
pads upper-joint ring-pad C|.0166 .0196 .0075 .096 0 .12 0 .168 .003|-|-|-
pads lower-joint finger-ring C|.0172 .0198 .0075 .05 0 .076 0 .102 0|-|-|-
pads lower-joint large-cup C|.0172 .0225 .01 .166 .002 .19 .002 .214 .002|-|-|-
horn bell bell-horn H@grenadilla|.0042 .0075 .0165 .022 .0153 .05 .0175 .075 .0245 .0885 .0325|.006 0 .018 .05 .0185 .082 .0288|.009 0 .02 .05 .021 .101 .041|-
horn bell bell-rim C|.0055 .0885 .0325 .101 .0402|.0075 .082 .0288 .101 .041|-|-
mouth bell bell-mouth D@grenadilla|.1005 .1012 .0345|.1005 .1012 .0335|.1005 .1012 .031|-
""")
s.finish(
    ["A clarinet rests in five dark hulls in its open double case: cyan pads run in one line along both joints, the bell opens as a horn with a cyan rim, and the recesses of the second instrument stay empty.",
     "Eine Klarinette ruht in fünf dunklen Rümpfen in ihrem offenen Doppeletui: Zyanblaue Klappen laufen in einer Linie über beide Mittelstücke, der Becher öffnet sich als Horn mit zyanblauem Rand, und die Mulden des zweiten Instruments bleiben leer.",
     "A tray of 425 by 290 mm and only 62 mm height, the lid standing 15 degrees back behind it to 0.35 m; the tubes are 29 mm thick, the bell 80 mm wide and higher than the edge of the tray; assembled, a slim rod of 0.66 m.",
     "Eine Wanne von 425 mal 290 mm und nur 62 mm Höhe, dahinter der um 15 Grad zurückgelehnte Deckel bis 0,35 m; die Rohre sind 29 mm dick, der Becher 80 mm weit und höher als der Rand der Wanne; zusammengebaut ein schlanker Stab von 0,66 m."],
    [["Tray as one chamfered U with separate front and back walls, bed as holo ribs around open recesses, every joint an octagonal turning, rings and cups as cyan octagons on a holo rail, throat A key and register key as paddles on their own axes, corks and bare touch pieces in holo, cloth tape on the handle as the one magenta mark, tooth marks as a holo plate across the slope of the beak, the wood polished by the thumb as a lifted collar round the thumb side above the thumb rest, worn corner, sticker ghost with its paper scrap, swab and grease tube.",
      "Wanne als ein gefastes U mit eigener Vorder- und Rückwand, Bett als Holo-Rippen um offene Mulden, jedes Teilstück eine achteckige Drehform, Brillen und Deckel als zyanblaue Achtecke auf einer Holo-Schiene, A-Klappe und Überblasklappe als Paddel auf eigenen Achsen, Korke und blanke Drücker in Holo, das Gewebeband am Griff als einzige Magentamarke, Zahnspuren als Holo-Platte quer über der Schräge des Schnabels, das vom Daumen blank geriebene Holz als aufgehellte Manschette um die Daumenseite über dem Daumenhalter, abgestossene Ecke, Aufkleberschatten mit Papierrest, Wischer und Korkfetttube.",
      "Tone holes, G sharp key, thumb ring, posts and springs, the bore of the joints.",
      "Tonlöcher, Gis-Klappe, Daumenring, Böckchen und Federn, die Bohrung der Mittelstücke."],
     ["Tubes 32 mm thick, the keywork one cyan band per joint that widens where the rings and cups sit, walls 16 mm, bed as two ribbed plates with fewer recesses, latches 40 mm wide, handle hoop 25 mm high.",
      "Rohre 32 mm dick, die Mechanik je Mittelstück ein zyanblaues Band, das sich an Brillen und Deckeln weitet, Wände 16 mm, Bett als zwei gerippte Platten mit weniger Mulden, Verschlüsse 40 mm breit, Griffbügel 25 mm hoch.",
      "Single pads, side levers, both moving keys, reed, metal rings, sticker ghost, tooth marks, polished thumb wood, hasps and hinges, cap of the grease tube.",
      "Einzelne Klappen, Seitenhebel, beide beweglichen Klappen, Blatt, Metallringe, Aufkleberschatten, Zahnspuren, blank geriebenes Daumenholz, Überfallen und Scharniere, Kappe der Korkfetttube."],
     ["Open tray with 22 mm walls and one T-shaped rib that marks the empty half, tubes 40 mm thick with a cyan key plate of 30 mm on both joints, bell as an open horn, handle as a solid lug with its magenta tape, label as a cyan field in the lid.",
      "Offene Wanne mit 22 mm dicken Wänden und einer T-förmigen Rippe, die die leere Hälfte markiert, Rohre 40 mm dick mit einer zyanblauen Klappenplatte von 30 mm auf beiden Mittelstücken, Becher als offenes Horn, Griff als voller Ansatz mit Magentaband, Etikett als zyanblaues Feld im Deckel.",
      "Bed recesses, corks, ligature, thumb rest, latches, swab, grease tube, worn corner.",
      "Mulden im Bett, Korke, Blattschraube, Daumenhalter, Verschlüsse, Wischer, Korkfetttube, abgestossene Ecke."],
     ["A chamfered slab with a leaning lid and its visor field; the five parts are blocks of 75 mm that stand out of the slab in two rows, the lower joint covered by one cyan key light.",
      "Eine gefaste Platte mit zurückgelehntem Deckel und seinem Visierfeld; die fünf Teile sind Blöcke von 75 mm, die in zwei Reihen aus der Platte ragen, das Unterstück unter einem einzigen zyanblauen Klappenlicht.",
      "The inside of the tray, the empty half, tape and label, the flare and opening of the bell.",
      "Das Innere der Wanne, die leere Hälfte, Band und Etikett, Weitung und Öffnung des Bechers."]])
fine_lines(s, {50: 0.05, 100: 0.04, 200: 0.035, 500: 0.03}, {50: 0.05, 100: 0.04, 200: 0.035, 500: 0.03})
paint_order(s)
