"""🪡️ Pen of worker `manga-f` (loaded by a sheet with `exec`, on top of `d-kit.py`): one `Pen` holds the drawing sheet or the body of a figure at one scale, so a sheet types every part once (`figure(p, scale)`) and the part is written as the 2D loft shape of the three views and as the 3D solid.

Nothing here draws anything: every section, point and radius is typed by hand in the sheet, in grounded rest-pose metres (x ahead, y up, z left) or, for parts on a bone that rests inclined or lying (a child carried at rest, a stroller), in the frame of that bone (along it, across it, lateral). The pen only changes the frame and serialises.

@see ./d-kit.py — rows, shadow strips and corners
@see ./author.py — the serialiser that runs the sheets
"""
exec(compile(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "d-kit.py")).read(), "d-kit.py", "exec"))

ROUND = ((-1, 0.04), (-0.72, 0.694), (0, 1), (0.72, 0.694), (1, 0.04))


class Pen:
    """🖋️ The sheet `a` (or None) and the body `m` (or None) of one figure at one scale."""

    def __init__(self, slug, a, m, scale):
        self.a, self.m, self.k, self.scale, self.rows = a, m, Kit(slug), scale, []
        self.lift = (a or m).lift

    def row(self, id, bone, swatch, along, sections, e=3, material=None, **o):
        """🥖️ A boxy body typed in grounded rest-pose metres (options as the rows of `d-kit.py`)."""
        self.rows.append((id, bone, swatch, along, sections, e, material, o))

    def limb(self, id, bone, swatch, sections, e=3, material=None, **o):
        """🦴️ A body typed in the frame of its bone: sections `(along, across, lateral, half across, half lateral)`."""
        axes, world = self.k.along(bone, self.lift, sections)
        self.rows.append((id, bone, swatch, axes, world, e, material, o))

    def at(self, bone, point):
        """🌍️ A point typed in the frame of a bone in grounded rest-pose metres."""
        return self.k.world(bone, self.lift, point)

    def done(self):
        if self.a:
            lay(self.a, self.k, self.rows)
        if self.m:
            build(self.m, self.k, self.rows, self.scale)
        self.rows = []

    def cone(self, id, bone, swatch, p0, p1, r, material, r1=0.0, views=ALL, on=None, dz=0.0, role="body", flat=True, solid=True):
        """📌️ A spike (or with `r1` a tapered round member) between two hand-placed points: a capsule in the body, a round two-section loft in the drawing."""
        if self.a and flat:
            axes, sections = tube(p0, p1, r)
            sections[1] = (*p1, max(r1, 0.0006), max(r1, 0.0006))
            self.k.flat(self.a, views, id, bone, swatch, axes, sections, None, dz=dz, role=role, on=on)
        if self.m and solid:
            self.m.cap(id, bone, swatch, p0, p1, r, r1, role=role, material=material)

    def ball(self, id, bone, swatch, centre, radii, material, views=ALL, on=None, dz=0.0, role="body", flat=True, solid=True, rot=()):
        """🥚️ An ellipsoid typed by centre and semi-axes along x, y, z: the ellipsoid in the body, a round loft of five sections in the drawing."""
        if self.a and flat:
            sections = [(centre[0], centre[1] + radii[1] * t, centre[2], radii[0] * w, radii[2] * w) for t, w in ROUND]
            self.k.flat(self.a, views, id, bone, swatch, "y", sections, None, dz=dz, role=role, on=on)
        if self.m and solid:
            self.m.ball(id, bone, swatch, centre, radii, rot=rot, role=role, material=material)

    def el(self, *args, **kw):
        if self.a:
            self.a.add("elevation", *args, **kw)

    def fr(self, *args, **kw):
        if self.a:
            self.a.add("front", *args, **kw)

    def pl(self, *args, **kw):
        if self.a:
            self.a.add("plan", *args, **kw)


def sheet(slug, figure):
    """📄️ The two entry points `author.py` asks of a sheet, both running the one hand-typed `figure(p, scale)`."""
    def draw(a, scale):
        p = Pen(slug, a, None, scale)
        figure(p, scale)
        p.done()

    def model(m, scale):
        p = Pen(slug, None, m, scale)
        figure(p, scale)
        p.done()

    return draw, model
