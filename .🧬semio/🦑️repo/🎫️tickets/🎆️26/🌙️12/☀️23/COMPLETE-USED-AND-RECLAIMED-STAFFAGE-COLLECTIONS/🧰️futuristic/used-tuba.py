"""🎺 A tuba stands on its bell in its open bag: the flare is the one big cyan light, the dented bow carries the magenta chevron, the flap on the floor keeps the tuba's pressed shadow.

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


def tubes(plant, design):
    """🎷 `pipe` (u0 u1 v w r) is an octagonal tube beside the axis of its bone, `shell` (wall, then u r pairs) the open octagonal body of a horn about it, `horn` (wall, then u r pairs) its drawing: the funnel seen into from the mouth, so whatever sits in its throat is painted over it."""
    for line in design.strip().splitlines():
        label, *cells = line.split("|")
        kind, bone, name, finish = label.split()
        tone, _, material = finish.partition("@")
        for sheet, cell in zip(plant.sheets, cells, strict=True):
            if cell.strip() == "-":
                continue
            values = list(map(float, cell.split()))
            swatch, mat = TONES[tone], material or None
            if kind == "pipe":
                u0, u1, v, w, r = values
                sheet.bar(bone, name, swatch, octa(v, w, r), u0, u1, role="body", mat=mat)
                continue
            wall, *pairs = values
            steps = list(zip(pairs[::2], pairs[1::2]))
            if kind == "horn":
                inner = [[u, r - wall * (r / steps[1][1] if i == 0 else 1)] for i, (u, r) in enumerate(steps)]
                inner[0][0] += 0.0005
                half = [[steps[0][0], 0]] + [[u, r] for u, r in steps] + inner[::-1] + [[inner[0][0], 0]]
                order = sheet._order(bone, [[u, a, b] for u, r in steps for a in (-r, r) for b in (-r, r)], 0)
                sheet._shape(bone, name, swatch, "body", order, {"kind": "poly", "points": [[r4(u), r4(r)] for u, r in half], "closed": True, "solid": {"kind": "revolved", "axisBone": bone, "axis": "u", "axisX": 0.0, "axisZ": 0.0, "mirror": True}})
                continue
            for i, ((u0, r0), (u1, r1)) in enumerate(zip(steps, steps[1:])):
                ring = lambda r: [[r4(a), r4(b)] for a, b in octa(0, 0, r)]
                sheet._solid(bone, f"{name}-{i}" if i else name, swatch, mat, "body", {"kind": "extrude", "plane": "yz", "profile": ring(r1), "holes": [ring(r1 - wall)[::-1]], "from": u0, "to": u1, "taperTo": [r4(r0 / r1), 1]})
            sheet._order(bone, [[u, a, b] for u, r in steps for a in (-r, r) for b in (-r, r)], 0)


s = Plant("used-tuba", "nylon-padded", "brass-lacquer", "🪑️objects")
s.cut("""
sail bag back-panel D|.215 .235 -.24 0 .285 0 .285 .93 .22 .995 -.04 .995 -.105 .90 -.105 .50 -.24 .22|.215 .235 -.24 0 .285 0 .285 .93 .22 .995 -.04 .995 -.105 .90 -.105 .50 -.24 .22|.205 .235 -.24 0 .285 0 .285 .93 .22 .995 -.04 .995 -.105 .90 -.105 .50 -.24 .22|.185 .235 -.24 0 .285 0 .285 .92 .21 .995 -.03 .995 -.105 .89 -.105 .50 -.24 .22
sail bag wall-base H|-.215 .215 -.24 0 .285 0 .285 .02 -.24 .02|-|-|-
sail bag wall-handle H|-.215 .215 .265 .02 .285 .02 .285 .93 .265 .922|-.215 .215 -.24 0 .285 0 .285 .93 .259 .919 .259 .026 -.24 .026|-.215 .205 -.24 0 .285 0 .285 .93 .253 .917 .253 .03 -.24 .03|-.215 .185 -.24 0 .285 0 .285 .92 .21 .995 .09 .995 .09 .945 .19 .945 .235 .90 .235 .04 -.24 .04
sail bag wall-crown L|-.215 .215 .285 .93 .22 .995 -.04 .995 -.105 .90 -.085 .894 -.03 .975 .212 .975 .265 .922|-.215 .215 .285 .93 .22 .995 -.04 .995 -.105 .90 -.079 .892 -.026 .969 .209 .969 .259 .919|-.215 .205 .285 .93 .22 .995 -.04 .995 -.105 .90 -.075 .89 -.024 .965 .205 .965 .253 .917|-
sail bag wall-bell-top H|-.215 .215 -.105 .90 -.105 .50 -.085 .496 -.085 .894|-.215 .215 -.105 .90 -.105 .50 -.24 .22 -.24 .026 -.216 .026 -.216 .214 -.079 .494 -.079 .892|-.215 .205 -.105 .90 -.105 .50 -.24 .22 -.24 .03 -.214 .03 -.214 .213 -.075 .492 -.075 .89|-.215 .185 -.24 .04 -.21 .04 -.21 .21 -.06 .49 -.06 .87 -.01 .945 .09 .945 .09 .995 -.03 .995 -.105 .89 -.105 .50 -.24 .22
sail bag wall-slope L|-.215 .215 -.105 .50 -.24 .22 -.22 .216 -.085 .496|-|-|-
sail bag wall-bell-low H|-.215 .215 -.24 .02 -.22 .02 -.22 .216 -.24 .22|-|-|-
sail bag handle D@webbing|-.0125 .0125 .285 .42 .325 .445 .325 .555 .285 .58 .285 .56 .31 .543 .31 .457 .285 .44|-.015 .015 .285 .415 .305 .415 .325 .435 .325 .565 .305 .585 .285 .585|-.025 .025 .285 .42 .305 .42 .325 .44 .325 .56 .305 .58 .285 .58|-.0375 .0375 .275 .4625 .305 .4625 .325 .4825 .325 .5175 .305 .5375 .275 .5375
sail bag strap-1 H@webbing|.235 .243 -.045 .20 .005 .20 .005 .88 -.045 .88|.235 .25 -.045 .20 .005 .20 .005 .88 -.045 .88|-|-
sail bag strap-2 H@webbing|.235 .243 .095 .20 .145 .20 .145 .88 .095 .88|.235 .25 .095 .20 .145 .20 .145 .88 .095 .88|-|-
sail bag buckle-1 C@buckle-plastic|.243 .251 -.05 .31 -.04 .30 0 .30 .01 .31 .01 .33 0 .34 -.04 .34 -.05 .33|-|-|-
sail bag buckle-2 C@buckle-plastic|.243 .251 .09 .31 .10 .30 .14 .30 .15 .31 .15 .33 .14 .34 .10 .34 .09 .33|-|-|-
cross bag repair-patch C@nylon-worn|-.0275 -.0245 -.38 -.09 -.36 -.11 -.26 -.11 -.24 -.09 -.24 .01 -.26 .03 -.36 .03 -.38 .01|-.0275 -.0195 -.39 -.09 -.36 -.12 -.26 -.12 -.23 -.09 -.23 .01 -.26 .04 -.36 .04 -.39 .01|-.0275 -.0125 -.40 -.09 -.36 -.13 -.26 -.13 -.22 -.09 -.22 .01 -.26 .05 -.36 .05 -.40 .01|-
sail bag base-scuff O@nylon-worn|.235 .238 -.20 0 .25 0 .25 .045 .235 .06 -.185 .06 -.20 .045|.235 .245 -.20 0 .25 0 .25 .05 .23 .07 -.18 .07 -.20 .05|-|-
sail bag pocket-tray L|-.064 .064 -.185 .65 -.185 .572 -.173 .56 -.105 .56 -.105 .568 -.17 .568 -.177 .575 -.177 .65|-.062 .062 -.185 .65 -.185 .575 -.17 .56 -.105 .56 -.105 .572 -.164 .572 -.173 .581 -.173 .65|-.06 .06 -.185 .65 -.185 .55 -.105 .55 -.105 .565 -.168 .565 -.168 .65|-
sail bag pocket-near L|-.07 -.062 -.185 .65 -.185 .572 -.173 .56 -.105 .56 -.105 .65|-.07 -.058 -.185 .65 -.185 .575 -.17 .56 -.105 .56 -.105 .65|-.07 -.053 -.185 .65 -.185 .55 -.105 .55 -.105 .65|-
sail bag pocket-far L|.062 .07 -.185 .65 -.185 .572 -.173 .56 -.105 .56 -.105 .65|.058 .07 -.185 .65 -.185 .575 -.17 .56 -.105 .56 -.105 .65|.053 .07 -.185 .65 -.185 .55 -.105 .55 -.105 .65|-
slab flap flap-shell H|.006 .02 .285 0 .285 .91 .22 .975 -.04 .975 -.105 .88 -.105 .48 -.24 .20 -.24 0|.004 .02 .285 0 .285 .91 .22 .975 -.04 .975 -.105 .88 -.105 .48 -.24 .20 -.24 0|0 .02 .285 0 .285 .91 .22 .975 -.04 .975 -.105 .88 -.105 .48 -.24 .20 -.24 0|-.01 .02 .285 0 .285 .90 .21 .975 -.03 .975 -.105 .87 -.105 .48 -.24 .20 -.24 0
slab flap flap-lining V|0 .006 .255 .03 .255 .898 .208 .945 -.024 .945 -.075 .87 -.075 .473 -.21 .193 -.21 .03|-.006 .004 .25 .035 .25 .895 .205 .94 -.022 .94 -.07 .868 -.07 .472 -.205 .192 -.205 .035|-|-
slab flap plush-pressed O@nylon-worn|-.003 0 -.17 .05 .17 .05 .10 .12 .06 .25 .06 .76 .10 .82 .15 .82 .168 .79 .168 .27 .245 .27 .245 .85 .17 .925 .02 .925 -.056 .85 -.056 .25 -.10 .12|-.012 -.006 -.17 .06 .17 .06 .09 .14 .06 .26 .06 .76 .09 .80 .14 .80 .165 .77 .165 .28 .24 .28 .24 .84 .16 .92 .02 .92 -.055 .845 -.055 .26 -.09 .14|-.014 0 -.18 .06 .19 .06 .08 .18 .06 .74 .15 .74 .15 .30 .235 .30 .235 .84 .16 .915 .01 .915 -.055 .835 -.055 .25|-.025 -.01 -.17 .07 .225 .07 .225 .86 .16 .915 .02 .915 -.045 .84 -.045 .46 -.17 .20
turn bell bell-stack O|1 .15 .056 .36 .056 .70 .075 .80 .096|1 .15 .056 .40 .058 .80 .096|1 .15 .056 .45 .060 .80 .096|1 .15 .056 .76 .09
turn bell bell-throat D|1 .801 .084 .807 .084|1 .801 .080 .809 .080|1 .842 .098 .852 .098|1 .875 .108 .889 .108
turn bell ferrule-bell L@nickel-silver|1 .347 .061 .363 .061|1 .34 .064 .365 .064|-|-
turn bell ferrule-bow-bell L@nickel-silver|1 .149 .061 .165 .061|-|-|-
slab tuba bow-core O|-.034 .034 .1565 -.156 .092 -.156 0 -.064 0 .070 .022 .0917 .062 .097 .068 .137 .088 .157 .1565 .157 .1565 .063 .1345 .063 .1035 .036 .1035 -.017 .1345 -.044 .1565 -.044|-.034 .034 .1565 -.156 .092 -.156 0 -.064 0 .062 .016 .078 .068 .090 .078 .141 .094 .157 .1565 .157 .1565 .063 .1345 .063 .1035 .036 .1035 -.017 .1345 -.044 .1565 -.044|-.045 .045 .1565 -.156 .085 -.156 0 -.071 0 .050 .014 .064 .070 .088 .092 .143 .106 .157 .1565 .157 .1565 .065 .1385 .065 .1035 .030 .1035 -.009 .1385 -.044 .1565 -.044|-
slab tuba bow-face O|-.055 .055 .1565 -.138 .098 -.138 .016 -.056 .016 .050 .022 .056 .098 .062 .104 .140 .1565 .140 .1565 .077 .129 .077 .0885 .042 .0885 -.022 .129 -.059 .1565 -.059|-.055 .055 .1565 -.138 .098 -.138 .016 -.056 .016 .036 .026 .046 .098 .068 .112 .140 .1565 .140 .1565 .077 .129 .077 .0885 .042 .0885 -.022 .129 -.059 .1565 -.059|-|-
slab tuba bow-guard L@nickel-silver|-.058 .058 -.002 -.060 -.002 .056 .008 .062 .026 .050 .026 -.052 .010 -.070|-.058 .058 -.002 -.060 -.002 .044 .008 .048 .032 .036 .032 -.046 .010 -.070|-|-
slab tuba bow-dent M@brass-worn|-.060 .060 .022 .0917 .062 .097 .068 .137 .092 .157 .089 .070 .006 .066|-.064 .064 .016 .078 .068 .090 .078 .141 .106 .160 .101 .058 .004 .048|-.066 .066 .014 .064 .070 .088 .092 .143 .134 .160 .108 .050 .002 .014|-
slab tuba top-bow O|-.024 .024 .69 .147 .735 .147 .772 .110 .772 .017 .735 -.019 .69 -.019 .69 .049 .700 .052 .700 .070 .69 .073|-.034 .034 .69 .148 .735 .148 .772 .111 .772 .017 .735 -.019 .69 -.019 .69 .047 .702 .052 .702 .070 .69 .074|-.036 .036 .60 .152 .735 .152 .773 .112 .773 .017 .735 -.021 .60 -.021 .60 .045 .69 .045 .70 .055 .70 .064 .69 .074 .60 .074|-
slab tuba top-bow-face O|-.036 .036 .69 .136 .730 .136 .761 .105 .761 .022 .730 -.008 .69 -.008 .69 .038 .711 .042 .711 .080 .69 .084|-|-|-
slab tuba cross-bow L|-.029 .119 .325 .0038 .325 .0262 .3408 .042 .3632 .042 .379 .0262 .379 .0038 .3632 -.012 .3408 -.012|-.029 .119 .324 .0034 .324 .0266 .3404 .043 .3636 .043 .380 .0266 .380 .0034 .3636 -.013 .3404 -.013|-.030 .075 .322 .003 .322 .027 .340 .045 .364 .045 .382 .027 .382 .003 .364 -.015 .340 -.015|-
slab tuba small-bow L|.083 .107 .275 -.0665 .241 -.0665 .1935 -.019 .1935 .049 .241 .0965 .275 .0965 .275 .073 .251 .073 .217 .039 .217 -.009 .251 -.043 .275 -.043|.0825 .1075 .285 -.068 .241 -.068 .193 -.020 .193 .050 .241 .098 .52 .098 .52 .073 .251 .073 .218 .040 .218 -.010 .251 -.043 .285 -.043|-|-
slab main-slide main-crook O|-.014 .014 -.05 -.049 .028 -.049 .049 -.028 .049 .028 .028 .049 -.05 .049 -.05 .022 .014 .022 .022 .014 .022 -.014 .014 -.022 -.05 -.022|-.016 .016 -.05 -.050 .028 -.050 .049 -.029 .049 .029 .028 .050 -.05 .050 -.05 .022 .012 .022 .020 .014 .020 -.014 .012 -.022 -.05 -.022|-|-
slab tuba front-loop L|-|-|.070 .120 .33 -.012 .53 -.012 .567 .025 .567 .070 .53 .107 .235 .107 .193 .065 .193 -.028 .235 -.070 .28 -.070 .28 -.028 .252 -.028 .235 -.011 .235 .048 .254 .067 .51 .067 .525 .054 .525 .041 .513 .030 .33 .030|-
slab tuba leadpipe L|-.120 .104 .591 .0588 .591 .0662 .5963 .0715 .6037 .0715 .609 .0662 .609 .0588 .6037 .0535 .5963 .0535|-.125 .1065 .590 .0575 .590 .0675 .595 .0725 .605 .0725 .610 .0675 .610 .0575 .605 .0525 .595 .0525|-.125 .110 .587 .05 .587 .075 .613 .075 .613 .05|-
slab tuba leadpipe-front L|.086 .104 .591 .0715 .609 .0715 .609 -.037 .583 -.064 .525 -.064 .525 -.046 .576 -.046 .591 -.031|.0835 .1065 .588 .0725 .611 .0725 .611 -.038 .583 -.066 .50 -.066 .50 -.043 .573 -.043 .588 -.028|.080 .110 .585 .075 .614 .075 .614 -.036 .580 -.070 .50 -.070 .50 -.040 .568 -.040 .585 -.023|-
slab tuba receiver H@nickel-silver|-.127 -.091 .588 .0575 .588 .0675 .595 .0745 .605 .0745 .612 .0675 .612 .0575 .605 .0505 .595 .0505|-|-|-
slab tuba leadpipe-wear C@brass-worn|-.085 -.045 .5895 .0575 .5895 .0675 .595 .073 .605 .073 .6105 .0675 .6105 .0575 .605 .052 .595 .052|-|-|-
facet tuba bell-brace-1 H@nickel-silver|-.046 -.012 .412 -.0065 .428 -.0065 .428 .0065 .412 .0065|-|-|-
facet tuba bell-brace-2 H@nickel-silver|-.040 -.012 .552 -.0065 .568 -.0065 .568 .0065 .552 .0065|-|-|-
turn valve-1 casing-1 H@nickel-silver|1 -.034 .0245 .031 .0245|1 -.036 .0255 .030 .0255|-|-
turn valve-2 casing-2 H@nickel-silver|1 -.034 .0245 .031 .0245|1 -.036 .0255 .030 .0255|-|-
turn valve-3 casing-3 H@nickel-silver|1 -.034 .0245 .031 .0245|1 -.036 .0255 .030 .0255|-|-
turn valve-4 casing-4 H@nickel-silver|1 -.034 .0245 .031 .0245|1 -.036 .0255 .030 .0255|-|-
turn valve-1 cap-1 C@nickel-silver|-|1 .030 .015 .040 .015|-|-
turn valve-2 cap-2 C@nickel-silver|-|1 .030 .015 .040 .015|-|-
turn valve-3 cap-3 C@nickel-silver|-|1 .030 .015 .040 .015|-|-
turn valve-4 cap-4 C@nickel-silver|-|1 .030 .015 .040 .015|-|-
cross rotor-1 stop-1 C@nickel-silver|0 .008 -.004 .021 .004 .021 .011 .007 .011 -.005 .005 -.011 -.005 -.011 -.011 -.005 -.011 .007|-|-|-
cross rotor-2 stop-2 C@nickel-silver|0 .008 -.004 .021 .004 .021 .011 .007 .011 -.005 .005 -.011 -.005 -.011 -.011 -.005 -.011 .007|-|-|-
cross rotor-3 stop-3 C@nickel-silver|0 .008 -.004 .021 .004 .021 .011 .007 .011 -.005 .005 -.011 -.005 -.011 -.011 -.005 -.011 .007|-|-|-
cross rotor-4 stop-4 C@nickel-silver|0 .008 -.004 .021 .004 .021 .011 .007 .011 -.005 .005 -.011 -.005 -.011 -.011 -.005 -.011 .007|-|-|-
slab lever-1 lever-1 D@nickel-silver|-.005 .005 -.078 -.006 -.073 -.011 -.030 -.011 -.008 -.005 .046 .025 .046 .035 -.008 .005 -.030 .011 -.073 .011 -.078 .006|-.0125 -.003 -.078 -.012 -.022 -.012 -.008 -.007 .052 .018 .052 .032 -.010 .007 -.022 .012 -.078 .012|-|-
slab lever-2 lever-2 D@nickel-silver|-.005 .005 -.078 -.006 -.073 -.011 -.030 -.011 -.008 -.005 .046 -.004 .046 .006 -.008 .005 -.030 .011 -.073 .011 -.078 .006|-.0125 -.003 -.078 -.012 -.022 -.012 -.008 -.007 .052 -.006 .052 .008 -.010 .007 -.022 .012 -.078 .012|-|-
slab lever-3 lever-3 D@nickel-silver|-.005 .005 -.078 -.006 -.073 -.011 -.030 -.011 -.008 -.005 .046 -.033 .046 -.023 -.008 .005 -.030 .011 -.073 .011 -.078 .006|-.0125 -.003 -.078 -.012 -.022 -.012 -.008 -.007 .052 -.034 .052 -.020 -.010 .007 -.022 .012 -.078 .012|-|-
slab lever-4 lever-4 D@nickel-silver|-.005 .005 -.078 -.006 -.073 -.011 -.030 -.011 -.008 -.005 .046 -.062 .046 -.052 -.008 .005 -.030 .011 -.073 .011 -.078 .006|-.0125 -.003 -.078 -.012 -.022 -.012 -.008 -.007 .052 -.063 .052 -.049 -.010 .007 -.022 .012 -.078 .012|-|-
slab slide-1 crook-1 L|-.011 .011 -.062 -.0235 .013 -.0235 .025 -.0115 .025 .0115 .013 .0235 -.062 .0235 -.062 .006 .004 .006 .004 -.006 -.062 -.006|-.012 .012 -.062 -.022 .012 -.022 .026 -.008 .026 .008 .012 .022 -.062 .022|-|-
slab slide-2 crook-2 L|-.011 .011 -.037 -.0235 .013 -.0235 .025 -.0115 .025 .0115 .013 .0235 -.037 .0235 -.037 .006 .004 .006 .004 -.006 -.037 -.006|-.012 .012 -.037 -.022 .012 -.022 .026 -.008 .026 .008 .012 .022 -.037 .022|-|-
slab slide-3 crook-3 L|-.011 .011 -.072 -.0235 .013 -.0235 .025 -.0115 .025 .0115 .013 .0235 -.072 .0235 -.072 .006 .004 .006 .004 -.006 -.072 -.006|-.012 .012 -.072 -.022 .012 -.022 .026 -.008 .026 .008 .012 .022 -.072 .022|-|-
slab slide-4 crook-4 L|-.011 .011 -.072 -.0235 .013 -.0235 .025 -.0115 .025 .0115 .013 .0235 -.072 .0235 -.072 .006 .004 .006 .004 -.006 -.072 -.006|-.012 .012 -.072 -.022 .012 -.022 .026 -.008 .026 .008 .012 .022 -.072 .022|-|-
slab tuba valve-block H@nickel-silver|-|-|.060 .126 .275 -.070 .29 -.085 .485 -.085 .50 -.070 .50 -.030 .485 -.015 .29 -.015 .275 -.030|-
slab tuba valve-light C@nickel-silver|-|-|.126 .138 .30 -.066 .475 -.066 .475 -.034 .30 -.034|-
slab tuba lever-plate D@nickel-silver|-|-|.122 .137 .345 -.015 .46 -.015 .46 .075 .445 .09 .36 .09 .345 .075|-
slab tuba slide-deck L|-|-|.080 .110 .275 -.085 .275 -.148 .295 -.168 .39 -.168 .41 -.150 .50 -.150 .50 -.085|-
slab tuba body-loop O|-|-|-|-.050 .050 .34 -.156 .075 -.156 0 -.081 0 .082 .075 .157 .70 .157 .773 .084 .773 .028 .16 .028 .115 .008 .115 -.022 .15 -.044 .34 -.044
slab tuba valve-mass H@nickel-silver|-|-|-|.030 .135 .27 -.10 .30 -.13 .47 -.13 .50 -.10 .50 .06 .47 .09 .30 .09 .27 .06
turn mouthpiece mouthpiece C@silver-plate|1 0 .0070 .05 .0100 .085 .0235|1 0 .0125 .045 .0125 .085 .0235|1 0 .014 .085 .0235|-
turn stand stand-base D@steel-coated|1 0 .14 .008 .14 .016 .130|1 0 .14 .020 .14|1 0 .14 .040 .14|1 0 .14 .075 .14
turn stand stand-hub H@steel-coated|1 .016 .028 .042 .020|-|-|-
turn stand stand-column H@steel-coated|1 .042 .0145 .34 .0145|1 .020 .0145 .575 .0145|1 .040 .0225 .555 .0225|1 .075 .0375 .513 .0375
turn stand stand-rod L@steel-coated|1 .34 .0105 .578 .0105|-|-|-
turn stand stand-clamp D@steel-coated|1 .318 .022 .356 .022|1 .315 .027 .355 .027|-|-
facet stand stand-screw C@steel-coated|-.007 .007 .330 .018 .330 .046 .344 .046 .344 .018|-|-|-
facet stand stand-cradle D@steel-coated|-.04 .04 .576 -.056 .576 .056 .590 .070 .648 .070 .648 .058 .598 .058 .588 .048 .588 -.048 .598 -.058 .648 -.058 .648 -.070 .590 -.070|-.04 .04 .571 -.053 .571 .053 .591 .073 .648 .073 .648 .056 .600 .056 .588 .044 .588 -.044 .600 -.056 .648 -.056 .648 -.073 .591 -.073|-.04 .04 .548 -.050 .548 .050 .568 .075 .600 .075 .600 .058 .588 .046 .588 -.046 .600 -.058 .600 -.075 .568 -.075|-.075 .075 .513 -.075 .513 .075 .588 .075 .588 -.075
""")
tubes(s, """
shell bell bell-flare C|.010 .80 .096 .88 .134 .925 .176 .944 .206|.014 .80 .096 .89 .141 .95 .213|.020 .80 .096 .90 .148 .95 .213|.030 .76 .09 .89 .145 .95 .213
horn bell bell-flare C|.010 .80 .096 .88 .134 .925 .176 .944 .206 .95 .213|.014 .80 .096 .89 .141 .95 .213|.020 .80 .096 .90 .148 .95 .213|.030 .76 .09 .89 .145 .95 .213
shell bell bell-rim C@brass-worn|.010 .944 .206 .95 .213|-|-|-
pipe tuba outer-branch-low O|.1565 .44 0 .11 .046|.1565 .43 0 .11 .046|.1565 .41 0 .11 .046|-
pipe tuba outer-branch-wear C@brass-worn|.44 .60 0 .11 .0425|.43 .60 0 .11 .043|.41 .60 0 .11 .044|-
pipe tuba outer-branch-top O|.60 .69 0 .11 .038|.60 .69 0 .11 .038|-|-
pipe tuba ferrule-bow-outer L@nickel-silver|.149 .165 0 .11 .050|-|-|-
pipe tuba ferrule-top-outer L@nickel-silver|.682 .698 0 .11 .041|-|-|-
pipe tuba ferrule-top-inner L@nickel-silver|.682 .698 0 .015 .038|-|-|-
pipe tuba inner-branch V|.365 .69 0 .015 .031|.365 .69 0 .015 .031|.365 .60 0 .015 .032|-
pipe tuba front-branch L|.365 .53 .095 .015 .019|.365 .53 .095 .015 .019|-|-
pipe tuba return-tube L|.275 .52 .095 .085 .012|-|-|-
pipe tuba valve-line L@nickel-silver|.275 .53 .095 -.055 .0115|-|-|-
pipe tuba lever-rod C@nickel-silver|.335 .467 .1355 .015 .0045|-|-|-
""")
s.finish(
    ["A tuba stands upside down on its bell in the open gig bag: octagonal tubes stacked in two layers, the bell flare as the one big cyan light, the dented bow marked by a magenta chevron.",
     "Eine Tuba steht kopfüber auf ihrem Schallbecher in der offenen Tasche: achteckige Rohre in zwei Ebenen, der Bechertrichter als das eine grosse zyanblaue Licht, der verbeulte Bogen mit einem Magentawinkel markiert.",
     "The tall cone over the 0.43 m flare, the fat U of bow and outer branch beside it, the column of four valve drums with paddles to one side and slides to the other; round it the bag that steps out along the bell, its flap flat on the floor, half a metre beside it the thin playing stand.",
     "Der hohe Konus über dem 0,43-m-Trichter, daneben das dicke U aus Bogen und Aussenast, die Säule der vier Ventiltrommeln mit Drückern zur einen und Zügen zur anderen Seite; darum die Tasche, die dem Becher folgend ausstellt, ihre Klappe flach am Boden, einen halben Meter daneben der dünne Spielständer."],
    [["Bag as a back plate and six wall plates in stepped navy, flap with lining and the tuba's shadow pressed into the plush; bows as two crossed chamfer plates, branches as octagonal tubes with nickel ferrules, bell as an open octagonal shell with a dark throat; valves as drums with cyan rotor arrows, slides as slotted U plates; the 11 mm dent cut 22 mm deep as a magenta chevron; bare brass, patch and buckles in cyan.",
      "Tasche als Rückplatte und sechs Wandplatten in gestuftem Marineblau, Klappe mit Futter und dem in den Plüsch gedrückten Schatten der Tuba; Bögen als zwei gekreuzte Fasenplatten, Äste als Achteckrohre mit Neusilberzwingen, Becher als offene Achteckschale mit dunklem Schlund; Ventile als Trommeln mit zyanblauen Wechselpfeilen, Züge als geschlitzte U-Platten; die 11-mm-Beule 22 mm tief als Magentawinkel geschnitten; blankes Messing, Flicken und Schnallen zyan.",
      "Zip, rod posts, leadpipe brace, slide stubs (part of the crooks), valve caps and bearing plates.",
      "Reissverschluss, Achsböcke, Mundrohrstütze, Zugstutzen (Teil der Bögen), Ventildeckel und Lagerplatten."],
     ["Bag walls as three shells of 26 mm; small bow and return tube one hook, slides as solid tongues, valves as drums with a cyan cap each, paddles 24 mm wide; dent chevron 25 mm wide.",
      "Taschenwände als drei Schalen von 26 mm; kleiner Bogen und Rücklaufrohr ein Haken, Züge als volle Zungen, Ventile als Trommeln mit je einer Zyankappe, Drücker 24 mm breit; Beulenwinkel 25 mm breit.",
      "Ferrules but one, braces, rotors, lever shaft, receiver, buckles, screw of the stand, bare rim and leadpipe.",
      "Zwingen bis auf eine, Stützen, Wechsel, Hebelachse, Mundstückaufnahme, Schnallen, Ständerschraube, blanker Rand und blankes Mundrohr."],
     ["Four valves as one block with a cyan strip, paddles one plate, slides one stepped deck, front tubing one open loop; the dark throat of the bell lifted to 0.85 m; bows as single plates; walls 30 mm, flap as one plate with the pressed shadow; stand column 45 mm.",
      "Vier Ventile als ein Block mit Zyanstreifen, Drücker eine Platte, Züge ein gestuftes Deck, vorderes Rohr eine offene Schleife; der dunkle Schlund des Bechers auf 0,85 m gehoben; Bögen als einzelne Platten; Wände 30 mm, Klappe als eine Platte mit gedrücktem Schatten; Ständersäule 45 mm.",
      "Straps, base scuff, flap lining, bow guard, single valves, levers and slides, main slide as a part of its own.",
      "Gurte, Bodenabrieb, Klappenfutter, Bogenschutz, einzelne Ventile, Hebel und Züge, Stimmzug als eigenes Teil."],
     ["Bag as back plate and two bracket walls of 40 to 50 mm, flap one plate, handle a 75 mm lug; bow, outer and inner branch one hook of 130 mm beside the cone, valves one mass, flare an open cyan funnel of 30 mm wall with the dark throat lifted to 0.88 m; stand as plate, post and head of 75 mm and more.",
      "Tasche als Rückplatte und zwei Winkelwände von 40 bis 50 mm, Klappe eine Platte, Griff eine 75-mm-Nase; Bogen, Aussen- und Innenast ein Haken von 130 mm neben dem Konus, Ventile eine Masse, Trichter ein offener Zyantrichter mit 30 mm Wand und auf 0,88 m gehobenem dunklem Schlund; Ständer als Platte, Pfosten und Kopf ab 75 mm.",
      "Pocket and mouthpiece, patch, dent, leadpipe, small tubing; the pressed shadow keeps only its outer outline.",
      "Mundstücktasche und Mundstück, Flicken, Beule, Mundrohr, kleine Rohre; der gedrückte Schatten behält nur seinen Aussenumriss."]])
fine_lines(s, {50: 0.08, 100: 0.08, 200: 0.06, 500: 0.04}, {50: 0.13, 100: 0.11, 200: 0.09, 500: 0.08})
paint_order(s)
