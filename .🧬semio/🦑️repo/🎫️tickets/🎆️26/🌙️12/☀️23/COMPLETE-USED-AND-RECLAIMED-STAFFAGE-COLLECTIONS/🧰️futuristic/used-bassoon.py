"""🪈 A bassoon lies in four long hulls in its open case: the crook glows as a cyan question mark in its corner, cyan cups run along holo rails, the bell opens as a horn with a holo ring.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import octa, r4, sym
from fine_lines import fine_lines
from paint_order import paint_order

TONES = dict(D="hull-deep", H="hull", L="hull-lift", V="visor", O="holo", C="cyan", M="magenta")


def fittings(plant, design):
    """🎼 `deck` (y0 y1, then world x z pairs) lies in the case, `strip` (v0 v1, then half-outline u w pairs) is a mirrored plate on a joint, `pads` (v0 v1 r, then u w pairs) are octagonal key cups, `horn` (wall, then u r pairs) is an open octagonal bell."""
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
            elif kind == "strip":
                sheet.slab(bone, name, swatch, sym(list(zip(rest[::2], rest[1::2]))), a, b, role="body", mat=mat)
            elif kind == "pads":
                r, *at = rest
                for i, (u, w) in enumerate(zip(at[::2], at[1::2]), 1):
                    sheet.slab(bone, f"{name}-{i}", swatch, octa(u, w, r), a, b, role="body", mat=mat)
            else:
                steps = list(zip([b, *rest[1::2]], rest[::2]))
                for i, ((u0, r0), (u1, r1)) in enumerate(zip(steps, steps[1:])):
                    big = max(r0, r1)
                    ring = lambda r: [[r4(p), r4(q)] for p, q in octa(0, 0, r)]
                    sheet._solid(bone, f"{name}-{i}" if i else name, swatch, mat, "body", {"kind": "extrude", "plane": "yz", "profile": ring(big), "holes": [ring(big - a)[::-1]], "from": u0, "to": u1, "taperTo": [r4(r0 / big), r4(r1 / big)]})
                order = sheet._order(bone, [[u, p, q] for u, r in steps for p in (-r, r) for q in (-r, r)], 0)
                half = [[steps[0][0], 0], *map(list, steps), [steps[-1][0], 0]]
                sheet._shape(bone, name, swatch, "body", order, {"kind": "poly", "points": half, "closed": True, "solid": {"kind": "revolved", "axisBone": bone, "axis": "u", "axisX": 0.0, "axisZ": 0.0, "mirror": True}})


s = Plant("used-bassoon", "leathercloth-plywood", "nickel-silver-tarnished", "🪑️objects")
s.cut("""
sail case tray D|-.158 .158 -.35 .014 -.336 0 .336 0 .35 .014 .35 .09 .338 .09 .338 .012 -.338 .012 -.338 .09 -.35 .09|-.154 .154 -.35 .02 -.33 0 .33 0 .35 .02 .35 .09 .334 .09 .334 .012 -.334 .012 -.334 .09 -.35 .09|-.152 .152 -.35 .028 -.322 0 .322 0 .35 .028 .35 .09 .328 .09 .328 .012 -.328 .012 -.328 .09 -.35 .09|-.17 .15 -.35 .03 -.32 0 .32 0 .35 .03 .35 .05 -.35 .05
sail case front-wall H|-.17 -.158 -.35 .014 -.336 0 .336 0 .35 .014 .35 .09 -.35 .09|-.17 -.154 -.35 .02 -.33 0 .33 0 .35 .02 .35 .09 -.35 .09|-.17 -.152 -.35 .028 -.322 0 .322 0 .35 .028 .35 .09 -.35 .09|-
sail case back-wall H|.158 .17 -.35 .014 -.336 0 .336 0 .35 .014 .35 .09 -.35 .09|.154 .17 -.35 .02 -.33 0 .33 0 .35 .02 .35 .09 -.35 .09|.152 .17 -.35 .028 -.322 0 .322 0 .35 .028 .35 .09 -.35 .09|.15 .17 -.35 .03 -.32 0 .32 0 .35 .03 .35 .09 -.35 .09
sail case scuff-left O@leathercloth-scuffed|-.172 -.17 -.35 .014 -.336 0 -.29 0 -.304 .016 -.33 .024 -.337 .046 -.35 .05|-.1725 -.17 -.35 .02 -.33 0 -.275 0 -.292 .024 -.326 .034 -.334 .056 -.35 .06|-|-
sail case scuff-right O@leathercloth-scuffed|-.172 -.17 .35 .014 .336 0 .302 0 .312 .02 .334 .03 .338 .04 .35 .042|-|-|-
cross case scuff-end O@leathercloth-scuffed|.7 .702 .014 -.17 .014 -.114 .026 -.15 .046 -.156 .05 -.17|.7 .7025 .02 -.17 .02 -.104 .036 -.144 .058 -.152 .062 -.17|.7 .704 .028 -.17 .028 -.085 .05 -.105 .072 -.17|-
sail case latch-left C@nickel-steel|-.177 -.17 -.221 .06 -.215 .054 -.185 .054 -.179 .06 -.179 .09 -.221 .09|-.177 -.17 -.226 .054 -.218 .046 -.182 .046 -.174 .054 -.174 .09 -.226 .09|-.179 -.17 -.25 .045 -.235 .03 -.185 .03 -.17 .045 -.17 .09 -.25 .09|-.18 -.17 -.26 .005 -.14 .005 -.14 .09 -.26 .09
sail case latch-right C@nickel-steel|-.177 -.17 .179 .06 .185 .054 .215 .054 .221 .06 .221 .09 .179 .09|-.177 -.17 .174 .054 .182 .046 .218 .046 .226 .054 .226 .09 .174 .09|-|-
sail case depot-sticker C@paper-label|-.1725 -.17 .08 .03 .158 .03 .158 .062 .147 .074 .08 .074|-.1735 -.17 .084 .024 .16 .024 .16 .06 .146 .074 .084 .074|-|-
sail case sticker-ghost O@leathercloth-scuffed|-.172 -.17 -.152 .032 -.092 .032 -.092 .074 -.152 .074|-|-|-
slab handle grip D@leather-worn|-.009 .009 -.07 0 -.065 -.02 -.055 -.03 .055 -.03 .065 -.02 .07 0 .056 0 .052 -.012 .047 -.016 -.047 -.016 -.052 -.012 -.056 0|-.0125 .0125 -.071 0 -.064 -.02 -.054 -.03 .054 -.03 .064 -.02 .071 0 .054 0 .049 -.01 .044 -.014 -.044 -.014 -.049 -.01 -.054 0|-.02 .02 -.068 0 -.068 -.012 -.05 -.03 .05 -.03 .068 -.012 .068 0|-.045 .02 -.06 0 -.06 -.01 -.04 -.03 .04 -.03 .06 -.01 .06 0
cross handle grip-tape M@cloth-tape|-.03 .014 -.0115 -.027 -.0065 -.032 .0065 -.032 .0115 -.027 .0115 -.019 .0065 -.014 -.0065 -.014 -.0115 -.019|-.034 .018 -.0155 -.024 -.0085 -.031 .0085 -.031 .0155 -.024 .0155 -.019 .0085 -.012 -.0085 -.012 -.0155 -.019|-.03 .03 -.024 -.019 -.012 -.031 .012 -.031 .024 -.019 .024 0 -.024 0|-
slab lid lid-shell L|.038 .05 0 -.35 .326 -.35 .34 -.336 .34 .336 .326 .35 0 .35|.036 .05 0 -.35 .32 -.35 .34 -.33 .34 .33 .32 .35 0 .35|.032 .05 0 -.35 .312 -.35 .34 -.322 .34 .322 .312 .35 0 .35|-.025 .05 0 -.35 .305 -.35 .34 -.315 .34 .315 .305 .35 0 .35
slab lid lid-rim H|0 .038 0 -.35 .326 -.35 .34 -.336 .34 .336 .326 .35 0 .35 0 .338 .321 .338 .328 .331 .328 -.331 .321 -.338 0 -.338|0 .036 0 -.35 .32 -.35 .34 -.33 .34 .33 .32 .35 0 .35 0 .334 .313 .334 .324 .323 .324 -.323 .313 -.334 0 -.334|0 .032 0 -.35 .312 -.35 .34 -.322 .34 .322 .312 .35 0 .35 0 .326 .302 .326 .316 .312 .316 -.312 .302 -.326 0 -.326|-
slab lid lid-heel D|0 .038 0 -.338 .012 -.338 .012 .338 0 .338|0 .036 0 -.334 .016 -.334 .016 .334 0 .334|0 .032 0 -.326 .024 -.326 .024 .326 0 .326|-
slab lid lining-1 V@plush-lining|.028 .038 .022 -.328 .314 -.328 .318 -.324 .318 -.124 .308 -.114 .032 -.114 .022 -.124|.025 .036 .026 -.324 .306 -.324 .314 -.316 .314 -.02 .302 -.008 .038 -.008 .026 -.02|.02 .032 0 -.326 .302 -.326 .316 -.312 .316 .312 .302 .326 0 .326|-.032 -.025 .045 -.27 .08 -.305 .26 -.305 .295 -.27 .295 .27 .26 .305 .08 .305 .045 .27
slab lid lining-2 V@plush-lining|.028 .038 .022 -.092 .032 -.102 .308 -.102 .318 -.092 .318 .092 .308 .102 .032 .102 .022 .092|.025 .036 .026 .02 .038 .008 .302 .008 .314 .02 .314 .316 .306 .324 .026 .324|-|-
slab lid lining-3 V@plush-lining|.028 .038 .022 .124 .032 .114 .308 .114 .318 .124 .318 .324 .314 .328 .022 .328|-|-|-
slab lid hasp-left C@nickel-steel|0 .022 .34 -.221 .347 -.215 .347 -.185 .34 -.179|-|-|-
slab lid hasp-right C@nickel-steel|0 .022 .34 .179 .347 .185 .347 .215 .34 .221|-|-|-
turn boot boot-cap C|1.37 0 .0185 .008 .0245 .042 .0245|1.37 0 .0185 .012 .0248 .05 .0248|1.37 0 .019 .014 .0255 .068 .0255|-
turn boot boot-body L@maple-varnished|1.39 .042 .023 .423 .023|1.37 .05 .024 .445 .024|1.37 .068 .0245 .445 .0245|-
turn boot boot-band O|1.37 .423 .0245 .445 .0245|-|-|-
facet boot boot-eye O|-.005 .005 -.014 -.004 -.014 .004 -.004 .009 .004 .009 .004 -.009 -.004 -.009|-|-|-
turn boot boot-worn O@maple-worn|1.39 .146 .0232 .166 .0248 .25 .0248 .288 .0232|1.37 .14 .0242 .164 .0262 .255 .0262 .295 .0242|-|-
turn wing wing-tenon D@maple-varnished|1 -.035 .0135 0 .0135|1 -.035 .0145 0 .0145|-|-
turn wing wing-body H@maple-varnished|1 0 .0178 .1 .0174 .455 .0145|1 0 .0185 .48 .0165|1 0 .0185 .16 .0185 .215 .0235 .345 .0235 .41 .0185 .48 .0175|-
turn wing wing-ring O|1 .455 .0168 .48 .0168|-|-|-
facet wing wing-swell L@maple-varnished|-.0175 .0175 .16 -.01 .208 -.026 .342 -.026 .408 -.01 .408 .004 .16 .004|-.0195 .0195 .155 -.012 .205 -.026 .345 -.026 .412 -.012 .412 .005 .155 .005|-|-
turn long long-tenon D@maple-varnished|1 -.035 .0155 0 .0155|1 -.035 .016 0 .016|-|-
turn long long-body L@maple-varnished|1 0 .0187 .555 .0215|1 0 .0195 .555 .022|1 0 .021 .585 .023|-
turn long long-tip D@maple-varnished|1 .555 .0163 .585 .0163|1 .555 .017 .585 .017|-|-
turn long long-worn O@maple-worn|1 .15 .0196 .166 .0212 .236 .0214 .268 .0202|1 .15 .0204 .17 .0224 .24 .0226 .275 .021|-|-
cross boot boot-block O@maple-worn|-|-|-|0 .445 -.0345 -.0525 -.0145 -.0725 .0235 -.0725 .0435 -.0525 .0435 -.0325 .0235 -.0125 -.0145 -.0125 -.0345 -.0325
cross wing wing-block L@maple-varnished|-|-|-|-.035 .48 -.034 -.0445 -.014 -.0645 .024 -.0645 .044 -.0445 .044 -.0245 .024 -.0045 -.014 -.0045 -.034 -.0245
cross long long-block O|-|-|-|-.035 .585 -.0295 -.0275 -.0095 -.0475 .0285 -.0475 .0485 -.0275 .0485 -.0075 .0285 .0125 -.0095 .0125 -.0295 -.0075
cross bell bell-block L@maple-varnished|-|-|-|0 .34 -.039 -.0475 -.019 -.0675 .019 -.0675 .039 -.0475 .039 -.0275 .019 -.0075 -.019 -.0075 -.039 -.0275
cross bell bell-mouth D@maple-varnished|.318 .322 -.0205 -.0085 -.0085 -.0205 .0085 -.0205 .0205 -.0085 .0205 .0085 .0085 .0205 -.0085 .0205 -.0205 .0085|.314 .32 -.02 -.0083 -.0083 -.02 .0083 -.02 .02 -.0083 .02 .0083 .0083 .02 -.0083 .02 -.02 .0083|.3 .31 -.019 -.0079 -.0079 -.019 .0079 -.019 .019 -.0079 .019 .0079 .0079 .019 -.0079 .019 -.019 .0079|-
slab bocal crook C|-.0055 .0075 -.02 -.007 .06 -.007 .1 .008 .128 .034 .142 .064 .142 .098 .126 .13 .098 .157 .044 .189 .037 .176 .089 .144 .113 .121 .128 .093 .128 .068 .116 .042 .09 .019 .056 .007 -.02 .007|-.0055 .012 -.02 -.006 .066 -.006 .108 .012 .133 .04 .143 .068 .143 .098 .127 .13 .098 .157 .045 .186 .034 .167 .084 .139 .108 .117 .121 .092 .121 .072 .113 .052 .094 .031 .062 .016 -.02 .016|-.0055 .022 -.02 -.008 .072 -.008 .137 .052 .137 .122 .066 .188 .032 .188 .032 .156 .053 .156 .105 .107 .105 .067 .06 .024 -.02 .024|.025 .065 -.02 -.015 .085 -.015 .141 .041 .141 .13 .085 .186 .03 .186 .03 .126 .063 .126 .081 .108 .081 .063 .063 .045 -.02 .045
slab strap strap-under H@leather-worn|0 .007 0 -.0225 .25 -.0225 .25 .0185 0 .0185|0 .008 0 -.0225 .25 -.0225 .25 .0215 0 .0215|0 .01 0 -.0225 .25 -.0225 .25 .0225 0 .0225|-
slab strap-end strap-over L@leather-worn|-.012 -.005 0 -.0225 .238 -.0225 .25 -.012 .25 .008 .238 .0185 0 .0185|-.015 -.006 0 -.0225 .232 -.0225 .25 -.01 .25 .009 .232 .0215 0 .0215|-.022 -.008 0 -.0225 .23 -.0225 .25 -.006 .25 .006 .23 .0225 0 .0225|-
slab strap-end strap-shine O@leathercloth-scuffed|-.014 -.012 .03 -.012 .042 -.0165 .12 -.0165 .132 -.006 .126 .0125 .036 .0125|-.0175 -.015 .03 -.0155 .14 -.0155 .126 .0145 .03 .0145|-|-
slab strap-end strap-hook C@nickel-steel|-.0095 -.0035 .244 -.006 .268 -.006 .276 .002 .276 .014 .264 .014 .264 .006 .244 .006|-|-|-
""")
fittings(s, """
deck case floor-pad V@plush-lining|.012 .018 -.338 -.158 .338 -.158 .338 .158 -.338 .158|.012 .018 -.334 -.154 .334 -.154 .334 .154 -.334 .154|.012 .018 -.328 -.152 .328 -.152 .328 .152 -.328 .152|-
deck case rib-boot O@plush-lining|.018 .054 -.338 -.0425 .147 -.0425 .147 .0405 .338 .0405 .338 .052 -.338 .052 -.338 .0405 .135 .0405 .135 -.0305 -.338 -.0305|.018 .054 -.334 -.046 .152 -.046 .152 .038 .334 .038 .334 .053 -.334 .053 -.334 .038 .134 .038 .134 -.0295 -.334 -.0295|.018 .054 .134 -.152 .165 -.152 .165 .046 .134 .046|-
deck case rib-bell O@plush-lining|.018 .054 -.338 -.1185 .021 -.1185 .021 -.0425 .009 -.0425 .009 -.107 -.338 -.107|.018 .054 .01 -.116 .028 -.116 .028 -.046 .01 -.046|-|-
deck case rib-long O@plush-lining|.018 .054 -.338 .093 .338 .093 .338 .105 -.338 .105|-|-|-
strip boot boot-rail O|.0225 .026 .062 .0085 .338 .0085|.0235 .028 .066 .0125 .172 .0125 .182 .0205 .335 .0205 .345 .0125 .38 .0125|.024 .034 .11 .028 .36 .028|-
pads boot boot-cup C|.0255 .029 .0125 .188 -.004 .24 .004 .3 -.002|-|-|-
pads boot finger-cup C|-.0275 -.0225 .012 .088 0 .31 0|-|-|-
strip boot-key pancake C|-.002 .004 -.051 .006 -.0415 .0155 -.0285 .0155 -.019 .006 -.017 .005 .008 .005|-.001 .006 -.055 .009 -.045 .019 -.025 .019 -.015 .009 .012 .009|-|-
strip wing wing-rail O|.0135 .0195 .072 .007 .476 .007|.0145 .0215 .07 .0145 .476 .0135|-|-
pads wing thumb-cup C|.019 .0225 .0105 .088 -.002 .117 .002 .146 -.002 .458 0|-|-|-
pads wing finger-hole D@maple-worn|-.0272 -.0255 .0075 .236 -.003 .279 0 .322 .003|-|-|-
strip long long-rail O|.0185 .023 .058 .0075 .522 .0075|.0185 .025 .056 .0165 .126 .0165 .136 .0125 .356 .0125 .366 .0185 .526 .0185|-|-
strip long long-keys C|-|-|.02 .032 .055 .0225 .53 .0225|-
pads long long-cup C|.0225 .027 .0125 .076 -.003 .108 .003 .4 0 .498 0|-|-|-
strip long-key low-d C|-.002 .004 -.152 .0045 -.146 .0105 -.134 .0105 -.128 .0045 -.063 .0045 -.0555 .0125 -.0445 .0125 -.037 .0045 .007 .0045|0 .006 -.158 .007 -.15 .0145 -.13 .0145 -.122 .008 -.07 .008 -.06 .0175 -.04 .0175 -.03 .008 .01 .008|-|-
horn bell bell-horn H@maple-varnished|.0075 0 .0242 .1 .0236 .315 .0285|.0085 0 .0245 .1 .0245 .31 .0285|.01 0 .0245 .295 .0285|-
horn bell bell-ring O@plastic-ring-yellowed|.011 .315 .031 .34 .031|.0115 .31 .031 .34 .031|.0125 .295 .031 .34 .031|-
strip bell bell-rail O|.0225 .0265 .004 .006 .1 .006|-|-|-
pads bell bell-cup C|.0225 .0285 .015 .105 0|.0225 .0305 .0185 .105 0|-|-
""")
s.finish(
    ["A bassoon rests in four long hulls in its open case: the crook glows as a cyan question mark in its corner, cyan cups run along holo rails over the joints, the boot wears a cyan cap and the bell opens as a horn with a holo ring.",
     "Ein Fagott ruht in vier langen Rümpfen in seinem offenen Koffer: Der S-Bogen leuchtet als zyanblaues Fragezeichen in seiner Ecke, zyanblaue Deckel laufen auf Holo-Schienen über die Teile, der Stiefel trägt eine zyanblaue Kappe, und das Schallstück öffnet sich als Horn mit Holo-Ring.",
     "A tray of 700 by 340 mm and 90 mm height, the lid leaning 10 degrees back behind it to 0.43 m; long joint 585 mm, wing 480 mm, boot 445 mm and 64 mm wide, bell 340 mm; assembled, a slim double tube of 1.34 m.",
     "Eine Wanne von 700 mal 340 mm und 90 mm Höhe, dahinter der um 10 Grad zurückgelehnte Deckel bis 0,43 m; Bassröhre 585 mm, Flügel 480 mm, Stiefel 445 mm lang und 64 mm breit, Schallstück 340 mm; zusammengesetzt ein schlankes Doppelrohr von 1,34 m."],
    [["Tray as one chamfered U with separate front and back walls, holo ribs around the beds, lid lining as three visor cushions; every joint an octagonal turning with a holo rail and cyan cups, the wing with its faceted swelling and three finger holes, low E plate and low D key as paddles on their own axes; worn-through varnish as holo sleeves around boot and long joint, seen from above in the case, scuffed corners and sticker ghost as holo plates, the depot sticker in cyan, the cloth tape on the handle as the one magenta mark.",
      "Wanne als ein gefastes U mit eigener Vorder- und Rückwand, Holo-Rippen um die Betten, Deckelfutter als drei Visierpolster; jedes Teil eine achteckige Drehform mit Holo-Schiene und zyanblauen Deckeln, der Flügel mit facettierter Verdickung und drei Grifflöchern, Tief-E-Platte und Tief-D-Klappe als Paddel auf eigenen Achsen; durchgegriffener Lack als Holo-Manschetten um Stiefel und Bassröhre, im Koffer von oben sichtbar, abgestossene Ecken und Aufkleberschatten als Holo-Platten, der Lageraufkleber in Zyan, das Gewebeband am Griff als einzige Magentamarke.",
      "Case hinges, key rods as single wires, posts and saddles, the sockets in the boot, four of the smaller keys, the bores of boot, wing and long joint.",
      "Kofferscharniere, Klappenachsen als einzelne Drähte, Böckchen und Sättel, die Zapfenlöcher im Stiefel, vier der kleineren Klappen, die Bohrungen von Stiefel, Flügel und Bassröhre."],
     ["Walls 16 mm, one rib frame around the boot and a short one before the bell, two lining cushions; the keywork one holo band of 25 to 41 mm per joint, the two moving keys as large cyan paddles, the worn varnish one holo sleeve each on boot and long joint, crook 22 mm wide.",
      "Wände 16 mm, ein Rippenrahmen um den Stiefel und eine kurze Rippe vor dem Schallstück, zwei Futterpolster; die Mechanik je Teil ein Holo-Band von 25 bis 41 mm, die beiden beweglichen Klappen als grosse zyanblaue Paddel, der durchgegriffene Lack je eine Holo-Manschette an Stiefel und Bassröhre, der S-Bogen 22 mm breit.",
      "Single cups, finger holes, metal bands of boot and wing, sticker ghost, right corner scuff, hasps, strap hook and boot eye.",
      "Einzelne Deckel, Grifflöcher, Metallbänder an Stiefel und Flügel, Aufkleberschatten, rechte Eckabnutzung, Überfallen, Gurthaken und Stiefelöse."],
     ["Open tray with 18 to 22 mm walls and one cross rib that parts the joints from the crook; long joint under one cyan key plate, boot with cyan cap and holo plate, wing as one bulged turning, bell as an open horn, crook 32 mm wide, handle as a solid lug with its magenta tape, one latch.",
      "Offene Wanne mit 18 bis 22 mm dicken Wänden und einer Querrippe, die die Teile vom S-Bogen trennt; Bassröhre unter einer zyanblauen Klappenplatte, Stiefel mit zyanblauer Kappe und Holo-Platte, Flügel als eine gebauchte Drehform, Schallstück als offenes Horn, S-Bogen 32 mm breit, Griff als voller Ansatz mit Magentaband, ein Verschluss.",
      "Tenons, moving keys, long ribs of the bed, sticker, worn varnish, corner scuffs on the front wall.",
      "Zapfen, bewegliche Klappen, Längsrippen des Betts, Aufkleber, abgegriffener Lack, Eckabnutzung an der Vorderwand."],
     ["A chamfered slab with a raised back edge and a leaning lid with its visor field; the four joints are staggered bars of 60 mm with dark gaps between them, bell and wing in lit blue, the long joint in the holo of its keys and the boot in the holo of its worn-through varnish, the crook one cyan hook of 60 mm beside them, one cyan latch light in front.",
      "Eine gefaste Platte mit erhöhter Hinterkante und zurückgelehntem Deckel mit Visierfeld; die vier Teile sind gestaffelte Balken von 60 mm mit dunklen Fugen dazwischen, Schallstück und Flügel in belichtetem Blau, die Bassröhre im Holo ihrer Klappen und der Stiefel im Holo seines durchgegriffenen Lacks, daneben der S-Bogen als ein zyanblauer Haken von 60 mm, vorn ein zyanblaues Verschlusslicht.",
      "The inside of the tray, keywork, bell ring and mouth, seat strap, handle tape, all other traces of wear.",
      "Das Innere der Wanne, Mechanik, Ring und Öffnung des Schallstücks, Sitzgurt, Griffband, alle übrigen Gebrauchsspuren."]])
fine_lines(s, {50: 0.08, 100: 0.07, 200: 0.055, 500: 0.035}, {50: 0.08, 100: 0.07, 200: 0.06, 500: 0.03})
paint_order(s)
