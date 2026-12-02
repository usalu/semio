"""🧵️ Row driver of the manga sheets of worker `manga-d` (loaded by a sheet with `exec`, on top of `c-kit.py`): a sheet types its bodies as rows `(id, bone, swatch, along, sections, exponent, material, options)` in grounded rest-pose metres and this driver writes every row as the 2D loft shape of the three views and as the 3D loft solid, with the shadow planes the row asks for.

Nothing here draws anything: every section is typed by hand in the sheet. Options of a row: `role`, `region`, `dz` (paint lift), `lift` (paint lift per view, for limbs that reach in front of the trunk in the default pose), `views`, `far` (swatch of the elevation when the row is the far-side limb), `shade` `(swatch, part of the elevation strip, part of the front strip[, part of the plan strip])`, `near` (False: no elevation strip, the row is hidden behind its twin), `flat` (False: 3D only), `solid` (False: 2D only), `on` (sections of the body a stroke lies on).

@see ./c-kit.py — frames, strips, ribbons
@see ./author.py — the serialiser that runs the sheets
"""
exec(compile(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "c-kit.py")).read(), "c-kit.py", "exec"))

ALL = ("elevation", "front", "plan")
SIDES = (("l", 1), ("r", -1))
AHEAD, LEFT = (1, 1, 0), (2, 1, 2)
PROUD = {"50": 0.13, "100": 0.15, "200": 0.2, "500": 0.2}


def lay(a, k, rows):
    """🖌️ The rows as 2D loft shapes with their shadow strips."""
    for id, bone, swatch, along, sections, e, _, o in rows:
        if o.get("flat") is False:
            continue
        views = o.get("views", ALL)
        common = {"role": o.get("role", "body"), "region": o.get("region"), "on": o.get("on")}
        rise = lambda view: o.get("dz", 0) + o.get("lift", {}).get(view, 0)
        for view in views:
            k.flat(a, (view,), id, bone, o.get("far", swatch) if view == "elevation" else swatch, along, sections, e, dz=rise(view), **common)
        shade = o.get("shade")
        if shade:
            common = {"role": "texture", "region": o.get("region")}
            if "elevation" in views and o.get("near", True) and shade[1]:
                k.flat(a, ("elevation",), id + "-shade", bone, shade[0], along, strip(sections, AHEAD, shade[1]), e, dz=rise("elevation") + 0.001, **common)
            if "front" in views and shade[2]:
                k.flat(a, ("front",), id + "-shade", bone, shade[0], along, strip(sections, LEFT, shade[2]), e, dz=rise("front") + 0.001, **common)
            if "plan" in views and len(shade) > 3:
                k.flat(a, ("plan",), id + "-shade", bone, shade[0], along, strip(sections, AHEAD, shade[3]), e, dz=rise("plan") + 0.001, **common)


def build(m, k, rows, scale):
    """🗿️ The rows as 3D loft solids with their proud shadow corners."""
    for id, bone, swatch, along, sections, e, material, o in rows:
        if o.get("solid") is False:
            continue
        k.solid(m, id, bone, swatch, along, sections, e, material=material, role=o.get("role", "body"))
        shade = o.get("shade")
        if shade and scale != "500":
            k.solid(m, id + "-shade", bone, shade[0], along, corner(sections, PROUD[scale] + o.get("proud", 0), o.get("keep", 0.88)), o.get("boxy", 10), material=material, role="texture")


def spikes(m, bone, swatch, crown, tips, prefix="hair-spike", start=0.45):
    """🦔️ Cones from a crown point to hand-placed tips `((x, y, z), radius)`."""
    for i, (tip, r) in enumerate(tips):
        base = tuple(crown[j] + (tip[j] - crown[j]) * start for j in range(3))
        m.cap(f"{prefix}-{i + 1}", bone, swatch, base, tip, r, 0)


def cone(base, tip, r, thin=0.0015):
    """📍️ A spike between two hand-placed points as a loft: the pair of section axes across it and its two sections, so the same spike can be drawn (`Kit.flat`) and modelled (`Kit.solid`)."""
    d = unit(tuple(tip[j] - base[j] for j in range(3)))
    e1 = unit(cross((0, 1, 0) if abs(d[1]) < 0.9 else (1, 0, 0), d))
    return (e1, cross(d, e1)), [(*base, r, r), (*tip, thin, thin)]
