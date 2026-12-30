"""🐝 A weathered insect hotel as a faceted hive terminal on two posts: the bare strip where the roof felt tore off and the fresh bottom board glow cyan, the wire torn by the woodpecker is the one magenta shard.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import octa

TONES = dict(D="hull-deep", H="hull", L="hull-lift", V="visor", O="holo", C="cyan", M="magenta")
W, N, HW, B, R, P, F, G, S = "larch-weathered", "larch-new", "hardwood-drilled", "clay-brick", "reed", "pine-cone", "bitumen-felt", "galv-rusted", "concrete-weathered"
s = Plant("used-insect-hotel", W, G, "🪑️objects")


def cut(sheet, design):
    """✂️ One plate per line in world metres at rest: `face bone id SWATCH@material x0 x1 | z y …` is an outline seen from ahead, `eight` and `six` an octagon or hexagon there (`z y radius`), `tile` an outline seen from above (`y0 y1 | x z …`)."""
    for line in design.strip().splitlines():
        head, cell = line.split("|")
        kind, bone, name, finish, low, high = head.split()
        letter, material = finish.split("@")
        low, high, n = float(low), float(high), list(map(float, cell.split()))
        if kind == "eight":
            outline = octa(*n)
        elif kind == "six":
            z, y, r = n
            outline = [[z + r, y], [z + r / 2, y + r * .87], [z - r / 2, y + r * .87], [z - r, y], [z - r / 2, y - r * .87], [z + r / 2, y - r * .87]]
        else:
            outline = list(zip(n[::2], n[1::2]))
        args, more = (bone, name, TONES[letter]), dict(role="body", mat=globals()[material])
        frame = s.fig.frames[bone]
        ox, oy, oz = frame["o"]
        upright, sign = frame["u"][1], frame["v"][0]
        if kind == "tile" and not upright:
            sheet.slab(*args, [(x - ox, z - oz) for x, z in outline], low - oy, high - oy, **more)
        elif not upright:
            sheet.bar(*args, [(y - oy, z - oz) for z, y in outline], low - ox, high - ox, **more)
        else:
            sheet.slab(*args, [(upright * (y - oy), z - oz) for z, y in outline], *sorted((sign * (low - ox), sign * (high - ox))), **more)


fine, panel, module, glyph = s.sheets
cut(fine, """
tile footing-l pad-l D@S 0 .03 | -.15 .30 -.105 .255 .105 .255 .15 .30 .15 .51 .105 .555 -.105 .555 -.15 .51
tile footing-r pad-r D@S 0 .03 | -.15 -.51 -.105 -.555 .105 -.555 .15 -.51 .15 -.30 .105 -.255 -.105 -.255 -.15 -.30
face post-l post-l H@W -.045 .045 | .36 .07 .376 .04 .434 .04 .45 .07 .45 1.2877 .36 1.3412
face post-r post-r H@W -.045 .045 | -.36 .07 -.376 .04 -.434 .04 -.45 .07 -.45 1.2877 -.36 1.3412
face post-l shoe-l O@G -.055 .055 | .374 .02 .436 .02 .436 .165 .405 .205 .374 .165
face post-r shoe-r O@G -.055 .055 | -.374 .02 -.436 .02 -.436 .165 -.405 .205 -.374 .165
face cabinet bottom C@N -.10 .12 | -.36 .495 .36 .495 .36 .53 -.36 .53
face cabinet side-l L@W -.10 .10 | .33 .53 .36 .53 .36 1.3412 .33 1.359
face cabinet side-r L@W -.10 .10 | -.33 .53 -.36 .53 -.36 1.3412 -.33 1.359
face cabinet back D@W -.10 -.07 | -.33 .53 .33 .53 .33 1.359 0 1.555 -.33 1.359
face cabinet attic H@W -.07 .10 | -.33 1.222 .33 1.222 .33 1.359 0 1.555 -.33 1.359
face cabinet slot-1 D@W .10 .106 | -.105 1.29 -.09 1.275 -.075 1.29 -.075 1.36 -.09 1.375 -.105 1.36
face cabinet slot-2 D@W .10 .106 | -.015 1.31 0 1.295 .015 1.31 .015 1.42 0 1.435 -.015 1.42
face cabinet slot-3 D@W .10 .106 | .075 1.29 .09 1.275 .105 1.29 .105 1.36 .09 1.375 .075 1.36
face cabinet lattice H@W -.07 .09 | .06 .53 .09 .53 .09 .864 .33 .864 .33 .891 .09 .891 .09 1.222 .06 1.222 .06 1.037 -.33 1.037 -.33 1.007 .06 1.007 .06 .787 -.33 .787 -.33 .757 .06 .757
face fill-bricks brick-1 L@B -.035 .08 | .094 .53 .125 .53 .125 .603 .161 .603 .161 .53 .192 .53 .192 .603 .228 .603 .228 .53 .259 .53 .259 .603 .295 .603 .295 .53 .326 .53 .326 .641 .094 .641
face fill-bricks brick-2 H@B -.035 .08 | .094 .641 .125 .641 .125 .712 .161 .712 .161 .641 .192 .641 .192 .712 .228 .712 .228 .641 .259 .641 .259 .712 .295 .712 .295 .641 .326 .641 .326 .751 .094 .751
face fill-bricks brick-3 L@B -.035 .08 | .094 .751 .125 .751 .125 .822 .161 .822 .161 .751 .192 .751 .192 .822 .228 .822 .228 .751 .259 .751 .259 .822 .295 .822 .295 .751 .326 .751 .326 .822 .288 .860 .094 .860
eight fill-logs log-a V@HW -.07 .06 | -.231 .632 .098
eight fill-logs log-b V@HW -.07 .055 | -.036 .628 .094
face fill-logs log-a-face O@HW .06 .068 | -.151 .599 -.151 .665 -.198 .712 -.219 .712 -.231 .656 -.243 .712 -.264 .712 -.311 .665 -.311 .599 -.264 .552 -.198 .552
face fill-logs log-b-face O@HW .055 .063 | .04 .6595 -.0045 .704 -.0675 .704 -.112 .6595 -.112 .5965 -.0675 .552 -.0045 .552 .04 .5965 .04 .616 -.014 .628 .04 .640
six fill-logs log-a-bore D@HW .068 .072 | -.231 .626 .022
six fill-logs log-b-bore D@HW .063 .067 | -.050 .628 .022
face fill-block block V@HW -.07 .06 | -.305 .79 .035 .79 .055 .81 .055 .985 .035 1.004 -.16 1.004 -.172 .965 -.184 1.004 -.305 1.004 -.325 .985 -.325 .81
six fill-block bore-1 D@HW .06 .064 | -.265 .935 .022
six fill-block bore-2 O@HW .06 .064 | -.108 .940 .022
six fill-block bore-3 D@HW .06 .064 | -.005 .930 .022
six fill-block bore-4 O@HW .06 .064 | -.215 .846 .022
six fill-block bore-5 D@HW .06 .064 | -.065 .848 .022
six fill-cones cone-1 O@P 0 .06 | -.262 1.061 .027
six fill-cones cone-2 V@P .01 .07 | -.125 1.061 .027
six fill-cones cone-3 O@P -.04 .02 | -.015 1.061 .027
face reed-box case-back D@W -.08 -.062 | .115 .909 .307 .909 .307 1.187 .115 1.187
face reed-box case-tray L@W -.08 .08 | .097 1.205 .097 .891 .325 .891 .325 1.205 .307 1.205 .307 .909 .115 .909 .115 1.205
face reed-box case-lid L@W -.08 .08 | .115 1.187 .307 1.187 .307 1.205 .115 1.205
face reed-box bundle O@R -.062 .065 | .115 .909 .307 .909 .307 1.052 .295 1.066 .275 1.066 .263 1.046 .243 1.046 .231 1.060 .211 1.060 .199 1.040 .179 1.040 .167 1.024 .127 1.024 .115 1.010
six reed-box stem-1 D@R .065 .069 | .150 .943 .016
six reed-box stem-2 D@R .065 .069 | .274 .943 .016
six reed-box stem-3 D@R .065 .069 | .180 .997 .016
six reed-box stem-4 D@R .065 .069 | .243 .997 .016
six reed-box loose-stem C@R -.06 .076 | .147 1.040 .018
face roof board-l H@W -.13 .18 | 0 1.555 .53 1.2402 .53 1.2652 0 1.58
face roof board-r H@W -.13 .18 | 0 1.555 -.53 1.2402 -.53 1.2652 0 1.58
face roof felt-l D@F -.13 .18 | .07 1.5384 .53 1.2652 .53 1.2852 .07 1.5584
face roof felt-r D@F -.13 .08 | -.07 1.5384 -.53 1.2652 -.53 1.2852 -.07 1.5584
face roof felt-r-shred D@F .08 .13 | -.07 1.5384 -.34 1.378 -.34 1.398 -.07 1.5584
face roof felt-r-front D@F .13 .18 | -.07 1.5384 -.22 1.4493 -.22 1.4693 -.07 1.5584
face roof bare-strip C@W .08 .18 | -.22 1.4493 -.53 1.2652 -.53 1.2772 -.22 1.4613
face roof ridge L@F -.13 .18 | 0 1.58 .07 1.5384 .082 1.5313 .082 1.556 0 1.60 -.082 1.556 -.082 1.5313 -.07 1.5384
face guard guard-top L@W .10 .12 | -.34 1.235 -.306 1.201 .306 1.201 .34 1.235
face guard guard-bottom L@W .10 .12 | -.34 .532 .34 .532 .306 .566 -.306 .566
face guard guard-l L@W .10 .12 | .34 .532 .34 1.235 .306 1.201 .306 .566
face guard guard-r L@W .10 .12 | -.34 .532 -.34 1.235 -.306 1.201 -.306 .566
face guard wire-1 O@G .106 .114 | -.179 .566 -.169 .566 -.169 1.060 -.179 1.060
face guard wire-2 O@G .106 .114 | .206 .566 .216 .566 .216 1.201 .206 1.201
face guard wire-3 O@G .106 .114 | -.306 .720 .306 .720 .306 .730 -.306 .730
face guard wire-4 O@G .106 .114 | -.306 .888 .306 .888 .306 .898 -.306 .898
face guard wire-5 O@G .106 .114 | -.030 1.110 .306 1.110 .306 1.120 -.030 1.120
face guard tear M@G .106 .120 | -.184 1.052 -.164 1.052 -.164 1.094 -.128 1.136 -.142 1.152 -.184 1.106
""")
cut(panel, """
tile footing-l pad-l D@S 0 .04 | -.15 .315 -.09 .255 .09 .255 .15 .315 .15 .495 .09 .555 -.09 .555 -.15 .495
tile footing-r pad-r D@S 0 .04 | -.15 -.495 -.09 -.555 .09 -.555 .15 -.495 .15 -.315 .09 -.255 -.09 -.255 -.15 -.315
face post-l post-l H@W -.045 .045 | .36 .04 .45 .04 .45 1.2877 .36 1.3412
face post-r post-r H@W -.045 .045 | -.36 .04 -.45 .04 -.45 1.2877 -.36 1.3412
face post-l shoe-l O@G -.06 .06 | .365 .03 .445 .03 .445 .165 .405 .215 .365 .165
face post-r shoe-r O@G -.06 .06 | -.365 .03 -.445 .03 -.445 .165 -.405 .215 -.365 .165
face cabinet bottom C@N -.10 .12 | -.36 .495 .36 .495 .36 .545 -.36 .545
face cabinet side-l L@W -.10 .10 | .32 .545 .36 .545 .36 1.3412 .32 1.3649
face cabinet side-r L@W -.10 .10 | -.32 .545 -.36 .545 -.36 1.3412 -.32 1.3649
face cabinet back D@W -.10 -.06 | -.32 .545 .32 .545 .32 1.3649 0 1.555 -.32 1.3649
face cabinet attic H@W -.06 .10 | -.32 1.205 .32 1.205 .32 1.3649 0 1.555 -.32 1.3649
face cabinet slot D@W .10 .112 | -.03 1.30 0 1.27 .03 1.30 .03 1.40 0 1.43 -.03 1.40
face cabinet lattice H@W -.06 .09 | .055 .545 .095 .545 .095 .851 .32 .851 .32 .891 .095 .891 .095 1.205 .055 1.205 .055 1.035 -.32 1.035 -.32 .995 .055 .995 .055 .79 -.32 .79 -.32 .75 .055 .75
face fill-bricks bricks-low L@B -.035 .08 | .10 .545 .14 .545 .14 .645 .19 .645 .19 .545 .23 .545 .23 .645 .28 .645 .28 .545 .32 .545 .32 .695 .10 .695
face fill-bricks bricks-top H@B -.035 .08 | .10 .695 .14 .695 .14 .795 .19 .795 .19 .695 .23 .695 .23 .795 .28 .795 .28 .695 .32 .695 .32 .80 .27 .85 .10 .85
eight fill-logs log-a O@HW -.06 .065 | -.226 .645 .092
eight fill-logs log-b V@HW -.06 .055 | -.040 .640 .090
six fill-logs log-a-bore D@HW .065 .075 | -.226 .645 .036
six fill-logs log-b-bore D@HW .055 .065 | -.040 .640 .036
face fill-block block V@HW -.06 .06 | -.285 .795 .015 .795 .05 .83 .05 .96 .015 .99 -.285 .99 -.32 .96 -.32 .83
six fill-block bore-1 D@HW .06 .07 | -.230 .912 .036
six fill-block bore-2 O@HW .06 .07 | -.055 .880 .036
six fill-cones cone-1 O@P 0 .06 | -.235 1.069 .038
six fill-cones cone-2 O@P -.03 .03 | -.060 1.069 .038
face reed-box case-back D@W -.08 -.05 | .13 .921 .29 .921 .29 1.205 .13 1.205
face reed-box case-tray L@W -.08 .08 | .10 1.205 .10 .891 .32 .891 .32 1.205 .29 1.205 .29 .921 .13 .921 .13 1.205
face reed-box bundle O@R -.05 .07 | .13 .921 .29 .921 .29 1.05 .27 1.07 .23 1.07 .21 1.03 .13 1.03
six reed-box loose-stem C@R -.05 .08 | .165 1.057 .031
face roof boards H@W -.13 .18 | 0 1.55 .53 1.2352 .53 1.2652 0 1.58 -.53 1.2652 -.53 1.2352
face roof felt-l D@F -.13 .18 | .08 1.5325 .53 1.2652 .53 1.2852 .08 1.5525
face roof felt-r D@F -.13 .08 | -.08 1.5325 -.53 1.2652 -.53 1.2852 -.08 1.5525
face roof felt-r-front D@F .08 .18 | -.08 1.5325 -.23 1.4434 -.23 1.4634 -.08 1.5525
face roof bare-strip C@W .08 .18 | -.23 1.4434 -.53 1.2652 -.53 1.2802 -.23 1.4584
face roof ridge L@F -.13 .18 | 0 1.58 .10 1.5206 .10 1.5486 0 1.60 -.10 1.5486 -.10 1.5206
face guard guard-top L@W .095 .12 | -.34 1.235 -.295 1.19 .295 1.19 .34 1.235
face guard guard-bottom L@W .095 .12 | -.34 .547 .34 .547 .295 .592 -.295 .592
face guard guard-l L@W .095 .12 | .34 .547 .34 1.235 .295 1.19 .295 .592
face guard guard-r L@W .095 .12 | -.34 .547 -.34 1.235 -.295 1.19 -.295 .592
face guard wire-1 O@G .10 .115 | -.1425 .592 -.1275 .592 -.1275 1.05 -.1425 1.05
face guard wire-2 O@G .10 .115 | .0675 .592 .0825 .592 .0825 1.19 .0675 1.19
face guard wire-3 O@G .10 .115 | -.295 .7625 .295 .7625 .295 .7775 -.295 .7775
face guard wire-4 O@G .10 .115 | -.295 .9575 .295 .9575 .295 .9725 -.295 .9725
face guard wire-5 O@G .10 .115 | -.005 1.1225 .295 1.1225 .295 1.1375 -.005 1.1375
face guard tear M@G .10 .120 | -.15 1.045 -.12 1.045 -.12 1.09 -.075 1.135 -.097 1.157 -.15 1.104
""")
cut(module, """
tile footing-l pad-l D@S 0 .05 | -.15 .325 -.08 .255 .08 .255 .15 .325 .15 .485 .08 .555 -.08 .555 -.15 .485
tile footing-r pad-r D@S 0 .05 | -.15 -.485 -.08 -.555 .08 -.555 .15 -.485 .15 -.325 .08 -.255 -.08 -.255 -.15 -.325
face post-l post-l H@W -.05 .05 | .355 .22 .455 .22 .455 1.2697 .355 1.3291
face post-r post-r H@W -.05 .05 | -.355 .22 -.455 .22 -.455 1.2697 -.355 1.3291
face post-l shoe-l O@G -.065 .065 | .345 .05 .465 .05 .465 .22 .345 .22
face post-r shoe-r O@G -.065 .065 | -.345 .05 -.465 .05 -.465 .22 -.345 .22
face cabinet bottom C@N -.10 .12 | -.355 .48 .355 .48 .355 .55 -.355 .55
face cabinet side-l L@W -.10 .10 | .30 .55 .355 .55 .355 1.3291 .30 1.3618
face cabinet side-r L@W -.10 .10 | -.30 .55 -.355 .55 -.355 1.3291 -.30 1.3618
face cabinet back D@W -.10 -.05 | -.30 .55 .30 .55 .30 1.3618 0 1.54 -.30 1.3618
face cabinet attic H@W -.05 .10 | -.30 1.19 .30 1.19 .30 1.3618 0 1.54 -.30 1.3618
face cabinet lattice H@W -.05 .09 | .045 .55 .105 .55 .105 .841 .30 .841 .30 .891 .105 .891 .105 1.19 .045 1.19 .045 1.03 -.30 1.03 -.30 .98 .045 .98
face fill-bricks bricks L@B -.035 .08 | .105 .55 .155 .55 .155 .76 .25 .76 .25 .55 .30 .55 .30 .79 .25 .841 .105 .841
eight fill-logs log-a V@HW -.05 .075 | -.205 .645 .095
eight fill-logs log-b O@HW -.05 .06 | -.03 .625 .075
six fill-logs log-a-bore D@HW .075 .085 | -.205 .66 .04
six fill-logs log-b-bore D@HW .06 .07 | -.03 .65 .03
face fill-block block V@HW -.05 .06 | -.30 .825 .045 .825 .045 .98 -.30 .98
face reed-box case-tray L@W -.08 .03 | .12 .891 .30 .891 .30 1.19 .12 1.19
face reed-box bundle O@R .03 .08 | .12 .891 .30 .891 .30 1.09 .22 1.09 .19 1.04 .12 1.04
six fill-cones cones O@P -.02 .06 | -.06 1.082 .06
face roof roof-l D@F -.13 .18 | 0 1.54 .53 1.2252 .53 1.2852 0 1.60 -.08 1.5525 -.0536 1.5081
face roof roof-r D@F -.13 .06 | -.0536 1.5081 -.53 1.2252 -.53 1.2852 -.08 1.5525
face roof roof-r-front D@F .06 .18 | -.0536 1.5081 -.2136 1.4131 -.24 1.4574 -.08 1.5525
face roof bare-strip C@W .06 .18 | -.2136 1.4131 -.53 1.2252 -.53 1.2852 -.24 1.4574
face guard guard-tray L@W .09 .12 | -.34 1.235 -.34 .552 .34 .552 .34 1.235 .29 1.185 .29 .602 -.29 .602 -.29 1.185
face guard guard-top L@W .09 .12 | -.34 1.235 -.29 1.185 .29 1.185 .34 1.235
face guard wire-1 O@G .095 .115 | -.12 .602 -.09 .602 -.09 1.03 -.12 1.03
face guard wire-2 O@G .095 .115 | .075 .602 .105 .602 .105 1.185 .075 1.185
face guard wire-3 O@G .095 .115 | -.29 .795 .29 .795 .29 .825 -.29 .825
face guard wire-4 O@G .095 .115 | -.29 1.00 .29 1.00 .29 1.03 -.29 1.03
face guard tear M@G .10 .12 | -.29 1.03 -.23 1.03 -.23 1.075 -.165 1.13 -.20 1.17 -.29 1.10
""")
cut(glyph, """
tile footing-l pad-l D@S 0 .10 | -.15 .325 -.08 .255 .08 .255 .15 .325 .15 .485 .08 .555 -.08 .555 -.15 .485
tile footing-r pad-r D@S 0 .10 | -.15 -.485 -.08 -.555 .08 -.555 .15 -.485 .15 -.325 .08 -.255 -.08 -.255 -.15 -.325
face post-l post-l L@W -.0625 .0625 | .34 .10 .465 .10 .465 1.2238 .34 1.298
face post-r post-r L@W -.0625 .0625 | -.34 .10 -.465 .10 -.465 1.2238 -.34 1.298
face cabinet body H@W -.10 .02 | -.34 .64 .34 .64 .34 1.298 0 1.50 -.34 1.298
face cabinet bottom C@N -.10 .12 | -.34 .50 .34 .50 .34 .64 -.34 .64
face fill-bricks bricks L@B .02 .10 | .09 .64 .34 .64 .34 .855 .09 .855
face fill-logs wood O@HW .02 .10 | -.34 .64 .05 .64 .05 .97 -.01 1.03 -.28 1.03 -.34 .97
face reed-box reed V@R -.08 .08 | .09 .891 .34 .891 .34 1.17 .09 1.17
face roof roof-l D@F -.13 .18 | 0 1.50 .53 1.1852 .53 1.2852 0 1.60 -.10 1.5406 -.0561 1.4667
face roof roof-r D@F -.13 .04 | -.0561 1.4667 -.53 1.1852 -.53 1.2852 -.10 1.5406
face roof roof-r-front D@F .04 .18 | -.0561 1.4667 -.1861 1.3895 -.23 1.4634 -.10 1.5406
face roof bare-strip C@W .04 .18 | -.1861 1.3895 -.53 1.1852 -.53 1.2852 -.23 1.4634
""")
s.finish(
    ["A hive terminal on two posts: a dark gabled shell over a cabinet of five bays, each with a facet pattern of its own; the bare strip where the roof felt tore off and the fresh bottom board are the cyan lights, the wire the woodpecker bent is the magenta shard.",
     "Ein Bienenterminal auf zwei Pfosten: eine dunkle Giebelschale über einem Kasten mit fünf Fächern, jedes mit eigenem Facettenmuster; der blanke Streifen, an dem die Dachpappe abriss, und das frische Bodenbrett sind die Zyanlichter, der vom Specht verbogene Draht ist der Magenta-Splitter.",
     "Height 1.60 m, roof 1.06 m by 0.31 m, posts at 0.81 m centres and the bay layout are kept; boards, felt and wires are thickened to plates that print, towards the inside.",
     "Höhe 1,60 m, Dach 1,06 m mal 0,31 m, Pfostenabstand 0,81 m und die Fächerteilung bleiben; Bretter, Pappe und Drähte sind nach innen zu druckbaren Platten verstärkt."],
    [["Bricks as combs of four teeth, the top one with its corner struck off; logs as octagons with a split face and one hexagonal bore; the block with three open bores in navy and two sealed ones in holo; the cassette as a tray with lid, a bundle with a ragged top and one loose stem in cyan; the felt torn back in two steps; the mesh as five wires, two of them ending at the tear.",
      "Ziegel als Kämme mit vier Zähnen, der oberste mit abgeschlagener Ecke; Stammscheiben als Achtecke mit gerissener Stirn und einer sechseckigen Bohrung; der Block mit drei offenen Bohrungen in Marineblau und zwei verschlossenen in Holo; die Kassette als Kasten mit Deckel, ein Bündel mit ausgefranster Oberkante und ein loser Halm in Zyan; die Pappe in zwei Stufen abgerissen; das Gitter als fünf Drähte, zwei davon enden am Riss.",
      "Fine mesh, most drill holes, hinges, hook, nails, screws, grain, stains, moss, lichen, cobweb and straw.",
      "Feines Gitter, die meisten Bohrlöcher, Bänder, Haken, Nägel, Schrauben, Maserung, Flecken, Moos, Flechten, Spinnweben und Stroh."],
     ["Two brick courses with two channels each, logs with one large bore each, the block with two, one gable slot, the cassette without a lid, one step in the torn felt, both roof boards as one chevron, the mesh as five wires 15 mm wide, two of them ending at the tear.",
      "Zwei Ziegellagen mit je zwei Kanälen, Stammscheiben mit einer grossen Bohrung, der Block mit zweien, ein Giebelschlitz, die Kassette ohne Deckel, eine Stufe in der abgerissenen Pappe, beide Dachbretter als ein Winkel, das Gitter als fünf Drähte von 15 mm Breite, zwei davon enden am Riss.",
      "Split log faces, stem ends, outer gable slots, the third cone.",
      "Gerissene Stirnflächen, Halmenden, äussere Giebelschlitze, der dritte Zapfen."],
     ["Shoes as blocks under the posts, bricks as one arch-shaped comb, two octagonal logs of unequal size with one bore each, the block plain, the cassette as body and bundle, one cone, roof planes 60 mm thick without separate boards, the guard as frame with a mesh of four wires 30 mm wide, one of them ending below the torn bay with the magenta shard.",
      "Schuhe als Blöcke unter den Pfosten, Ziegel als ein torförmiger Kamm, zwei achteckige Stammscheiben ungleicher Grösse mit je einer Bohrung, der Block glatt, die Kassette als Korpus und Bündel, ein Zapfen, Dachflächen 60 mm dick ohne eigene Bretter, der Vogelschutz als Rahmen mit einem Gitter aus vier Drähten von 30 mm Breite, einer davon endet unter dem aufgerissenen Fach mit dem Magenta-Splitter.",
      "Bores of the block, gable slots, ridge strip, loose stem, middle shelf.",
      "Bohrungen des Blocks, Giebelschlitze, Firststreifen, loser Halm, mittlerer Fachboden."],
     ["Posts 125 mm wide with their shoes taken in, cabinet and gable as one body, bottom board as a 140 mm band, wood as one block below the empty bay, one plate each for bricks and reed, the torn strip widened to 140 mm.",
      "Pfosten 125 mm breit mit aufgenommenen Schuhen, Kasten und Giebel als ein Körper, Bodenbrett als Band von 140 mm, das Holz als ein Block unter dem leeren Fach, je eine Platte für Ziegel und Schilf, der abgerissene Streifen auf 140 mm verbreitert.",
      "Guard, mesh, shoes, shelves, cones, single logs.",
      "Vogelschutz, Gitter, Schuhe, Fachböden, Zapfen, einzelne Stammscheiben."]])
from fine_lines import fine_lines
from paint_order import paint_order
fine_lines(s, {50: 0.08, 100: 0.07, 200: 0.06, 500: 0.04}, {50: 0.1, 100: 0.1, 200: 0.09, 500: 0.08})
paint_order(s)
