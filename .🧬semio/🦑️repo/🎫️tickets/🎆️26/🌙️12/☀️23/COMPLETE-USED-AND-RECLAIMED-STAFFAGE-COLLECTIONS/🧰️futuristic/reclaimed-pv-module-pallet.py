"""🔆 Twenty-four modules lie as a navy layer cake on a splayed pallet, tied by a glowing cyan cross; the loose one on top shows its pale back with cable loops of light and one magenta hot cell, and turned to the sun it lights its cell grid on folding landing legs.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order


def words(points):
    """🔡 Pairs as the words of a cell."""
    return " ".join(f"{round(n, 4):g}" for point in points for n in point)


def trace(half, *points):
    """➿ The closed band of one half width along a right-angled polyline (u, w)."""
    sides = ([], [])
    for i, (u, w) in enumerate(points):
        steps = [(b[0] - a[0], b[1] - a[1]) for a, b in (points[max(i - 1, 0):i + 1], points[i:i + 2]) if a != b] if 0 < i < len(points) - 1 else [(points[1][0] - u, points[1][1] - w) if i == 0 else (u - points[i - 1][0], w - points[i - 1][1])]
        normals = {(-(d[1] > 0) + (d[1] < 0), (d[0] > 0) - (d[0] < 0)) for d in steps}
        du, dw = (sum(n[axis] for n in normals) * half for axis in (0, 1))
        sides[0].append((u + du, w + dw))
        sides[1].append((u - du, w - dw))
    return words(sides[0] + sides[1][::-1])


def string(centre, half, spine, first, pitch, gap):
    """🔋 Twice ten cells hanging on one spine: a comb with ten teeth to either side."""
    side = [p for k in range(10) for p in ((first + k * pitch, half), (first + (k + 1) * pitch - gap, half), *(((first + (k + 1) * pitch - gap, spine), (first + (k + 1) * pitch, spine)) if k < 9 else ()))]
    return words([(u, centre + w) for u, w in side] + [(u, centre - w) for u, w in reversed(side)])


def cells(bar, neck, half, first, pitch, gap, rows, *columns):
    """🔲 A grid of cells as one plate: every column hangs with narrow ribbons on the collector bar (u0, u1) along the ridge."""
    points = [(bar[0], columns[0] - half), (bar[0], columns[-1] + half), (bar[1], columns[-1] + half)]
    for centre in reversed(columns):
        side = [(bar[1], neck), *(p for k in range(rows) for p in ((first + k * pitch, neck), (first + k * pitch, half), (first + (k + 1) * pitch - gap, half), *(((first + (k + 1) * pitch - gap, neck),) if k < rows - 1 else ())))]
        points += [(u, centre + w) for u, w in side] + [(u, centre - w) for u, w in reversed(side)]
    return words(points + [(bar[1], columns[0] - half)])


def scuff(end, side, y0, y1, along, across):
    """🩹 A rubbed band round the corner of one edge protector: `along` the long side, `across` the end face, 1.5 mm proud."""
    x, inward = (.0155, 1) if end == "rear" else (1.6845, -1)
    z = -1 if side == "near" else 1
    return f"{y0} {y1} " + words([(x + inward * u, z * w) for u, w in ((along, .5045), (.011, .5045), (0, .4935), (0, .5045 - across), (.0065, .5045 - across), (.0065, .491), (.014, .498), (along, .498))])


s = Plant("reclaimed-pv-module-pallet", "aluminium-anodised", "solar-glass", "🧱️components")
s.cut(f"""
sail pallet skid-near H@pallet-softwood|-.505 -.405 0 .008 .012 0 1.688 0 1.70 .008 1.70 .028 0 .028|-.505 -.395 0 .01 .02 0 1.68 0 1.70 .01 1.70 .035 0 .035|-|-
sail pallet skid-mid H@pallet-softwood|-.05 .05 0 .008 .012 0 1.688 0 1.70 .008 1.70 .028 0 .028|-.055 .055 0 .01 .02 0 1.68 0 1.70 .01 1.70 .035 0 .035|-|-
sail pallet skid-far H@pallet-softwood|.405 .505 0 .008 .012 0 1.688 0 1.70 .008 1.70 .028 0 .028|.395 .505 0 .01 .02 0 1.68 0 1.70 .01 1.70 .035 0 .035|-|-
sail pallet runner-near D@pallet-softwood|-.50 -.41 0 .028 .125 .028 .155 .106 .755 .106 .785 .028 .915 .028 .945 .106 1.545 .106 1.575 .028 1.70 .028 1.70 .122 0 .122|-.50 -.40 0 .035 .13 .035 .155 .106 .755 .106 .78 .035 .92 .035 .945 .106 1.545 .106 1.57 .035 1.70 .035 1.70 .115 0 .115|-.505 -.385 0 0 .13 0 .17 .09 .74 .09 .78 0 .92 0 .96 .09 1.53 .09 1.57 0 1.70 0 1.70 .10 0 .10|-
sail pallet runner-mid D@pallet-softwood|-.045 .045 0 .028 .125 .028 .155 .106 .755 .106 .785 .028 .915 .028 .945 .106 1.545 .106 1.575 .028 1.70 .028 1.70 .122 0 .122|-.05 .05 0 .035 .13 .035 .155 .106 .755 .106 .78 .035 .92 .035 .945 .106 1.545 .106 1.57 .035 1.70 .035 1.70 .115 0 .115|-.06 .06 0 0 .13 0 .17 .09 .74 .09 .78 0 .92 0 .96 .09 1.53 .09 1.57 0 1.70 0 1.70 .10 0 .10|-
sail pallet runner-far D@pallet-softwood|.41 .50 0 .028 .125 .028 .155 .106 .755 .106 .785 .028 .915 .028 .945 .106 1.545 .106 1.575 .028 1.70 .028 1.70 .122 0 .122|.40 .50 0 .035 .13 .035 .155 .106 .755 .106 .78 .035 .92 .035 .945 .106 1.545 .106 1.57 .035 1.70 .035 1.70 .115 0 .115|.385 .505 0 0 .13 0 .17 .09 .74 .09 .78 0 .92 0 .96 .09 1.53 .09 1.57 0 1.70 0 1.70 .10 0 .10|-
sail pallet cross-rear D@pallet-softwood|-.498 .498 .004 .100 .150 .100 .150 .141 .004 .141|-|-|-
sail pallet cross-front D@pallet-softwood|-.498 .498 1.550 .100 1.696 .100 1.696 .141 1.550 .141|-|-|-
slab pallet deck-a L@pallet-softwood|-.022 0 0 -.495 .01 -.505 1.69 -.505 1.70 -.495 1.70 -.345 0 -.345|-|-|-
slab pallet deck-b H@pallet-softwood|-.022 0 0 -.293 1.70 -.293 1.70 -.134 0 -.134|-|-|-
slab pallet deck-c L@pallet-softwood|-.022 0 0 -.080 1.66 -.080 1.70 -.030 1.70 .080 0 .080|-|-|-
slab pallet deck-d H@pallet-softwood|-.022 0 0 .134 1.70 .134 1.70 .293 0 .293|-|-|-
slab pallet deck-e L@pallet-softwood|-.022 0 0 .345 1.70 .345 1.70 .495 1.69 .505 .01 .505 0 .495|-|-|-
slab pallet deck L@pallet-softwood|-|-.029 0 0 -.485 .02 -.505 1.68 -.505 1.70 -.485 1.70 .485 1.68 .505 .02 .505 0 .485|-.044 0 0 -.465 .04 -.505 1.66 -.505 1.70 -.465 1.70 .465 1.66 .505 .04 .505 0 .465|-
sail pallet base D@pallet-softwood|-|-|-|-.505 .505 0 0 .15 0 .20 .07 .73 .07 .78 0 .92 0 .97 .07 1.50 .07 1.55 0 1.70 0 1.70 .144 0 .144
slab stock core D@aluminium-anodised|0 .960 .012 -.485 1.638 -.485 1.638 .485 .012 .485|0 .960 .018 -.480 1.632 -.480 1.632 .480 .018 .480|0 .960 .008 -.450 .043 -.487 1.607 -.487 1.642 -.450 1.642 .450 1.607 .487 .043 .487 .008 .450|0 .96 0 -.44 .05 -.49 1.60 -.49 1.65 -.44 1.65 .44 1.60 .49 .05 .49 0 .44
slab stock layer-01 H|.001 .040 .002 -.468 .026 -.492 1.624 -.492 1.648 -.468 1.648 .468 1.624 .492 .026 .492 .002 .468|.001 .080 0 -.455 .04 -.495 1.61 -.495 1.65 -.455 1.65 .455 1.61 .495 .04 .495 0 .455|.001 .137 0 -.455 .04 -.495 1.61 -.495 1.65 -.455 1.65 .455 1.61 .495 .04 .495 0 .455|.001 .36 0 -.44 .055 -.495 1.595 -.495 1.65 -.44 1.65 .44 1.595 .495 .055 .495 0 .44
slab stock layer-03 H|.080 .120 .002 -.468 .026 -.492 1.624 -.492 1.648 -.468 1.648 .468 1.624 .492 .026 .492 .002 .468|-|-|-
slab stock layer-05 H|.160 .200 .002 -.468 .026 -.492 1.624 -.492 1.648 -.468 1.648 .468 1.624 .492 .026 .492 .002 .468|.160 .240 0 -.455 .04 -.495 1.61 -.495 1.65 -.455 1.65 .455 1.61 .495 .04 .495 0 .455|-|-
slab stock layer-07 H|.240 .280 .002 -.468 .026 -.492 1.624 -.492 1.648 -.468 1.648 .468 1.624 .492 .026 .492 .002 .468|-|.274 .411 0 -.455 .04 -.495 1.61 -.495 1.65 -.455 1.65 .455 1.61 .495 .04 .495 0 .455|-
slab stock layer-09 H|.320 .360 .002 -.468 .026 -.492 1.624 -.492 1.648 -.468 1.648 .468 1.624 .492 .026 .492 .002 .468|.320 .400 0 -.455 .04 -.495 1.61 -.495 1.65 -.455 1.65 .455 1.61 .495 .04 .495 0 .455|-|-
slab stock layer-11 H|.400 .440 .002 -.468 .026 -.492 1.624 -.492 1.648 -.468 1.648 .468 1.624 .492 .026 .492 .002 .468|-|-|-
slab stock layer-13 H|.480 .520 .002 -.468 .026 -.492 1.624 -.492 1.648 -.468 1.648 .468 1.624 .492 .026 .492 .002 .468|.480 .560 0 -.455 .04 -.495 1.61 -.495 1.65 -.455 1.65 .455 1.61 .495 .04 .495 0 .455|-|-
slab stock layer-15 H|.560 .600 .002 -.468 .026 -.492 1.624 -.492 1.648 -.468 1.648 .468 1.624 .492 .026 .492 .002 .468|-|.549 .686 0 -.455 .04 -.495 1.61 -.495 1.65 -.455 1.65 .455 1.61 .495 .04 .495 0 .455|-
slab stock layer-17 H|.640 .680 .002 -.468 .026 -.492 1.624 -.492 1.648 -.468 1.648 .468 1.624 .492 .026 .492 .002 .468|.640 .720 0 -.455 .04 -.495 1.61 -.495 1.65 -.455 1.65 .455 1.61 .495 .04 .495 0 .455|-|-
slab stock layer-19 H|.720 .760 .002 -.468 .026 -.492 1.624 -.492 1.648 -.468 1.648 .468 1.624 .492 .026 .492 .002 .468|-|-|-
slab stock layer-21 H|.800 .840 .002 -.468 .026 -.492 1.624 -.492 1.648 -.468 1.648 .468 1.624 .492 .026 .492 .002 .468|.800 .880 0 -.455 .04 -.495 1.61 -.495 1.65 -.455 1.65 .455 1.61 .495 .04 .495 0 .455|-|-
slab stock layer-23 H|.880 .920 .002 -.468 .026 -.492 1.624 -.492 1.648 -.468 1.648 .468 1.624 .492 .026 .492 .002 .468|-|.823 .920 0 -.455 .04 -.495 1.61 -.495 1.65 -.455 1.65 .455 1.61 .495 .04 .495 0 .455|-
slab stock top-string-a V@cell-encapsulant|.950 .9605 {string(-.312, .148, .022, .04, .157, .014)}|-|-|-
slab stock top-string-b V@cell-encapsulant|.950 .9605 {string(0, .148, .022, .04, .157, .014)}|-|-|-
slab stock top-string-c V@cell-encapsulant|.950 .9605 {string(.312, .148, .022, .04, .157, .014)}|-|-|-
slab protectors guard-rear-near L@solid-board|0 .96 .017 -.493 .027 -.503 .085 -.503 .085 -.488 .032 -.488 .032 -.43 .017 -.43|0 .96 .012 -.488 .027 -.503 .11 -.503 .11 -.475 .04 -.475 .04 -.40 .012 -.40|-|-
slab protectors guard-rear-far L@solid-board|0 .96 .017 .43 .032 .43 .032 .488 .085 .488 .085 .503 .027 .503 .017 .493|0 .96 .012 .40 .04 .40 .04 .475 .11 .475 .11 .503 .027 .503 .012 .488|-|-
slab protectors guard-front-near L@solid-board|.17 .96 1.615 -.503 1.673 -.503 1.683 -.493 1.683 -.43 1.668 -.43 1.668 -.488 1.615 -.488|0 .96 1.59 -.503 1.673 -.503 1.688 -.488 1.688 -.40 1.66 -.40 1.66 -.475 1.59 -.475|-|-
slab protectors guard-torn L@solid-board|0 .17 1.650 -.503 1.673 -.503 1.683 -.493 1.683 -.465 1.668 -.465 1.668 -.488 1.650 -.488|-|-|-
slab protectors guard-front-far L@solid-board|0 .96 1.615 .488 1.668 .488 1.668 .43 1.683 .43 1.683 .493 1.673 .503 1.615 .503|0 .96 1.59 .475 1.66 .475 1.66 .40 1.688 .40 1.688 .488 1.673 .503 1.59 .503|-|-
slab protectors scuff-rear-near-low O@solid-board|{scuff("rear", "near", .100, .145, .064, .044)}|-|-|-
slab protectors scuff-rear-near-mid O@solid-board|{scuff("rear", "near", .370, .425, .046, .068)}|-|-|-
slab protectors scuff-rear-near-high O@solid-board|{scuff("rear", "near", .730, .770, .066, .036)}|-|-|-
slab protectors scuff-rear-far-low O@solid-board|{scuff("rear", "far", .150, .205, .048, .066)}|-|-|-
slab protectors scuff-rear-far-mid O@solid-board|{scuff("rear", "far", .340, .380, .066, .040)}|-|-|-
slab protectors scuff-rear-far-high O@solid-board|{scuff("rear", "far", .660, .710, .056, .056)}|-|-|-
slab protectors scuff-front-near-low O@solid-board|{scuff("front", "near", .230, .280, .060, .050)}|-|-|-
slab protectors scuff-front-near-mid O@solid-board|{scuff("front", "near", .400, .440, .042, .069)}|-|-|-
slab protectors scuff-front-near-high O@solid-board|{scuff("front", "near", .780, .835, .066, .038)}|-|-|-
slab protectors scuff-front-far-low O@solid-board|{scuff("front", "far", .070, .125, .050, .068)}|-|-|-
slab protectors scuff-front-far-mid O@solid-board|{scuff("front", "far", .320, .360, .066, .042)}|-|-|-
slab protectors scuff-front-far-high O@solid-board|{scuff("front", "far", .620, .675, .046, .060)}|-|-|-
cross straps loop-rear C@pet-strap|.362 .388 -.0235 -.506 .961 -.506 .961 .506 -.0235 .506|.360 .390 -.029 -.507 .961 -.507 .961 .507 -.029 .507|.35 .41 -.044 -.51 .961 -.51 .961 .51 -.044 .51|-
cross straps loop-front C@pet-strap|1.312 1.338 -.0235 -.506 .961 -.506 .961 .506 -.0235 .506|1.310 1.340 -.029 -.507 .961 -.507 .961 .507 -.029 .507|1.29 1.35 -.044 -.51 .961 -.51 .961 .51 -.044 .51|-
slab straps girth C@pet-strap|.493 .519 .014 -.495 .025 -.506 1.675 -.506 1.686 -.495 1.686 .495 1.675 .506 .025 .506 .014 .495|.485 .515 .009 -.492 .024 -.507 1.676 -.507 1.691 -.492 1.691 .492 1.676 .507 .024 .507 .009 .492|.45 .51 .01 -.47 .05 -.51 1.65 -.51 1.69 -.47 1.69 .47 1.65 .51 .05 .51 .01 .47|.42 .57 0 -.45 .06 -.51 1.64 -.51 1.70 -.45 1.70 .45 1.64 .51 .06 .51 0 .45
slab module frame-near L|-.040 0 0 -.485 .010 -.495 1.640 -.495 1.622 -.467 1.225 -.467 1.225 -.482 1.155 -.482 1.155 -.467 .425 -.467 .425 -.482 .355 -.482 .355 -.467 .028 -.467 .028 .467 .010 .495 0 .485|-.040 0 0 -.475 .02 -.495 1.63 -.495 1.605 -.45 .045 -.45 .045 .45 .02 .495 0 .475|-.020 -.008 0 -.455 .04 -.495 1.61 -.495 1.65 -.455 1.65 .455 1.61 .495 .04 .495 0 .455|-
slab module frame-far H|-.040 0 1.640 -.495 1.650 -.485 1.650 .485 1.640 .495 .010 .495 .028 .467 .355 .467 .355 .482 .425 .482 .425 .467 1.155 .467 1.155 .482 1.225 .482 1.225 .467 1.622 .467 1.622 -.467|-.040 0 1.63 -.495 1.65 -.475 1.65 .475 1.63 .495 .02 .495 .045 .45 1.605 .45 1.605 -.45|-|-
slab module pane D|-.0085 -.004 .014 -.486 1.636 -.486 1.636 .486 .014 .486|-.015 -.005 .03 -.47 1.62 -.47 1.62 .47 .03 .47|-.020 0 .06 -.435 1.59 -.435 1.59 .435 .06 .435|-.0375 -.004 0 -.44 .055 -.495 1.595 -.495 1.65 -.44 1.65 .44 1.595 .495 .055 .495 0 .44
slab module string-a V@cell-encapsulant|-.006 -.002 {string(-.312, .148, .022, .04, .157, .014)}|-.010 -.003 {string(-.300, .138, .030, .06, .153, .022)}|-|-
slab module string-b V@cell-encapsulant|-.006 -.002 {string(0, .148, .022, .04, .157, .014)}|-.010 -.003 {string(0, .138, .030, .06, .153, .022)}|-|-
slab module string-c V@cell-encapsulant|-.006 -.002 {string(.312, .148, .022, .04, .157, .014)}|-.010 -.003 {string(.300, .138, .030, .06, .153, .022)}|-|-
slab module current C@cell-encapsulant|-.005 -.001 {trace(.012, (.045, -.312), (1.518, -.312), (1.518, 0), (.112, 0), (.112, .312), (1.60, .312))}|-.008 -.001 {trace(.015, (.065, -.300), (1.505, -.300), (1.505, 0), (.127, 0), (.127, .300), (1.58, .300))}|-|-
slab module cell-grid V@cell-encapsulant|-|-|-.002 .002 {cells((.085, .115), .018, .0835, .165, .2055, .045, 7, -.326, -.109, .109, .326)}|-.006 0 {cells((.10, .16), .04, .12, .23, .3375, .075, 4, -.31, 0, .31)}
slab module collector C@cell-encapsulant|-|-|-.001 .005 .075 -.41 .125 -.41 .125 .41 .075 .41|-.005 .003 .09 -.43 .17 -.43 .17 .43 .09 .43
slab module eave-dirt O|-.004 0 1.622 -.467 1.622 .467 1.560 .467 1.530 .300 1.575 .120 1.550 -.100 1.515 -.290 1.570 -.467|-.007 0 1.605 -.45 1.605 .45 1.54 .45 1.50 .26 1.56 .04 1.49 -.26 1.55 -.45|-|-
slab module-back sheet O@backsheet-yellowed|-.014 -.0085 .014 -.486 1.636 -.486 1.636 .486 .014 .486|-.022 -.015 .03 -.47 1.62 -.47 1.62 .47 .03 .47|-.040 -.020 0 -.455 .04 -.495 1.61 -.495 1.65 -.455 1.65 .455 1.61 .495 .04 .495 0 .455|-.066 -.0375 0 -.44 .055 -.495 1.595 -.495 1.65 -.44 1.65 .44 1.595 .495 .055 .495 0 .44
slab module-back browned V@backsheet-yellowed|-.016 -.010 .985 .20 1.035 .15 1.155 .15 1.205 .20 1.205 .30 1.155 .35 1.035 .35 .985 .30|-|-|-
slab module-back browned-faint V@backsheet-yellowed|-.016 -.010 1.42 -.34 1.45 -.37 1.55 -.37 1.58 -.34 1.58 -.26 1.55 -.23 1.45 -.23 1.42 -.26|-|-|-
slab module-back label-grime V@backsheet-yellowed|-.016 -.010 .775 -.135 .975 -.135 .975 .135 .775 .135|-|-|-
slab module-back label-ghost O@backsheet-yellowed|-.018 -.012 .815 -.095 .935 -.095 .935 .095 .815 .095|-|-|-
slab module-back hot-cell M@backsheet-yellowed|-.019 -.012 1.045 .20 1.145 .20 1.155 .21 1.155 .29 1.145 .30 1.045 .30 1.035 .29 1.035 .21|-.027 -.02 1.02 .17 1.17 .17 1.19 .19 1.19 .31 1.17 .33 1.02 .33 1.00 .31 1.00 .19|-.05 -.03 .94 .12 1.12 .12 1.16 .16 1.16 .28 1.12 .32 .94 .32 .90 .28 .90 .16|-
slab module-back box D@box-polymer|-.034 -.012 .100 -.045 .125 -.070 .215 -.070 .240 -.045 .240 .045 .215 .070 .125 .070 .100 .045|-.036 -.02 .09 -.06 .12 -.09 .22 -.09 .25 -.06 .25 .06 .22 .09 .12 .09 .09 .06|-.055 -.03 .08 -.08 .12 -.12 .23 -.12 .27 -.08 .27 .08 .23 .12 .12 .12 .08 .08|-
slab module-back cable-plus C@box-polymer|-.024 -.012 {trace(.011, (.24, .035), (.74, .035), (.74, .21), (.42, .21))}|-|-|-
slab module-back cable-minus C@box-polymer|-.024 -.012 {trace(.011, (.24, -.035), (.74, -.035), (.74, -.21), (.42, -.21))}|-|-|-
slab module-back cables C@box-polymer|-|-.032 -.02 {trace(.015, (.46, .22), (.75, .22), (.75, -.22), (.46, -.22))}|-.055 -.03 {trace(.03, (.44, .22), (.72, .22), (.72, -.22), (.44, -.22))}|-.073 -.05 {trace(.06, (.49, .19), (.80, .19), (.80, -.19), (.49, -.19))}
slab module-back cable-stem C@box-polymer|-|-.032 -.02 .25 -.015 .74 -.015 .74 .015 .25 .015|-|-
facet rail-upper rail-high H|-.505 .505 0 -.030 .010 -.040 .030 -.040 .040 -.030 .040 0 0 0|-.505 .505 -.005 -.028 .007 -.040 .033 -.040 .045 -.028 .045 0 -.005 0|-.505 .505 -.02 -.03 0 -.04 .04 -.04 .06 -.03 .06 0 -.02 0|-
facet rail-lower rail-low H|-.505 .505 0 -.030 .010 -.040 .030 -.040 .040 -.030 .040 0 0 0|-.505 .505 -.005 -.028 .007 -.040 .033 -.040 .045 -.028 .045 0 -.005 0|-.505 .505 -.02 -.03 0 -.04 .04 -.04 .06 -.03 .06 0 -.02 0|-
slab leg-upper legs-long L|-.015 .015 -.015 -.420 .735 -.415 .757 -.440 .772 -.440 .772 -.360 .757 -.360 .735 -.385 .070 -.380 .045 -.355 .045 .355 .070 .380 .735 .385 .757 .360 .772 .360 .772 .440 .757 .440 .735 .415 -.015 .420|-.015 .018 -.015 -.42 .772 -.42 .772 -.38 .08 -.375 .05 -.345 .05 .345 .08 .375 .772 .38 .772 .42 -.015 .42|-.018 .022 -.02 -.43 .772 -.43 .772 -.37 .10 -.37 .06 -.33 .06 .33 .10 .37 .772 .37 .772 .43 -.02 .43|-.015 .06 -.015 -.4375 .772 -.4375 .772 -.3625 .16 -.3625 .10 -.30 .10 .30 .16 .3625 .772 .3625 .772 .4375 -.015 .4375
slab leg-lower legs-short L|-.015 .015 -.015 -.420 .260 -.415 .282 -.440 .297 -.440 .297 -.360 .282 -.360 .260 -.385 .070 -.380 .045 -.355 .045 .355 .070 .380 .260 .385 .282 .360 .297 .360 .297 .440 .282 .440 .260 .415 -.015 .420|-.015 .018 -.015 -.42 .297 -.42 .297 -.38 .08 -.375 .05 -.345 .05 .345 .08 .375 .297 .38 .297 .42 -.015 .42|-.018 .022 -.02 -.43 .297 -.43 .297 -.37 .10 -.37 .06 -.33 .06 .33 .10 .37 .297 .37 .297 .43 -.02 .43|-.015 .06 -.015 -.4375 .297 -.4375 .297 -.3625 .13 -.3625 .08 -.31 .08 .31 .13 .3625 .297 .3625 .297 .4375 -.015 .4375
""")
s.finish(["A pack of thin equal plates under a cross of cyan light, and one module that has left the pack: its pale rear with cable loops and a magenta hot cell when stored, its lit cell grid when it works again.",
          "Ein Paket dünner gleicher Platten unter einem Kreuz aus Zyanlicht und ein Modul, das das Paket verlassen hat: gelagert mit blassem Rücken, Kabelschlaufen und magentafarbener heißer Zelle, wieder in Betrieb mit leuchtendem Zellraster.",
          "Module 1650 by 990 by 40 mm, stack 960 mm, pallet 1700 by 1010 by 144 mm, 1185 mm high. Straps, cables, frame lips and board edges are wider than the true ones, all widened inward.",
          "Modul 1650 mal 990 mal 40 mm, Stapel 960 mm, Palette 1700 mal 1010 mal 144 mm, 1185 mm hoch. Bänder, Kabel, Rahmenlippen und Kantenschutz sind breiter als die echten, alle nach innen verbreitert."],
    [["Twelve hull plates on a deep core give all twenty-four layers; pallet blocks as splayed feet of three runners, five deck boards for seven; frame as a pair of a lighter and a darker angle with the four clamp bites cut into the lip; sixty cells as three combs on whose spines the current runs as one cyan line, going out in the dirt along the eave; each pair of legs one portal; the browned backsheet around a magenta hot cell; the lost type label a clean blank field in a rim of grime; three rubbed bands round every edge protector.",
      "Zwölf Rumpfplatten auf einem tiefen Kern ergeben alle vierundzwanzig Lagen; Palettenklötze als gespreizte Füße dreier Kufen, fünf Deckbretter statt sieben; Rahmen als Paar aus hellerem und dunklerem Winkel, die vier Klemmspuren in die Lippe geschnitten; sechzig Zellen als drei Kämme, auf deren Rücken der Strom als eine Zyanlinie läuft und im Schmutz an der Traufe erlischt; jedes Beinpaar ein Portal; die gebräunte Folie um eine magentafarbene heiße Zelle; das verlorene Typenschild ein sauberes leeres Feld in einem Schmutzrand; drei abgeriebene Bänder um jeden Kantenschutz.",
      "Cable connectors, hinge brackets, rail slots.",
      "Kabelstecker, Scharnierlaschen, Schienennuten."],
     ["Two modules per layer, six plates of 80 mm; deck one plate; both cable loops one bracket with a stem to the box; frame lip 45 mm, straps and current 30 mm, edge protectors 98 mm wide.",
      "Zwei Module je Lage, sechs Platten von 80 mm; Deck eine Platte; beide Kabelschlaufen eine Klammer mit einem Stiel zur Dose; Rahmenlippe 45 mm, Bänder und Strom 30 mm, Kantenschutz 98 mm breit.",
      "Clamp bites, torn protector, scuffs, label ghost, brown halo of the hot cell, cells of the uncovered stack top, foot plates of the legs.",
      "Klemmspuren, ausgerissener Kantenschutz, Schrammen, Etikettschatten, brauner Hof der heißen Zelle, Zellen der freien Stapeloberseite, Fußplatten der Beine."],
     ["Pallet as deck and three runners without skid boards; four hull plates for the stack; the module two plates with a raised pane; sixty cells as a grid of four by seven on one cyan collector bar; straps and cable bracket 60 mm; rails 80 mm, legs 60 mm wide.",
      "Palette als Deck und drei Kufen ohne Bodenbretter; vier Rumpfplatten für den Stapel; das Modul zwei Platten mit erhabener Scheibe; sechzig Zellen als Raster von vier mal sieben an einer Sammelschiene in Zyan; Bänder und Kabelklammer 60 mm; Schienen 80 mm, Beine 60 mm breit.",
      "Edge protectors, the other cells, eave dirt, skid boards.",
      "Kantenschutz, die übrigen Zellen, Traufschmutz, Bodenbretter."],
     ["Pallet one toothed block; stack a lighter lower and a deep upper half with the girth strap of 150 mm between them; module 75 mm thick, a dark and a pale plate that take in the rails; sixty cells as a grid of three by four on one cyan collector bar; cables a bracket of 120 mm; legs 75 mm.",
      "Palette ein gezahnter Block; Stapel aus hellerer unterer und tiefer oberer Hälfte, dazwischen das Gurtband von 150 mm; Modul 75 mm dick, eine dunkle und eine blasse Platte, die die Schienen aufnehmen; sechzig Zellen als Raster von drei mal vier an einer Sammelschiene in Zyan; Kabel als Klammer von 120 mm; Beine 75 mm.",
      "Vertical straps, mounting rails, junction box, hot cell, module frame.",
      "Senkrechte Bänder, Montageschienen, Anschlussdose, heiße Zelle, Modulrahmen."]])
fine_lines(s, {50: 0.12, 100: 0.1, 200: 0.08, 500: 0.04}, {50: 0.11, 100: 0.1, 500: 0.05})
paint_order(s)
