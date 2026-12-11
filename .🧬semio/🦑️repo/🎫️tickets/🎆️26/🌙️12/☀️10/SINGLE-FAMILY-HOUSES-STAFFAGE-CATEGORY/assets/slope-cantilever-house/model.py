"""🏠️ The slope cantilever house as hand-chosen numbers and the prisms of each drawing scale (python3, stdlib only).

World frame: x ahead = downhill = south, y up (0 = terrace at the entrance), z left = east. Metres.
"""
import math
from kernel import Prism, rect

SLOPE = 0.25
"""⛰️ Fall of the natural terrain along +x (25 %)."""

X_PLOT, Z_PLOT, Y_DATUM = (-12.0, 16.0), (-8.0, 15.0), -4.5
"""🗺️ The plot along x and z and the flat datum under the site model."""

X_TERRACE = (0.0, 6.0)
"""🌿️ The level garden terrace at y = 0 between the house front and the infinity edge."""

X_BOX, Z_BOX = (-8.0, 10.0), (-3.0, 3.0)
"""📦️ The upper storey: a 6 x 18 m box, 8 m back span and 10 m cantilever beyond x = 0."""

X_BAR, Z_BAR = (-8.0, 0.0), (-3.0, 11.0)
"""🧱️ The lower storey: an 8 x 14 m bar across the slope."""

Y_CELLAR, Y_GROUND, Y_UPPER = -2.85, 0.15, 3.35
"""🪜️ Finished floor levels of cellar, ground floor and upper floor."""

Y_CELLAR_BASE, Y_GROUND_SLAB, Y_SOFFIT, Y_BAR_ROOF, Y_BAR_PARAPET = -3.15, -0.25, 2.95, 3.40, 3.70
"""📏️ Underside of the cellar slab, underside of the ground slab, soffit of the upper floor slab, bar roof surface and bar parapet."""

Y_CEILING, Y_ROOF, Y_PARAPET = 6.05, 6.50, 6.65
"""🏔️ Upper ceiling, box roof surface and box parapet (top of the bridge walls)."""

T_WALL, T_INS, T_RC = 0.40, 0.15, 0.25
"""🧱️ Exterior wall: 150 mm insulation with render outside 250 mm reinforced concrete."""

X_GLASS, LOGGIA = 7.6, 2.4
"""🪟️ Outer face of the glazed front of the upper storey and the depth of the loggia in front of it."""

TINY, TINY_Y, TINY_X0, TINY_STEP, TINY_N = 0.4, 4.75, -7.0, 1.25, 14
"""🔲️ The row of 0.4 x 0.4 m windows in the bridge walls: size, sill level, first centre, spacing, count."""

STAIR_Z, STAIR_UP, STAIR_DOWN = (-2.6, -1.5), (-5.8, 18, 0.27), (-1.48, 17, 0.27)
"""🪜️ Stair strip along the west wall; flight up (start x, risers, going towards +x) and flight down to the cellar (top x, risers, going towards -x)."""

POOL_X, POOL_Z, POOL_DEPTH, POOL_WALL, WATER_Y = (2.5, 5.75), (3.8, 10.5), 1.42, 0.25, -0.02
"""🏊️ Water of the infinity pool in plan, floor depth below the terrace, shell thickness and water level."""

PIPE_D, PIPE_FOOT, PIPE_TOP = 0.273, (11.6, -1.0), (9.5, 0.4)
"""🔴️ The signal-red pipe: outer diameter, foot (x, z) on the slope and top (x, z) under the cantilever tip."""

SWING_X, SWING_Z, SWING_SEAT_Y = 4.0, 1.2, 0.5
"""🎠️ Swing pivot under the soffit and seat height over the terrace."""

TONE = {"concrete": 0.74, "insulation": 0.9, "glass": 0.32, "soil": 0.58, "lawn": 0.8, "paving": 0.86, "water": 0.5, "red-steel": 0.38, "oak": 0.62, "screed": 0.82, "gravel": 0.7, "drywall": 0.93, "steel": 0.3, "aluminium": 0.45}
"""🎨️ Grey tone of every material."""

DENSITY = {"concrete": 2500, "insulation": 60, "glass": 1125, "soil": 1800, "lawn": 1800, "paving": 2300, "water": 1000, "red-steel": 7850, "oak": 700, "screed": 1400, "gravel": 1700, "drywall": 300, "steel": 7850, "aluminium": 900}
"""⚖️ Density in kg/m3 used for the masses (glass: 18 mm of glass in a 40 mm triple unit; drywall and aluminium frames: hollow constructions)."""


