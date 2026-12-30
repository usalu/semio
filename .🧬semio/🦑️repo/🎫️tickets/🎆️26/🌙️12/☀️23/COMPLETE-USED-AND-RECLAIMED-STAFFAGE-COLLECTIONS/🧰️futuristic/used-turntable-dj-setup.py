"""🎧️ A second-hand DJ coffin: a low navy octagonal tray with a pale rim, two cyan light rings around dark octagonal mats, blade tonearms, a dark mixer with one magenta crossfader knob between them, and the X stand folded on the panelled lid behind.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from math import cos, pi, radians, sin, tan
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import octa, r4
from fine_lines import fine_lines
from paint_order import paint_order

T = tan(pi / 8)
s = Plant("used-turntable-dj-setup", "case-laminate", "platter-alu", "🔌️appliances")
SWATCH = dict(D="hull-deep", H="hull", L="hull-lift", V="visor", O="holo", C="cyan", M="magenta")


def flat(index, bone, name, finish, outline, low, high):
    """🟦 A plate cut in plan, world (x, z), between two heights; on an upright bone it is swept along the bone and turns with it."""
    swatch, _, material = finish.partition("@")
    frame, sheet = s.fig.frames[bone], s.sheets[index]
    ox, oy, oz = frame["o"]
    if abs(frame["u"][1]) > .5:
        sheet.bar(bone, name, SWATCH[swatch], [(ox - x, z - oz) for x, z in outline], low - oy, high - oy, role="body", mat=material)
    else:
        sheet.slab(bone, name, SWATCH[swatch], [(x - ox, z - oz) for x, z in outline], low - oy, high - oy, role="body", mat=material)


def side(index, bone, name, finish, outline, near, far):
    """🪧 A plate cut in the side elevation, world (x, y), between two depths z."""
    swatch, _, material = finish.partition("@")
    oz = s.fig.frames[bone]["o"][2]
    s.sheets[index].plate(bone, name, SWATCH[swatch], s.fig.sag(bone, outline), near - oz, far - oz, role="body", mat=material)


def end(index, bone, name, finish, outline, left, right):
    """🔚 A plate cut in the front view, world (y, z), between two positions x."""
    swatch, _, material = finish.partition("@")
    ox, oy, oz = s.fig.frames[bone]["o"]
    s.sheets[index].bar(bone, name, SWATCH[swatch], [(y - oy, z - oz) for y, z in outline], left - ox, right - ox, role="body", mat=material)


def limb(index, bone, name, finish, outline, w0, w1):
    """🦯 A plate in the plane of a stand arm, bone-local (u, v), pushed from `w0` to `w1`."""
    swatch, _, material = finish.partition("@")
    s.sheets[index].plate(bone, name, SWATCH[swatch], outline, w0, w1, role="body", mat=material)


def disc(index, bone, name, finish, profile):
    """⭕ A true circle about an upright bone, the light ring of the style; `profile` is (height above the deck, radius)."""
    swatch, _, material = finish.partition("@")
    sheet, swatch = s.sheets[index], SWATCH[swatch]
    first, last = profile[0][0], profile[-1][0]
    order = sheet._order(bone, [[u, a * r, b * r] for u, r in profile for a in (-1, 1) for b in (-1, 1)], 0)
    outline = [[first, 0], *[[u, r] for u, r in profile], [last, 0]]
    sheet._solid(bone, name, swatch, material, "body", {"kind": "revolve", "profile": [*outline, [first, 0]], "axis": [1, 0, 0], "origin": [0, 0, 0]})
    sheet._shape(bone, name, swatch, "body", order, {"kind": "poly", "points": outline, "closed": True, "solid": {"kind": "revolved", "axisBone": bone, "axis": "u", "axisX": 0, "axisZ": 0, "mirror": True}})


def oct_box(x0, x1, z0, z1, cut):
    """🛑 A rectangle with four 45° corners."""
    return [(x0, z0 + cut), (x0 + cut, z0), (x1 - cut, z0), (x1, z0 + cut), (x1, z1 - cut), (x1 - cut, z1), (x0 + cut, z1), (x0, z1 - cut)]


def shell(index, bone, name, finish, x, z0, z1, cut, wall, low, high):
    """🧰 The walls of an octagonal tray as one folded strip, mitred at the corners; its butt joint of 0.5 mm lies in the gap between tray and lid."""
    k, slit = wall * T, .00025
    joint, back, inward = (z1, z0, -1) if bone == "case" else (z0, z1, 1)
    outer = [(slit, joint), (x - cut, joint), (x, joint + inward * cut), (x, back - inward * cut), (x - cut, back)]
    inner = [(x - cut - k, back - inward * wall), (x - wall, back - inward * (cut + k)), (x - wall, joint + inward * (cut + k)), (x - cut - k, joint + inward * wall), (slit, joint + inward * wall)]
    flat(index, bone, name, finish, outer + [(-a, b) for a, b in reversed(outer)] + [(-a, b) for a, b in reversed(inner)] + inner, low, high)


def corner(index, bone, name, finish, a, z, inward, cut, leg, proud, low, high):
    """📐 A steel blade wrapped around one 45° corner; `a` is the signed end of the case."""
    k, way = proud * T, 1 if a > 0 else -1
    outline = [(-proud, leg), (-proud, cut - k), (cut - k, -proud), (leg, -proud), (leg, .005), (.005, leg)]
    flat(index, bone, name, finish, [(a - way * p, z + inward * q) for p, q in outline], low, high)


def column(index, name, finish, x, radius, neck, centres, low, high):
    """📿 Octagonal knobs on one spine along a channel strip; a bare stretch of spine is a missing knob."""
    edge = [p for c in sorted(centres) for p in ((neck, c - radius), (radius * T, c - radius), (radius, c - radius * T), (radius, c + radius * T), (radius * T, c + radius), (neck, c + radius))]
    flat(index, "mixer", name, finish, [(x - a, z) for a, z in edge] + [(x + a, z) for a, z in reversed(edge)], low, high)


def sector(cx, cz, inner, outer, start, stop, count):
    """🌙 A stretch of ring between two angles in degrees, in plan."""
    angles = [radians(start + (stop - start) * i / count) for i in range(count + 1)]
    return [(cx + outer * cos(a), cz + outer * sin(a)) for a in angles] + [(cx + inner * cos(a), cz + inner * sin(a)) for a in reversed(angles)]


def moved(points, dx, dz):
    """📍 Plan points placed at a deck."""
    return [(x + dx, z + dz) for x, z in points]


DECKS = (("l", -.4455), ("r", .3645))
PZ, AZ = -.3105, -.2095

# 1:50
flat(0, "case", "floor", "H@case-laminate", oct_box(-.632, .632, -.497, -.063, .034), .008, .022)
shell(0, "case", "wall", "H@case-laminate", .645, -.51, -.05, .04, .0135, .008, .119)
shell(0, "case", "rim", "L@alu-profile", .647, -.512, -.048, .0408, .0155, .119, .133)
flat(0, "case", "foam", "D@case-foam", oct_box(-.628, .628, -.139, -.066, .02), .022, .03)
flat(0, "case", "lead-l", "O@cable-pvc", [(-.5, -.112), (-.36, -.112), (-.34, -.092), (-.05, -.092), (-.05, -.082), (-.344, -.082), (-.364, -.102), (-.5, -.102)], .03, .04)
flat(0, "case", "lead-r", "O@cable-pvc", [(.05, -.092), (.22, -.092), (.24, -.112), (.5, -.112), (.5, -.102), (.244, -.102), (.224, -.082), (.05, -.082)], .03, .04)
flat(0, "case", "divider-l", "H@case-laminate", [(-.177, -.496), (-.165, -.496), (-.165, -.14), (-.177, -.14)], .022, .128)
flat(0, "case", "divider-r", "H@case-laminate", [(.165, -.496), (.177, -.496), (.177, -.14), (.165, -.14)], .022, .128)
for tag, way in (("l", -1), ("r", 1)):
    corner(0, "case", f"corner-front-{tag}", "O@zinc-steel", way * .645, -.51, 1, .04, .058, .006, 0, .056)
    corner(0, "case", f"corner-rear-{tag}", "O@zinc-steel", way * .645, -.05, -1, .04, .058, .006, 0, .056)
    corner(0, "lid", f"lid-corner-front-{tag}", "O@zinc-steel", way * .645, .05, 1, .04, .058, .006, .07, .115)
    corner(0, "lid", f"lid-corner-rear-{tag}", "O@zinc-steel", way * .645, .51, -1, .04, .058, .006, .07, .115)
    x0, x1 = sorted((way * .645, way * .650))
    end(0, "case", f"handle-{tag}", "D@zinc-steel", [(.022, -.34), (.022, -.22), (.037, -.205), (.107, -.205), (.122, -.22), (.122, -.34), (.107, -.355), (.037, -.355)], x0, x1)
    x0, x1 = sorted((way * .650, way * .653))
    end(0, "case", f"grip-{tag}", "O@rubber", [(.062, -.33), (.062, -.23), (.084, -.23), (.084, -.33)], x0, x1)
for tag, x0, finish in (("a", -.45, "L@zinc-steel"), ("b", .35, "C@zinc-steel")):
    lower = [(x0, .094), (x0 + .016, .078), (x0 + .084, .078), (x0 + .1, .094), (x0 + .1, .131), (x0, .131)]
    upper = [(x0, .002), (x0 + .1, .002), (x0 + .1, .034), (x0 + .084, .05), (x0 + .016, .05), (x0, .034)]
    side(0, "case", f"latch-front-{tag}", finish, lower, -.518, -.51)
    side(0, "case", f"latch-rear-{tag}", "L@zinc-steel", lower, -.05, -.042)
    side(0, "lid", f"catch-front-{tag}", finish, upper, .042, .05)
    side(0, "lid", f"catch-rear-{tag}", "L@zinc-steel", upper, .51, .518)
side(0, "case", "sticker-ghost", "V@gaffer-tape", [(-.2, .046), (-.186, .032), (-.07, .032), (-.078, .05), (-.064, .062), (-.074, .092), (-.186, .092), (-.2, .078)], -.512, -.51)
side(0, "case", "stock-label", "O@gaffer-tape", [(.1, .04), (.21, .04), (.21, .066), (.202, .074), (.1, .074)], -.512, -.51)
side(0, "case", "rim-dent", "D@alu-profile", [(-.02, .133), (.0, .122), (.03, .119), (.05, .126), (.058, .133)], -.5135, -.512)

for tag, cx in DECKS:
    deck, platter, arm = f"deck-{tag}", f"platter-{tag}", f"arm-{tag}"
    x = cx - .186
    flat(0, deck, f"cabinet-{tag}", "L@deck-alu", oct_box(x + .001, x + .452, -.496, -.144, .035), .03, .133)
    flat(0, deck, f"arm-lane-{tag}", "H@deck-alu", [(x + .362, -.452), (x + .374, -.464), (x + .432, -.464), (x + .444, -.452), (x + .444, -.18), (x + .418, -.154), (x + .352, -.154), (x + .332, -.174), (x + .332, -.218), (x + .362, -.248)], .133, .1345)
    disc(0, platter, f"ring-{tag}", "C@platter-alu", [(0, .166), (.006, .166), (.016, .16)])
    flat(0, platter, f"mat-{tag}", "D@felt", octa(cx, PZ, .139), .149, .152)
    flat(0, platter, f"label-{tag}", "H@felt", octa(cx, PZ, .046), .152, .1535)
    flat(0, platter, f"spindle-{tag}", "O@platter-alu", octa(cx, PZ, .008), .1535, .164)
    flat(0, deck, f"arm-foot-{tag}", "D@deck-alu", octa(x + .386, AZ, .034), .1345, .142)
    flat(0, deck, f"arm-tower-{tag}", "L@tonearm-alu", octa(x + .386, AZ, .022), .142, .177)
    flat(0, deck, f"arm-rest-{tag}", "O@tonearm-alu", octa(x + .386, AZ - .1, .007), .1345, .179)
    flat(0, arm, f"arm-blade-{tag}", "O@tonearm-alu", moved([(-.013, .012), (-.007, .03), (-.007, .075), (.007, .075), (.007, .03), (.013, .012), (.013, -.012), (.006, -.034), (.006, -.176), (-.004, -.211), (-.0156, -.208), (-.006, -.173), (-.006, -.034), (-.013, -.012)], x + .386, AZ), .18, .197)
    flat(0, arm, f"counterweight-{tag}", "V@tonearm-alu", moved([(-.0155, .038), (-.0105, .033), (.0105, .033), (.0155, .038), (.0155, .066), (.0105, .071), (-.0105, .071), (-.0155, .066)], x + .386, AZ), .172, .199)
    flat(0, arm, f"headshell-{tag}", "C@knob-plastic", moved([(-.001, -.2115), (-.0185, -.2065), (-.0315, -.2505), (-.0245, -.258), (-.014, -.2555)], x + .386, AZ), .178, .191)
    flat(0, arm, f"cartridge-{tag}", "D@knob-plastic", moved([(-.0095, -.2275), (-.0215, -.224), (-.0285, -.248), (-.0165, -.2515)], x + .386, AZ), .158, .178)
    flat(0, deck, f"start-{tag}", "O@deck-alu", octa(x + .04, -.4345, .02), .133, .148)
    flat(0, deck, f"target-light-{tag}", "C@deck-alu", octa(x + .345, -.4725, .009), .133, .163)
    pitch = -.3965 if tag == "l" else -.3525
    flat(0, deck, f"pitch-slot-{tag}", "D@deck-alu", [(x + .414, -.448), (x + .434, -.448), (x + .434, -.29), (x + .414, -.29)], .1345, .136)
    flat(0, deck, f"pitch-cap-{tag}", "C@knob-plastic", [(x + .409, pitch - .01), (x + .439, pitch - .01), (x + .439, pitch + .01), (x + .409, pitch + .01)], .136, .145)
flat(0, "deck-l", "adapter", "O@platter-alu", octa(-.5955, -.1785, .019), .133, .141)
flat(0, "deck-r", "adapter-seat", "D@deck-alu", octa(.2145, -.1785, .021), .133, .1342)
flat(0, "deck-r", "cabinet-scar", "O@deck-alu", [(.188, -.36), (.196, -.37), (.2, -.31), (.194, -.262), (.187, -.29)], .133, .1342)
flat(0, "platter-l", "mat-print-l", "V@felt", moved([(-.112, -.02), (-.062, -.07), (-.062, -.036), (-.078, -.02), (-.078, .02), (-.062, .036), (-.062, .07), (-.112, .02)], -.4455, PZ), .152, .1535)
flat(0, "platter-r", "mat-print-r", "V@felt", moved([(-.112, -.02), (-.092, -.04), (-.074, -.034), (-.078, -.02), (-.082, .012), (-.094, .004), (-.112, .01)], .3645, PZ), .152, .1535)
flat(0, "platter-l", "rim-polish-l", "O@platter-alu", sector(-.4455, PZ, .152, .1595, 28, 62, 4), .149, .151)
flat(0, "platter-r", "rim-polish-r", "O@platter-alu", sector(.3645, PZ, .152, .1595, 118, 152, 4), .149, .151)

flat(0, "mixer", "chassis", "D@mixer-steel", oct_box(-.16, .16, -.4965, -.1265, .012), .03, .13)
for channel, x in enumerate((-.095, -.035, .025), 1):
    flat(0, "mixer", f"strip-{channel}", "H@mixer-steel", oct_box(x - .026, x + .026, -.436, -.232, .008), .13, .132)
flat(0, "mixer", "strip-master", "V@mixer-steel", oct_box(.075, .148, -.436, -.232, .008), .13, .132)
column(0, "knobs-1", "O@knob-plastic", -.095, .0115, .003, [-.25, -.285, -.32, -.355], .132, .147)
column(0, "knobs-2", "O@knob-plastic", -.035, .0115, .003, [-.25, -.285, -.32, -.355], .132, .147)
column(0, "knobs-3", "O@knob-plastic", .025, .0115, .003, [-.25, -.285, -.355], .132, .147)
column(0, "knobs-master", "D@knob-plastic", .1115, .015, .004, [-.255, -.3, -.345], .132, .148)
for channel, (x, z) in enumerate(((-.095, -.398), (-.035, -.422), (.025, -.406)), 1):
    flat(0, "mixer", f"fader-{channel}", "C@knob-plastic", [(x - .016, z - .011), (x + .016, z - .011), (x + .016, z + .011), (x - .016, z + .011)], .132, .144)
flat(0, "mixer", "label-tape", "O@gaffer-tape", [(-.121, -.45), (.03, -.45), (.036, -.446), (.028, -.443), (.034, -.439), (-.121, -.439)], .13, .1312)
flat(0, "mixer", "crossfader-field", "L@mixer-steel", oct_box(-.09, .09, -.488, -.456, .008), .13, .132)
flat(0, "mixer", "crossfader-knob", "M@knob-plastic", octa(.012, -.472, .015), .132, .149)
for tag, x in (("l", -.075), ("r", .075)):
    flat(0, "phones", f"cup-pad-{tag}", "L@leatherette", octa(x, -.175, .043), .132, .15)
    flat(0, "phones", f"cup-{tag}", "V@phones-plastic", octa(x, -.175, .037), .15, .168)
    flat(0, "phones", f"cup-light-{tag}", "C@phones-plastic", octa(x, -.175, .014), .168, .172)
flat(0, "phones", "headband", "O@leatherette", [(-.086, -.175), (-.086, -.118), (-.036, -.068), (.036, -.068), (.086, -.118), (.086, -.175), (.072, -.175), (.072, -.124), (.03, -.082), (-.03, -.082), (-.072, -.124), (-.072, -.175)], .152, .173)
flat(0, "phones", "phones-lead", "O@cable-pvc", [(-.118, -.18), (-.134, -.18), (-.146, -.192), (-.146, -.47), (-.138, -.47), (-.138, -.195), (-.131, -.188), (-.118, -.188)], .13, .137)

shell(0, "lid", "lid-wall", "H@case-laminate", .645, .05, .51, .04, .0135, .014, .097)
shell(0, "lid", "lid-rim", "L@alu-profile", .647, .048, .512, .0408, .0155, 0, .014)
flat(0, "lid", "lid-top", "D@case-laminate", oct_box(-.645, .645, .05, .51, .04), .097, .11)
flat(0, "lid", "lid-lining", "D@case-foam", oct_box(-.63, .63, .065, .495, .034), .08, .097)
for tag, x0, x1 in (("l", -.633, -.224), ("m", -.212, .212), ("r", .224, .633)):
    flat(0, "lid", f"lid-panel-{tag}", "H@case-laminate", oct_box(x0, x1, .062, .498, .035), .11, .115)
flat(0, "lid", "lid-tape", "O@gaffer-tape", [(.3, .1), (.52, .1), (.512, .112), (.52, .124), (.508, .134), (.516, .148), (.3, .148), (.308, .13), (.298, .116)], .115, .1165)
flat(0, "lid", "lid-sticker", "V@gaffer-tape", [(-.11, .385), (-.09, .365), (-.045, .365), (-.052, .39), (-.03, .4), (-.038, .44), (-.055, .455), (-.09, .455), (-.11, .435)], .115, .1163)
end(0, "lid", "lid-end-label", "O@gaffer-tape", [(.035, .19), (.035, .3), (.078, .3), (.086, .292), (.086, .19)], .645, .647)

ARM_50 = [(-.494, -.005), (-.486, -.0125), (-.06, -.0125), (-.03, -.02), (.03, -.02), (.06, -.0125), (.486, -.0125), (.494, -.005), (.494, .005), (.486, .0125), (.06, .0125), (.03, .02), (-.03, .02), (-.06, .0125), (-.486, .0125), (-.494, .005)]
for bone, finish, middle in (("x-a", "O@stand-steel", .0175), ("x-b", "L@stand-steel", -.0175)):
    limb(0, bone, f"{bone}-tube", finish, ARM_50, -.0125, .0125)
    limb(0, bone, f"{bone}-foot", finish, octa(-.48, 0, .012), middle - .152, middle + .152)
    limb(0, bone, f"{bone}-rest", finish, octa(.48, 0, .012), middle - .18, middle + .18)
    for tag, w0, w1 in (("near", -.185, -.145), ("far", .145, .185)):
        limb(0, bone, f"{bone}-cap-{tag}", "D@rubber", octa(-.48, 0, .0163), middle + w0, middle + w1)
    for tag, w0, w1 in (("near", -.16, -.06), ("far", .06, .16)):
        limb(0, bone, f"{bone}-sleeve-{tag}", "D@rubber", octa(.48, 0, .0154), middle + w0, middle + w1)
side(0, "stand", "lock-disc", "V@stand-steel", octa(0, .18217, .05), .31, .322)
side(0, "stand", "lock-knob", "C@knob-plastic", octa(0, .18217, .015), .222, .25)

# 1:100
flat(1, "case", "floor", "D@case-foam", oct_box(-.626, .626, -.491, -.069, .038), 0, .024)
shell(1, "case", "wall", "H@case-laminate", .645, -.51, -.05, .05, .02, 0, .111)
shell(1, "case", "rim", "L@alu-profile", .645, -.51, -.05, .05, .02, .111, .133)
flat(1, "case", "lead-l", "O@cable-pvc", [(-.5, -.12), (-.34, -.12), (-.31, -.09), (-.06, -.09), (-.06, -.074), (-.317, -.074), (-.347, -.104), (-.5, -.104)], .024, .044)
flat(1, "case", "lead-r", "O@cable-pvc", [(.06, -.09), (.2, -.09), (.23, -.12), (.5, -.12), (.5, -.104), (.237, -.104), (.207, -.074), (.06, -.074)], .024, .044)
for tag, way in (("l", -1), ("r", 1)):
    corner(1, "case", f"corner-front-{tag}", "O@zinc-steel", way * .645, -.51, 1, .05, .085, .008, 0, .066)
    corner(1, "case", f"corner-rear-{tag}", "O@zinc-steel", way * .645, -.05, -1, .05, .085, .008, 0, .066)
    corner(1, "lid", f"lid-corner-front-{tag}", "O@zinc-steel", way * .645, .05, 1, .05, .085, .008, .06, .115)
    corner(1, "lid", f"lid-corner-rear-{tag}", "O@zinc-steel", way * .645, .51, -1, .05, .085, .008, .06, .115)
    x0, x1 = sorted((way * .645, way * .653))
    end(1, "case", f"handle-{tag}", "D@zinc-steel", [(.02, -.345), (.02, -.215), (.04, -.195), (.09, -.195), (.108, -.215), (.108, -.345), (.09, -.365), (.04, -.365)], x0, x1)
for tag, x0, finish in (("a", -.46, "L@zinc-steel"), ("b", .34, "C@zinc-steel")):
    side(1, "case", f"latch-{tag}", finish, [(x0, .085), (x0 + .02, .065), (x0 + .1, .065), (x0 + .12, .085), (x0 + .12, .131), (x0, .131)], -.519, -.51)
    side(1, "lid", f"catch-{tag}", finish, [(x0, .002), (x0 + .12, .002), (x0 + .12, .035), (x0 + .1, .055), (x0 + .02, .055), (x0, .035)], .041, .05)
side(1, "case", "stock-label", "O@gaffer-tape", [(.06, .035), (.22, .035), (.22, .064), (.205, .079), (.06, .079)], -.513, -.51)

for tag, cx in DECKS:
    deck, platter, arm = f"deck-{tag}", f"platter-{tag}", f"arm-{tag}"
    x = cx - .186
    left, right = (-.624, -.183) if tag == "l" else (.183, .624)
    flat(1, deck, f"cabinet-{tag}", "L@deck-alu", oct_box(left, right, -.489, -.146, .042), .024, .133)
    disc(1, platter, f"ring-{tag}", "C@platter-alu", [(0, .166), (.016, .166)])
    flat(1, platter, f"mat-{tag}", "D@felt", octa(cx, PZ, .134), .149, .155)
    flat(1, platter, f"label-{tag}", "H@felt", octa(cx, PZ, .046), .155, .16)
    flat(1, deck, f"arm-tower-{tag}", "D@tonearm-alu", octa(x + .386, AZ, .034), .133, .178)
    flat(1, arm, f"arm-blade-{tag}", "O@tonearm-alu", moved([(-.018, .02), (-.01, .035), (-.01, .06), (.01, .06), (.01, .035), (.018, .02), (.018, -.02), (.01, -.04), (.01, -.172), (0, -.206), (-.019, -.2), (-.01, -.168), (-.01, -.04), (-.018, -.02)], x + .386, AZ), .178, .2)
    flat(1, arm, f"counterweight-{tag}", "V@tonearm-alu", moved([(-.022, .048), (-.014, .04), (.014, .04), (.022, .048), (.022, .077), (-.022, .077)], x + .386, AZ), .172, .201)
    flat(1, arm, f"headshell-{tag}", "H@knob-plastic", moved([(.006, -.206), (-.024, -.197), (-.04, -.25), (-.03, -.262), (-.01, -.258)], x + .386, AZ), .163, .195)
    flat(1, deck, f"start-{tag}", "H@deck-alu", octa((left if tag == "l" else .183) + .042, -.447, .024), .133, .15)
flat(1, "deck-r", "adapter-seat", "D@deck-alu", octa(.219, -.182, .022), .133, .136)
flat(1, "deck-l", "adapter", "O@platter-alu", octa(-.588, -.182, .022), .133, .146)

flat(1, "mixer", "chassis", "D@mixer-steel", oct_box(-.176, .176, -.489, -.1265, .02), .024, .128)
flat(1, "mixer", "strip-channels", "H@mixer-steel", oct_box(-.15, .058, -.428, -.238, .015), .128, .132)
flat(1, "mixer", "strip-master", "V@mixer-steel", oct_box(.078, .152, -.428, -.238, .015), .128, .132)
column(1, "knobs-1", "O@knob-plastic", -.115, .02, .007, [-.264, -.314, -.364], .132, .15)
column(1, "knobs-2", "O@knob-plastic", -.046, .02, .007, [-.264, -.314, -.364], .132, .15)
column(1, "knobs-3", "O@knob-plastic", .023, .02, .007, [-.264, -.364], .132, .15)
flat(1, "mixer", "faders", "C@knob-plastic", [(-.14, -.396), (-.082, -.396), (-.082, -.41), (-.012, -.41), (-.012, -.4), (.048, -.4), (.048, -.424), (-.012, -.424), (-.012, -.434), (-.09, -.434), (-.09, -.42), (-.14, -.42)], .132, .147)
flat(1, "mixer", "crossfader-field", "L@mixer-steel", oct_box(-.11, .11, -.484, -.44, .012), .128, .132)
flat(1, "mixer", "crossfader-knob", "M@knob-plastic", octa(.014, -.462, .024), .132, .152)
for tag, x in (("l", -.075), ("r", .075)):
    flat(1, "phones", f"cup-{tag}", "V@phones-plastic", octa(x, -.177, .044), .132, .171)
flat(1, "phones", "headband", "O@leatherette", [(-.09, -.177), (-.09, -.118), (-.042, -.07), (.042, -.07), (.09, -.118), (.09, -.177), (.068, -.177), (.068, -.127), (.033, -.092), (-.033, -.092), (-.068, -.127), (-.068, -.177)], .148, .174)

shell(1, "lid", "lid-wall", "H@case-laminate", .645, .05, .51, .05, .02, .022, .094)
shell(1, "lid", "lid-rim", "L@alu-profile", .645, .05, .51, .05, .02, 0, .022)
flat(1, "lid", "lid-top", "D@case-laminate", oct_box(-.645, .645, .05, .51, .05), .094, .108)
for tag, x0, x1 in (("l", -.627, -.224), ("m", -.2, .2), ("r", .224, .627)):
    flat(1, "lid", f"lid-panel-{tag}", "H@case-laminate", oct_box(x0, x1, .068, .492, .042), .108, .115)
flat(1, "lid", "lid-tape", "O@gaffer-tape", [(.29, .09), (.53, .09), (.515, .115), (.53, .15), (.29, .15), (.3, .12)], .115, .118)

ARM_100 = [(-.47, -.014), (-.06, -.014), (-.03, -.026), (.03, -.026), (.06, -.014), (.494, -.014), (.494, .014), (.06, .014), (.03, .026), (-.03, .026), (-.06, .014), (-.47, .014)]
for bone, finish, middle in (("x-a", "O@stand-steel", .0175), ("x-b", "L@stand-steel", -.0175)):
    limb(1, bone, f"{bone}-tube", finish, ARM_100, -.015, .015)
    limb(1, bone, f"{bone}-foot", "D@rubber", octa(-.48, 0, .0163), middle - .185, middle + .185)
    limb(1, bone, f"{bone}-rest", finish, octa(.48, 0, .0154), middle - .18, middle + .18)
side(1, "stand", "lock-disc", "V@stand-steel", octa(0, .18217, .05), .3125, .33)
side(1, "stand", "lock-knob", "C@knob-plastic", octa(0, .18217, .024), .225, .2475)

# 1:200
flat(2, "case", "floor", "D@case-foam", oct_box(-.613, .613, -.478, -.082, .04), 0, .035)
shell(2, "case", "wall", "H@case-laminate", .645, -.51, -.05, .06, .033, 0, .133)
flat(2, "case", "leads", "O@cable-pvc", [(-.5, -.128), (.5, -.128), (.5, -.098), (-.5, -.098)], .035, .06)
side(2, "case", "latch-a", "L@zinc-steel", [(-.49, .06), (-.46, .03), (-.35, .03), (-.32, .06), (-.32, .131), (-.49, .131)], -.52, -.51)
side(2, "case", "latch-b", "C@zinc-steel", [(.32, .06), (.35, .03), (.46, .03), (.49, .06), (.49, .131), (.32, .131)], -.52, -.51)
for tag, cx in DECKS:
    deck, platter, arm = f"deck-{tag}", f"platter-{tag}", f"arm-{tag}"
    left, right = (-.61, -.182) if tag == "l" else (.182, .61)
    flat(2, deck, f"cabinet-{tag}", "L@deck-alu", oct_box(left, right, -.475, -.148, .042), .035, .133)
    disc(2, platter, f"ring-{tag}", "C@platter-alu", [(0, .166), (.02, .166)])
    flat(2, platter, f"mat-{tag}", "D@felt", octa(cx, PZ, .122), .153, .162)
    flat(2, deck, f"arm-tower-{tag}", "D@tonearm-alu", octa(cx + .2, AZ, .04), .133, .175)
    flat(2, arm, f"arm-blade-{tag}", "O@tonearm-alu", moved([(-.026, .05), (-.012, .072), (.012, .072), (.026, .05), (.026, -.02), (.016, -.045), (.016, -.17), (.024, -.19), (.008, -.262), (-.036, -.25), (-.028, -.19), (-.016, -.165), (-.016, -.045), (-.026, -.02)], cx + .2, AZ), .175, .203)
flat(2, "mixer", "chassis", "D@mixer-steel", oct_box(-.18, .18, -.475, -.128, .035), .035, .127)
flat(2, "mixer", "strip", "H@mixer-steel", oct_box(-.15, .15, -.385, -.245, .03), .127, .134)
flat(2, "mixer", "knob-band", "O@knob-plastic", [(-.12, -.32), (.02, -.32), (.02, -.3), (.05, -.3), (.05, -.32), (.12, -.32), (.12, -.265), (-.12, -.265)], .134, .15)
flat(2, "mixer", "crossfader-knob", "M@knob-plastic", octa(.02, -.428, .036), .127, .154)
flat(2, "phones", "phones", "V@phones-plastic", [(-.118, -.2), (-.098, -.22), (-.05, -.22), (-.03, -.2), (-.03, -.15), (-.052, -.128), (-.024, -.1), (.024, -.1), (.052, -.128), (.03, -.15), (.03, -.2), (.05, -.22), (.098, -.22), (.118, -.2), (.118, -.13), (.048, -.066), (-.048, -.066), (-.118, -.13)], .134, .173)
shell(2, "lid", "lid-wall", "H@case-laminate", .645, .05, .51, .06, .033, 0, .085)
flat(2, "lid", "lid-top", "D@case-laminate", oct_box(-.645, .645, .05, .51, .06), .085, .104)
flat(2, "lid", "lid-panel-l", "H@case-laminate", oct_box(-.617, -.022, .078, .482, .06), .104, .115)
flat(2, "lid", "lid-panel-r", "H@case-laminate", oct_box(.022, .617, .078, .482, .06), .104, .115)
flat(2, "lid", "lid-tape", "O@gaffer-tape", [(.24, .09), (.42, .09), (.42, .16), (.26, .16)], .115, .12)


def cross_frame(index, bone, name, finish, middle, half, bar, tube, v0, v1):
    """🇹 One stand arm as a T cut from a single plate, tube and top bar, and its foot bar; two whole H plates would hide each other in a circle."""
    swatch, _, material = finish.partition("@")
    a, b = .48 - bar, .48 + bar
    s.sheets[index].slab(bone, name, SWATCH[swatch], [(-a, -tube), (a, -tube), (a, middle - half), (b, middle - half), (b, middle + half), (a, middle + half), (a, tube), (-a, tube)], v0, v1, role="body", mat=material)
    limb(index, bone, f"{name}-foot", finish, octa(-.48, 0, .0163), middle - half, middle + half)


cross_frame(2, "x-a", "frame-a", "O@stand-steel", .0175, .185, .02, .0175, -.015, .017)
cross_frame(2, "x-b", "frame-b", "L@stand-steel", -.0175, .185, .02, .0175, -.017, .015)
side(2, "stand", "lock-hub", "C@knob-plastic", octa(0, .18217, .04), .235, .325)

# 1:500
shell(3, "case", "wall", "H@case-laminate", .653, -.518, -.042, .08, .045, 0, .133)
flat(3, "case", "channel", "D@case-foam", [(-.608, -.14), (.608, -.14), (.554, -.087), (-.554, -.087)], 0, .07)
for tag, cx in DECKS:
    way = -1 if tag == "l" else 1
    flat(3, f"deck-{tag}", f"cabinet-{tag}", "L@deck-alu", [(way * .176, -.473), (way * .554, -.473), (way * .608, -.419), (way * .608, -.14), (way * .176, -.14)], 0, .133)
    disc(3, f"platter-{tag}", f"ring-{tag}", "C@platter-alu", [(0, .168), (.03, .168)])
    flat(3, f"platter-{tag}", f"mat-{tag}", "D@felt", octa(cx, PZ, .092), .163, .172)
    flat(3, f"arm-{tag}", f"arm-blade-{tag}", "O@tonearm-alu", moved([(-.038, .03), (-.015, .07), (.015, .07), (.038, .03), (.038, -.03), (.023, -.06), (.023, -.25), (-.023, -.25), (-.023, -.06), (-.038, -.03)], cx + .2, AZ), .133, .203)
flat(3, "mixer", "mixer", "D@mixer-steel", [(-.176, -.473), (.176, -.473), (.176, -.14), (-.176, -.14)], 0, .132)
flat(3, "mixer", "crossfader", "M@knob-plastic", oct_box(-.12, .12, -.445, -.355, .03), .132, .15)
flat(3, "phones", "phones", "O@phones-plastic", oct_box(-.12, .12, -.235, -.13, .04), .132, .173)
shell(3, "lid", "lid-wall", "H@case-laminate", .653, .042, .518, .08, .045, 0, .07)
flat(3, "lid", "lid-top", "H@case-laminate", oct_box(-.653, .653, .042, .518, .08), .07, .115)
cross_frame(3, "x-a", "frame-a", "O@stand-steel", .0175, .185, .03, .03, -.015, .017)
cross_frame(3, "x-b", "frame-b", "L@stand-steel", -.0175, .185, .03, .03, -.017, .015)

s.finish(
    ["A second-hand DJ coffin open in the depot: an octagonal navy tray with a pale rim, two turntables whose platters are cyan light rings around dark octagonal mats, blade tonearms in holo, a dark mixer with one magenta crossfader knob and the headphones on its back; behind it the panelled lid with the X stand folded on top.",
     "Ein gebrauchtes DJ-Coffin-Case, offen im Depot: eine achteckige marineblaue Wanne mit hellem Rand, zwei Plattenspieler, deren Teller zyanblaue Lichtringe um dunkle achteckige Matten sind, Klingentonarme in Holo, ein dunkles Mischpult mit einem Crossfader-Knopf in Magenta und dem Kopfhörer auf seinem hinteren Ende; dahinter der gefelderte Deckel mit dem zusammengelegten X-Ständer.",
     "Tray and lid 1.29 m by 0.46 m with corners cut at 45 degrees, 133 mm and 115 mm deep; cabinets 0.45 m by 0.35 m, platters 332 mm as the only true circles, tonearms 0.33 m long; stand arms 0.96 m that open from 6 to 50 degrees and carry the tray at 0.9 m.",
     "Wanne und Deckel 1,29 m mal 0,46 m mit unter 45 Grad geschnittenen Ecken, 133 mm und 115 mm tief; Gehäuse 0,45 m mal 0,35 m, Teller 332 mm als einzige echte Kreise, Tonarme 0,33 m lang; Ständerarme 0,96 m, die sich von 6 auf 50 Grad öffnen und die Wanne auf 0,9 m tragen."],
    [["Tray and lid as hollow octagonal shells of 14 mm with pale rims, holo corner blades and four latches each, the replaced pair cyan; dent, torn sticker, stock label and tape as thin plates. Per deck a pale cabinet with a darker arm lane, cyan platter ring with a polished stretch, octagonal mat whose chevron print is rubbed off on the right deck, centre label and spindle, arm foot, tower and rest, kinked blade arm with counterweight, cyan headshell and cartridge, start button, target light, pitch slot and cap; the 45 adapter on the left deck only, its empty seat dark on the right. Mixer with four strips, knob columns on spines, the missing knob as a bare stretch, three cyan fader caps, label tape and the magenta crossfader knob. Headphones with pads, cups and half-octagon band; stand with two arms, bars, caps, sleeves, locking disc and cyan knob.",
      "Wanne und Deckel als hohle achteckige Schalen von 14 mm mit hellen Rändern, Eckklingen in Holo und je vier Verschlüssen, das ersetzte Paar zyanblau; Delle, abgerissener Aufkleber, Inventaretikett und Klebeband als dünne Platten. Je Laufwerk ein helles Gehäuse mit dunklerer Tonarmbahn, zyanblauer Tellerring mit blanker Strecke, achteckige Matte, deren Winkelaufdruck rechts abgerieben ist, Mitteletikett und Achse, Armsockel, Turm und Stütze, geknickter Klingenarm mit Gegengewicht, zyanblauer Headshell und System, Starttaste, Ziellicht, Pitchschlitz und Kappe; der 45er-Adapter nur links, rechts sein leerer dunkler Sitz. Mischpult mit vier Streifen, Knopfspalten auf Stegen, der fehlende Knopf als blanke Strecke, drei zyanblaue Faderkappen, Beschriftungsband und der Crossfader-Knopf in Magenta. Kopfhörer mit Polstern, Muscheln und halbem Achteckbügel; Ständer mit zwei Armen, Querrohren, Kappen, Hülsen, Rastscheibe und zyanblauem Knopf.",
      "Feet and rubber base of the cabinets and the stand axle, which no pose shows; hinge sockets, scratches, fader slots, latch wings.",
      "Füße und Gummiboden der Gehäuse und die Achse des Ständers, die keine Pose zeigt; Scharniertaschen, Kratzer, Faderschlitze, Flügel der Verschlüsse."],
     ["Shells of 20 mm with rim and corner blades, front latches, handles, two leads in the cable channel; decks with ring, mat, label, tower, blade arm with counterweight and headshell, start button, adapter or its empty seat; mixer flush with the bay, one channel plate and one master plate, three knob columns with the gap, the faders as one stepped cyan plate, crossfader field and magenta knob; headphones as two cups and band; lid with three panels and tape; stand arms with foot and top bars, disc and knob.",
      "Schalen von 20 mm mit Rand und Eckklingen, vordere Verschlüsse, Griffe, zwei Leitungen im Kabelkanal; Laufwerke mit Ring, Matte, Etikett, Turm, Klingenarm mit Gegengewicht und Headshell, Starttaste, Adapter oder sein leerer Sitz; Mischpult bündig im Fach, eine Kanal- und eine Summenplatte, drei Knopfspalten mit der Lücke, die Fader als eine gestufte zyanblaue Platte, Crossfaderfeld und Knopf in Magenta; Kopfhörer als zwei Muscheln und Bügel; Deckel mit drei Feldern und Klebeband; Ständerarme mit Fuß- und Auflagerohren, Scheibe und Knopf.",
      "Dividers, rear latches, dent, stickers, mat print, spindle, arm rest, cartridge, target light, pitch control, headphone lead, sleeves.",
      "Trennwände, hintere Verschlüsse, Delle, Aufkleber, Mattenaufdruck, Achse, Armstütze, Tonabnehmer, Ziellicht, Pitchregler, Kopfhörerkabel, Hülsen."],
     ["Shells of 33 mm without rims, two front latches, one lead; decks with cabinet, ring, mat, tower and a blade arm that includes counterweight and headshell; mixer with one plate, one notched knob band and the magenta knob of 72 mm; headphones as one horseshoe; lid with two panels and the tape; each stand arm a T cut from a single plate with its foot bar, hub cyan.",
      "Schalen von 33 mm ohne Ränder, zwei vordere Verschlüsse, eine Leitung; Laufwerke mit Gehäuse, Ring, Matte, Turm und einem Klingenarm samt Gegengewicht und Headshell; Mischpult mit einer Platte, einem gekerbten Knopfband und dem Knopf in Magenta von 72 mm; Kopfhörer als ein Hufeisen; Deckel mit zwei Feldern und dem Klebeband; jeder Ständerarm ein T aus einer einzigen Platte mit seinem Fußrohr, Nabe zyanblau.",
      "Rims, corner blades, handles, catches, start buttons, adapter, faders, mat label, stock label.",
      "Ränder, Eckklingen, Griffe, Gegenstücke, Starttasten, Adapter, Fader, Mattenetikett, Inventaretikett."],
     ["Tray as a shell of 45 mm with an open cable channel, two pale cabinet blocks with the cyan rings of 336 mm as signature and dark mats, tonearms as blades of 46 mm; mixer block with the crossfader as a magenta plate of 90 by 240 mm; headphones one plate; lid one hollow shell; stand arms as two T plates with their foot bars.",
      "Wanne als Schale von 45 mm mit offenem Kabelkanal, zwei helle Gehäuseblöcke mit den zyanblauen Ringen von 336 mm als Kennzeichen und dunklen Matten, Tonarme als Klingen von 46 mm; Mischpultblock mit dem Crossfader als Platte in Magenta von 90 mal 240 mm; Kopfhörer eine Platte; Deckel eine hohle Schale; Ständerarme als zwei T-Platten mit ihren Fußrohren.",
      "Leads, latches, knobs, arm towers, lid panels, tape, hub of the stand.",
      "Leitungen, Verschlüsse, Knöpfe, Armtürme, Deckelfelder, Klebeband, Nabe des Ständers."]])
fine_lines(s, {50: 0.1, 100: 0.08, 200: 0.06, 500: 0.04}, {50: 0.07, 100: 0.07, 200: 0.06, 500: 0.04})
paint_order(s)