def terrain_y(x):
    """⛰️ Natural terrain level at x."""
    return -SLOPE * (x - 3.0)


def tiny_centres(first, last):
    """🔲️ Centres of the tiny windows with index first..last."""
    return [TINY_X0 + TINY_STEP * k for k in range(first, last + 1)]


def tiny_holes(first, last):
    """🕳️ The tiny window holes in (x, y)."""
    return [rect(c - TINY / 2, c + TINY / 2, TINY_Y, TINY_Y + TINY) for c in tiny_centres(first, last)]


def stair_profile(x0, y0, risers, going, rise, waist=0.18, direction=1):
    """🪜️ Side profile (x, y) of a straight flight with a sloped soffit, rising from (x0, y0) along `direction`."""
    top = [(x0, y0)]
    for n in range(risers):
        top.append((x0 + direction * going * n, y0 + rise * (n + 1)))
        if n < risers - 1:
            top.append((x0 + direction * going * (n + 1), y0 + rise * (n + 1)))
    end_x, end_y = top[-1]
    slope = rise / going
    drop = waist * math.hypot(going, rise) / going
    bearing = 0.2
    return top + [(end_x + direction * bearing, end_y), (end_x + direction * bearing, end_y - rise - drop + slope * bearing), (x0 + direction * drop / slope, y0)]


def ramp_profile(x0, y0, x1, y1, waist=0.2):
    """📐️ Side profile (x, y) of a flight generalised to a wedge."""
    return [(x0, y0), (x1, y1), (x1, y1 - waist), (x0 + (x1 - x0) * 0.08, y0)]


def pipe_axis(count):
    """🔴️ Centre line of the pipe: a circular arc that leaves the slope leaning and arrives vertically under the soffit; (x, y, z) from foot to top."""
    fx, fz = PIPE_FOOT
    tx, tz = PIPE_TOP
    drop = Y_SOFFIT - terrain_y(fx)
    reach = math.hypot(fx - tx, fz - tz)
    theta = 2 * math.atan(reach / drop)
    radius = drop / math.sin(theta)
    dx, dz = (fx - tx) / reach, (fz - tz) / reach
    points = []
    for n in range(count):
        a = (theta + math.radians(5)) * (1 - n / (count - 1))
        out = radius * (1 - math.cos(a))
        points.append((tx + dx * out, Y_SOFFIT - radius * math.sin(a), tz + dz * out))
    return points, radius, theta


def build(scale):
    """🏗️ The prisms of the house and its site at one scale, coarser scales being their own abstraction."""
    level = {50: 0, 100: 1, 200: 2, 500: 3}[scale]
    layered, fine = level <= 1, level == 0
    out = []

    def add(id, ax, poly, lo, hi, mat, **kw):
        kw.setdefault("tone", TONE[mat])
        out.append(Prism(id, ax, poly, lo, hi, mat, **kw))

    def box(id, x, y, z, mat, ax=None, **kw):
        ext = {"x": x[1] - x[0], "y": y[1] - y[0], "z": z[1] - z[0]}
        ax = ax or min(ext, key=ext.get)
        poly = {"z": rect(x[0], x[1], y[0], y[1]), "x": rect(y[0], y[1], z[0], z[1]), "y": rect(z[0], z[1], x[0], x[1])}[ax]
        lo, hi = {"x": x, "y": y, "z": z}[ax]
        add(id, ax, poly, lo, hi, mat, **kw)

    def wall(id, ax, outer, inward, ins_poly, rc_poly, region, bone="house", holes=(), rc_holes=None, face=None):
        rc_holes = holes if rc_holes is None else rc_holes
        if layered:
            add(id + "-insulation", ax, ins_poly, outer, outer + inward * T_INS, "insulation", bone=bone, holes=holes, region=region, face=face)
            add(id + "-concrete", ax, rc_poly, outer + inward * T_INS, outer + inward * T_WALL, "concrete", bone=bone, holes=rc_holes)
        else:
            add(id, ax, ins_poly if ax == "z" else rc_poly, outer, outer + inward * T_WALL, "concrete", bone=bone, holes=holes if level < 3 else [h for h in holes if abs(h[2][0] - h[0][0]) > 0.5 or ax == "x"], region=region, face=face)

    x0, x1 = X_PLOT
    z0, z1 = Z_PLOT
    bx0, bx1 = X_BOX
    bz0, bz1 = Z_BOX
    rz1 = Z_BAR[1]
    t0, t1 = X_TERRACE
    zb = bz1 - T_INS if layered else bz1
    i, w = T_INS, T_WALL

    ground = dict(bone="site", role="ground")
    add("terrain-uphill", "z", [(x0, Y_DATUM), (bx0, Y_DATUM), (bx0, terrain_y(bx0)), (x0, terrain_y(x0))], z0, z1, "lawn", region="terrain", face="+y", **ground)
    side = [(bx0, Y_DATUM), (t0, Y_DATUM), (t0, terrain_y(t0)), (bx0, terrain_y(bx0))]
    add("terrain-west", "z", side, z0, bz0, "lawn", region="terrain", face="+y", **ground)
    add("terrain-east", "z", side, rz1, z1, "lawn", region="terrain", face="+y", **ground)
    add("terrain-downhill", "z", [(t1, Y_DATUM), (x1, Y_DATUM), (x1, terrain_y(x1)), (t1, terrain_y(t1))], z0, z1, "lawn", region="terrain", face="+y", **ground)
    box("terrain-under-cellar", (bx0, 0), (Y_DATUM, Y_CELLAR_BASE), (bz0, bz1), "soil", ax="y", inside=True, **ground)
    box("terrain-under-bar", (bx0, 0), (Y_DATUM, Y_GROUND_SLAB), (bz1, rz1), "soil", ax="y", inside=True, **ground)
    px0, px1 = POOL_X[0] - POOL_WALL, t1
    pz0, pz1 = POOL_Z[0] - POOL_WALL, POOL_Z[1] + POOL_WALL
    pool_floor = -POOL_DEPTH
    terrace = [(z0, t0), (z1, t0), (z1, t1), (pz1, t1), (pz1, px0), (pz0, px0), (pz0, t1), (z0, t1)]
    box("terrain-under-pool", (px0, px1), (Y_DATUM, pool_floor - POOL_WALL), (pz0, pz1), "soil", ax="y", inside=True, **ground)
    deck_z1, path_x = rz1 + 0.3, (0.6, 2.1)
    if level <= 1:
        top = -0.15
        add("terrain-terrace", "y", terrace, Y_DATUM, top, "soil", **ground)
        deck = [(bz0, t0), (deck_z1, t0), (deck_z1, t1), (pz1, t1), (pz1, px0), (pz0, px0), (pz0, t1), (bz0, t1)]
        if fine:
            add("paving-terrace", "y", rect(bz0, bz1, t0, t1), top, 0, "paving", region="terrain", face="+y", **ground)
            add("paving-pool-deck", "y", [(bz1, t0), (deck_z1, t0), (deck_z1, t1), (pz1, t1), (pz1, px0), (pz0, px0), (pz0, t1), (bz1, t1)], top, 0, "paving", region="terrain", face="+y", **ground)
        else:
            add("paving-terrace", "y", deck, top, 0, "paving", region="terrain", face="+y", **ground)
        add("paving-path", "y", rect(z0, bz0, *path_x), top, 0, "paving", region="terrain", face="+y", **ground)
        add("lawn-terrace-east", "y", rect(deck_z1, z1, t0, t1), top, 0, "lawn", region="terrain", face="+y", **ground)
        if fine:
            add("lawn-terrace-wall-strip", "y", rect(z0, bz0, t0, path_x[0]), top, 0, "lawn", region="terrain", face="+y", **ground)
            add("lawn-terrace-west", "y", rect(z0, bz0, path_x[1], t1), top, 0, "lawn", region="terrain", face="+y", **ground)
        else:
            add("lawn-terrace-west", "y", [(z0, t0), (bz0, t0), (bz0, t1), (z0, t1), (z0, path_x[1]), (bz0 - 0.001, path_x[1]), (bz0 - 0.001, path_x[0]), (z0, path_x[0])], top, 0, "lawn", region="terrain", face="+y", **ground)
    else:
        add("terrain-terrace", "y", terrace, Y_DATUM, 0, "lawn", region="terrain", face="+y", **ground)

    shell = dict(bone="site", inside=False)
    ring_top = -0.05 if level <= 1 else 0.0
    if level <= 2:
        add("pool-shell", "y", rect(pz0, pz1, px0, px1), pool_floor, ring_top if level <= 1 else WATER_Y - 0.03, "concrete", holes=[rect(POOL_Z[0], POOL_Z[1], POOL_X[0], POOL_X[1])], **shell)
        box("pool-floor", (px0, px1), (pool_floor - POOL_WALL, pool_floor), (pz0, pz1), "concrete", ax="y", inside=True, bone="site")
    else:
        add("pool-shell", "y", rect(pz0, pz1, px0, px1), pool_floor - POOL_WALL, WATER_Y - 0.4, "concrete", inside=True, bone="site")
    if fine:
        add("pool-coping", "y", [(pz0, px0), (pz1, px0), (pz1, px1), (POOL_Z[1], px1), (POOL_Z[1], POOL_X[0]), (POOL_Z[0], POOL_X[0]), (POOL_Z[0], px1), (pz0, px1)], ring_top, 0, "paving", bone="site", region="terrain", face="+y", role="ground")
    if level <= 1:
        steps = [(pool_floor, POOL_Z[0])]
        count, going, rise = (4, 0.3, 0.28) if fine else (2, 0.6, 0.56)
        for n in range(count):
            steps += [(pool_floor + rise * (count - n), POOL_Z[0] + going * n), (pool_floor + rise * (count - n), POOL_Z[0] + going * (n + 1))]
        steps.append((pool_floor, POOL_Z[0] + going * count))
        add("pool-steps", "x", steps, POOL_X[0], POOL_X[0] + 1.2, "concrete", bone="site", inside=True)
        gutter = [(t1, -1.3), (t1 + 0.7, -1.3), (t1 + 0.7, -0.7), (t1 + 0.55, -0.7), (t1 + 0.55, -1.15), (t1, -1.15)] if fine else [(t1, -1.3), (t1 + 0.7, -1.3), (t1 + 0.7, -0.85), (t1, -0.85)]
        add("pool-overflow-gutter", "z", gutter, pz0, pz1, "concrete", bone="site")
    water_floor = pool_floor if level <= 2 else WATER_Y - 0.4
    add("pool-water", "y", rect(POOL_Z[0], POOL_Z[1], POOL_X[0], POOL_X[1]) if level <= 2 else rect(pz0, pz1, px0, px1), water_floor, WATER_Y, "water", bone="pool-water", role="ground", region="pool-water", face="+y")
    wall_top = 0.9
    if level <= 2:
        box("garden-wall-west", (0, T_RC), (0, wall_top), (z0, bz0), "concrete", ax="x", bone="site", role="ground")
        box("garden-wall-east", (0, T_RC), (0, wall_top), (rz1, z1), "concrete", ax="x", bone="site", role="ground")

    hb0, hb1 = tiny_holes(0, 5), tiny_holes(6, TINY_N - 1)
    full = lambda d: [(bx0 + d, Y_CELLAR_BASE), (-d, Y_CELLAR_BASE), (-d, Y_SOFFIT), (0, Y_SOFFIT), (0, Y_PARAPET), (bx0 + d, Y_PARAPET)]
    plate = [(bx0, Y_CELLAR_BASE), (0, Y_CELLAR_BASE), (0, Y_PARAPET), (bx0, Y_PARAPET)]
    cant = rect(0, bx1, Y_SOFFIT, Y_PARAPET)
    wall("west-wall", "z", bz0, 1, plate, full(i), "wall-west", holes=hb0, face="-z")
    wall("west-bridge-wall", "z", bz0, 1, cant, cant, "wall-west", bone="cantilever", holes=hb1, face="-z")
    wall("east-bridge-wall", "z", bz1, -1, cant, cant, "wall-east", bone="cantilever", holes=hb1, face="+z")
    doors_east = [rect(-7.45, -6.55, Y_GROUND, Y_GROUND + 2.1), rect(-2.5, -1.6, Y_GROUND, Y_GROUND + 2.1)]
    if layered:
        add("east-wall-insulation", "z", [(bx0, Y_BAR_PARAPET), (bx0 + i, Y_BAR_PARAPET), (bx0 + i, Y_BAR_ROOF), (-i, Y_BAR_ROOF), (-i, Y_BAR_PARAPET), (0, Y_BAR_PARAPET), (0, Y_PARAPET), (bx0, Y_PARAPET)], bz1, bz1 - i, "insulation", holes=hb0, region="wall-east", face="+z")
        add("east-cellar-insulation", "z", rect(bx0, 0, Y_CELLAR_BASE, Y_GROUND_SLAB), bz1, bz1 - i, "insulation", inside=True)
        add("east-wall-concrete", "z", full(i), bz1 - i, bz1 - w, "concrete", holes=hb0 + doors_east)
    else:
        add("east-wall", "z", plate, bz1, bz1 - w, "concrete", holes=(hb0 if level < 3 else []) + (doors_east if level < 3 else []), region="wall-east", face="+z")

    study = rect(4.25, 5.55, -0.2, 1.4)
    wall("north-wall", "x", bx0, 1, rect(Y_CELLAR_BASE, Y_PARAPET, bz0 + i, bz1 - i), rect(Y_CELLAR_BASE, Y_PARAPET, bz0 + w, bz1 - w), "wall-north", holes=[study], face="-x")
    wall("north-bar-wall", "x", bx0, 1, rect(Y_GROUND_SLAB, Y_BAR_PARAPET, bz1 - i, rz1 - i), rect(Y_GROUND_SLAB, Y_BAR_PARAPET, zb, rz1 - w), "wall-north", face="-x")
    lintel = Y_GROUND + 2.4
    hall, door = rect(Y_GROUND, lintel, -2.2, -0.2), rect(Y_GROUND, Y_GROUND + 2.1, 0.3, 1.3)
    bed1, bed2 = rect(Y_GROUND, lintel, 3.3, 6.1), rect(Y_GROUND, lintel, 6.9, 10.3)
    wall("south-wall", "x", 0, -1, rect(Y_CELLAR_BASE, Y_SOFFIT, bz0 + i, bz1 - i), rect(Y_CELLAR_BASE, Y_SOFFIT, bz0 + w, bz1 - w), "wall-south", holes=[hall, door], face="+x")
    wall("south-bar-wall", "x", 0, -1, rect(Y_GROUND_SLAB, Y_BAR_PARAPET, bz1 - i, rz1 - i), rect(Y_GROUND_SLAB, Y_BAR_PARAPET, zb, rz1 - w), "wall-south", holes=[bed1, bed2], face="+x")
    end = rect(bx0, 0, Y_GROUND_SLAB, Y_BAR_PARAPET)
    wall("east-end-wall", "z", rz1, -1, end, rect(bx0 + i, -i, Y_GROUND_SLAB, Y_BAR_PARAPET), "wall-east", face="+z")

    ix0, ix1, iz0, iz1 = bx0 + w, -w, bz0 + w, bz1 - w
    sz0, sz1 = STAIR_Z
    up_x, up_n, up_g = STAIR_UP
    dn_x, dn_n, dn_g = STAIR_DOWN
    up_end, dn_end = up_x + up_g * (up_n - 1), dn_x - dn_g * (dn_n - 1)
    notch = lambda a, b: [(iz0, ix0), (iz1, ix0), (iz1, ix1), (iz0, ix1), (iz0, b), (sz1, b), (sz1, a), (iz0, a)]
    floor = dict(inside=True)
    box("cellar-slab", (ix0, ix1), (Y_CELLAR_BASE, Y_CELLAR), (iz0, iz1), "concrete", ax="y", **floor)
    fin = 0.15
    def slab(id, poly, y0, y1, bone="house", region=None, face=None, finish="screed", top_region=None, inside=True):
        if fine:
            add(id, "y", poly, y0, y1 - fin if finish == "screed" else y0 + 0.22, "concrete", bone=bone, inside=inside, region=region, face=face)
            add(id + ("-floor" if finish == "screed" else "-build-up"), "y", poly, y1 - fin if finish == "screed" else y0 + 0.22, y1, finish, bone=bone, inside=inside, region=top_region, face="+y" if top_region else None)
        else:
            add(id, "y", poly, y0, y1, "concrete", bone=bone, inside=inside, region=top_region or region, face="+y" if top_region else face)
    slab("ground-slab", notch(dn_end, dn_x), Y_GROUND_SLAB, Y_GROUND)
    slab("ground-slab-bar", rect(zb, rz1 - w, ix0, ix1), Y_GROUND_SLAB, Y_GROUND)
    slab("upper-slab", [(iz0, ix0), (iz1, ix0), (iz1, 0), (iz0, 0), (iz0, up_end), (sz1, up_end), (sz1, up_x), (iz0, up_x)], Y_SOFFIT, Y_UPPER)
    slab("cantilever-slab", rect(iz0, iz1, 0, bx1), Y_SOFFIT, Y_UPPER, bone="cantilever", region="soffit", face="-y", inside=False)
    slab("bar-roof", rect(zb, rz1 - w, ix0, ix1), Y_SOFFIT, Y_BAR_ROOF, finish="gravel", top_region="roof", inside=False)
    slab("box-roof", rect(iz0, iz1, ix0, 0), Y_CEILING, Y_ROOF, finish="gravel", top_region="roof", inside=False)
    slab("cantilever-roof", rect(iz0, iz1, 0, bx1 - T_RC), Y_CEILING, Y_ROOF, bone="cantilever", finish="gravel", top_region="roof", inside=False)
    box("roof-fascia", (bx1 - T_RC, bx1), (Y_CEILING, Y_PARAPET), (iz0, iz1), "concrete", ax="x", bone="cantilever", region="wall-south", face="+x")

    glass = dict(role="glazing", region="glazing")
    gx = X_GLASS
    def pane(id, ax, at, a, b, bone="house", thick=0.048, frame=0.06, inside=False):
        if fine and frame:
            ring = rect(a[0], a[1], b[0], b[1])
            hole = rect(a[0] + frame, a[1] - frame, b[0] + frame, b[1] - frame)
            add(id + "-frame", ax, ring, at - 0.035, at + 0.035, "aluminium", bone=bone, holes=[hole], inside=inside)
            add(id, ax, hole, at - thick / 2, at + thick / 2, "glass", bone=bone, inside=inside, **glass)
        else:
            add(id, ax, rect(a[0], a[1], b[0], b[1]), at - thick / 2, at + thick / 2, "glass", bone=bone, inside=inside, sheet=level == 3, **glass)
    pane("front-glazing-fixed-west", "x", gx - 0.035, (Y_UPPER, Y_CEILING), (iz0, iz0 + 1.3), bone="cantilever", frame=0)
    pane("front-glazing-fixed-east", "x", gx - 0.035, (Y_UPPER, Y_CEILING), (iz1 - 1.3, iz1), bone="cantilever", frame=0)
    at = -T_INS - 0.05
    pane("hall-glazing", "x", at, (hall[0][0], hall[2][0]), (hall[0][1], hall[2][1]))
    pane("bedroom-glazing", "x", at, (bed1[0][0], bed1[2][0]), (bed1[0][1], bed1[2][1]))
    pane("master-glazing", "x", at, (bed2[0][0], bed2[2][0]), (bed2[0][1], bed2[2][1]))
    pane("study-window", "x", bx0 + T_INS + 0.05, (study[0][0], study[2][0]), (study[0][1], study[2][1]))
    if level <= 2:
        for side_name, zc in (("west", bz0 + T_INS + 0.05), ("east", bz1 - T_INS - 0.05)):
            for k, c in enumerate(tiny_centres(0, TINY_N - 3)):
                add(f"tiny-window-{side_name}-{k + 1}", "z", rect(c - TINY / 2, c + TINY / 2, TINY_Y, TINY_Y + TINY), zc - 0.024, zc + 0.024, "glass", bone="house" if c < 0 else "cantilever", **glass)
    if level <= 2:
        box("entrance-door", (-T_INS - 0.11, -T_INS - 0.04), (door[0][0], door[2][0]), (door[0][1], door[2][1]), "oak", ax="x")
    else:
        box("entrance-door", (-T_INS - 0.14, -T_INS - 0.04), (door[0][0], door[2][0]), (door[0][1], door[2][1]), "oak", ax="x")
    rail_x = bx1 - 0.1
    add("loggia-railing", "x", rect(Y_UPPER, Y_UPPER + 1.1, iz0, iz1), rail_x - 0.02, rail_x, "glass", bone="cantilever", sheet=True, **glass)

    inner = dict(inside=True)
    part = 0.15 if level <= 1 else 0.2
    if level <= 2:
        rise_up, rise_dn = (Y_UPPER - Y_GROUND) / up_n, (Y_GROUND - Y_CELLAR) / dn_n
        if level <= 1:
            n_up, n_dn = (up_n, dn_n) if fine else (up_n // 2, dn_n // 2 + 1)
            g_up, g_dn = up_g * (up_n - 1) / (n_up - 1), dn_g * (dn_n - 1) / (n_dn - 1)
            add("stair-up", "z", stair_profile(up_x, Y_GROUND, n_up, g_up, (Y_UPPER - Y_GROUND) / n_up), sz0, sz1, "concrete", **inner)
            add("stair-down", "z", stair_profile(dn_end, Y_CELLAR, n_dn, g_dn, (Y_GROUND - Y_CELLAR) / n_dn), sz0, sz1, "concrete", **inner)
        else:
            add("stair-up", "z", ramp_profile(up_x, Y_GROUND, up_end, Y_UPPER), sz0, sz1, "concrete", **inner)
            add("stair-down", "z", ramp_profile(dn_end, Y_CELLAR, dn_x, Y_GROUND), sz0, sz1, "concrete", **inner)
        gy0, gy1 = Y_GROUND, Y_SOFFIT
        doorway = lambda a, b: rect(a, b, gy0, gy0 + 2.1)
        def partition(id, ax, at, span, y, openings=(), mat="drywall", bone="house"):
            poly = [(span[0], y[0])]
            for a, b in sorted(openings):
                poly += [(a, y[0]), (a, y[0] + 2.1), (b, y[0] + 2.1), (b, y[0])]
            poly += [(span[1], y[0]), (span[1], y[1]), (span[0], y[1])]
            add(id, ax, poly if ax == "z" else [(p[1], p[0]) for p in poly], at, at + part, mat, bone=bone, **inner)
        partition("corridor-wall", "x", -6.4, (zb, 9.5), (gy0, gy1))
        partition("bath-wall", "x", -4.6, (zb, 9.35), (gy0, gy1), [(3.2, 4.1), (7.0, 7.9)] if level <= 1 else [])
        partition("bedroom-wall", "z", 6.4, (-6.25, ix1), (gy0, gy1))
        partition("bath-end-wall", "z", 9.35, (-6.25, -4.45), (gy0, gy1))
        partition("cellar-wall", "z", 0.0, (ix0, ix1), (Y_CELLAR, Y_GROUND_SLAB), [(-3.0, -2.1)] if level <= 1 else [])
        uy = (Y_UPPER, Y_CEILING)
        partition("study-wall", "x", -4.15, (-1.35, iz1), uy, [(-1.2, -0.3)] if level <= 1 else [])
        partition("study-side-wall", "z", -1.5, (ix0, -4.15 + part), uy)
        partition("bathroom-wall", "z", 0.45, (-4.15 + part, -1.75 + part), uy, [(-3.0, -2.1)] if level <= 1 else [])
        partition("bathroom-end-wall", "x", -1.75, (0.45 + part, iz1), uy)
    if level <= 1:
        box("stair-balustrade", (-4.0, up_end), (Y_UPPER, Y_UPPER + 1.0), (sz1, sz1 + 0.02), "glass", ax="z", sheet=True, inside=True, role="glazing")
        box("kitchen-counter", (0.3, 3.9), (Y_UPPER, Y_UPPER + 0.9), (iz1 - 0.65, iz1), "oak", ax="y", bone="cantilever", **inner)
        box("kitchen-island", (0.7, 3.1), (Y_UPPER, Y_UPPER + 0.9), (0.2, 1.1), "oak", ax="y", bone="cantilever", **inner)
    if fine:
        leaf = 0.045
        for name, ax, at, a in (("door-corridor", "z", bz1 - T_INS - 0.05, (-7.45, -6.55)), ("door-bedroom", "z", bz1 - T_INS - 0.05, (-2.5, -1.6))):
            add(name, ax, rect(a[0], a[1], Y_GROUND, Y_GROUND + 2.1), at - leaf, at, "oak", **inner)
        for name, at, a, y in (("door-bath", -4.6 + 0.1, (3.2, 4.1), Y_GROUND), ("door-master-bath", -4.6 + 0.1, (7.0, 7.9), Y_GROUND), ("door-study", -4.15 + 0.1, (-1.2, -0.3), Y_UPPER)):
            add(name, "x", rect(y, y + 2.1, a[0], a[1]), at - leaf, at, "oak", **inner)
        add("door-bathroom", "z", rect(-3.0, -2.1, Y_UPPER, Y_UPPER + 2.1), 0.5, 0.5 + leaf, "oak", **inner)
        add("door-cellar", "z", rect(-3.0, -2.1, Y_CELLAR, Y_CELLAR + 2.1), 0.05, 0.05 + leaf, "oak", **inner)
    return out
