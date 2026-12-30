"""🖋️ Authors the generation2d example documents into the live tree."""
import json, pathlib, sys

ROOT = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else pathlib.Path(__file__).resolve().parents[9]
SUBSET = ROOT / "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples"

VARIADIC = {"math.expression", "list.interleave"}


class Graph:
    def __init__(self):
        self.widgets, self.wires, self.depth, self.outputs = [], [], {}, []

    def slider(self, id, label, value, low, high, step=1):
        self.widgets.append(f'  input-slider id={id} label="{label}" value={value} min={low} max={high} step={step}')
        self.depth[id] = 0
        return f"{id}@number"

    def node(self, id, kind, port, **inputs):
        params, ports, sources = [], [], []
        for name, value in inputs.items():
            name = name.lstrip("_")
            ports.append(name)
            if isinstance(value, str) and "@" in value:
                self.wires.append((value, f"{id}@{json.dumps(name) if name.isdigit() else name}"))
                sources.append(value.split("@")[0])
            else:
                schema, atom = ("text", f"text={json.dumps(value, ensure_ascii=False)}") if isinstance(value, str) else ("number", f"decimal={value}")
                params.append(f'    "{name}" {{dict=[ {{key="$schema" value {{text="{schema}"}}}} {{key="value" value {{{atom}}}}} ]}}')
        listed = " ".join(f'"{name}"' for name in ports if kind not in VARIADIC or name != "formula")
        rows = "\n".join(params)
        self.widgets.append(f"  neuron id={id} neuron-kind={kind} preview=true input-ports=[ {listed} ] output-ports=[ ]\n  params [key:TEXT value:BLOCK] {{\n{rows}{chr(10) if rows else ''}  }}")
        self.depth[id] = 1 + max((self.depth[source] for source in sources), default=0)
        return f"{id}@{port}"

    def draw(self, id, kind, **inputs):
        return self.node(id, f"draw.{kind}", "draw.drawing", **inputs)

    def expression(self, id, formula, *variables):
        return self.node(id, "math.expression", "result", formula=formula, **{f"_{index}": value for index, value in enumerate(variables)})

    def text(self):
        self.depth["preview"] = 1 + max(self.depth.values())
        columns = {}
        layout = []
        for id, depth in self.depth.items():
            row = columns.get(depth, 0)
            columns[depth] = row + 1
            layout.append(f"  {id}={{x={depth * 240} y={row * 160}}}")
        synapses = [f"  s{index + 1} {source}->{target}" for index, (source, target) in enumerate(self.wires + [(o, "preview") for o in self.outputs])]
        return "\n".join(["semio procedural.generation2d.dsl v1", "schema=flow.host_snapshot", "camera {", "  x=0 y=0 zoom=1", "}", "widgets {", *self.widgets,
                          "  output-preview id=preview expanded=[ ]", "  preview [key:TEXT value:BLOCK] {", "  }", "}", "layout={", *layout, "}",
                          "synapses [id:TEXT wire:WIRE] {", *synapses, "}", "generations [id:TEXT name:TEXT values:MAP] {", "}", ""])


def rgb(prefix, hex, alpha=1.0):
    return {f"{prefix}{part}": round(int(hex[at:at + 2], 16) / 255, 3) for part, at in zip("RGB", (0, 2, 4))} | {f"{prefix}A": alpha}


def fill(g, id, drawing, color, alpha=1.0):
    return g.draw(id, "style.fill", drawing=drawing, **rgb("color", color, alpha))


def stroke(g, id, drawing, color, width, alpha=1.0, **more):
    return g.draw(id, "style.stroke", drawing=drawing, width=width, **rgb("color", color, alpha), **more)


def gear():
    g = Graph()
    teeth = g.slider("teeth", "Teeth", 18, 8, 32)
    radius = g.slider("radius", "Root Radius", 95, 70, 120)
    holes = g.slider("holes", "Spoke Holes", 6, 3, 8)
    bore = g.slider("bore", "Bore Radius", 16, 8, 22)
    body = g.draw("body", "shape.circle", cx=0, cy=0, r=radius)
    width = g.expression("tooth_width", "pi*a/b", radius, teeth)
    left = g.expression("tooth_left", "-pi*a/(2*b)", radius, teeth)
    top = g.expression("tooth_top", "-(a+14)", radius)
    tooth = g.draw("tooth", "shape.roundedRect", x=left, y=top, width=width, height=20, radius=3)
    ring = g.draw("teeth_ring", "array.polar", drawing=tooth, count=teeth, cx=0, cy=0)
    outline = g.draw("outline", "bool.union", a=body, b=ring)
    offset = g.expression("hole_offset", "-a*0.58", radius)
    size = g.expression("hole_radius", "a*0.17", radius)
    hole = g.draw("hole", "shape.circle", cx=0, cy=offset, r=size)
    spokes = g.draw("hole_ring", "array.polar", drawing=hole, count=holes, cx=0, cy=0)
    axle = g.draw("axle", "shape.circle", cx=0, cy=0, r=bore)
    key_top = g.expression("key_top", "-(a+6)", bore)
    key = g.draw("keyway", "shape.rect", x=-4, y=key_top, width=8, height=12)
    opening = g.draw("bore_cut", "bool.union", a=axle, b=key)
    voids = g.draw("voids", "group.merge", a=opening, b=spokes)
    part = g.draw("part", "bool.difference", a=outline, b=voids)
    g.outputs = [stroke(g, "edge", fill(g, "steel", part, "8fa3bf"), "1f2a3d", 2.5, join="round")]
    return g


def facade():
    g = Graph()
    floors = g.slider("floors", "Floors", 4, 2, 6)
    bays = g.slider("bays", "Bays", 6, 3, 9)
    window = g.slider("window_width", "Window Width", 22, 14, 30)
    height = g.slider("window_height", "Window Height", 36, 24, 44)
    wall_x = g.expression("wall_left", "-(a*20+10)", bays)
    wall_w = g.expression("wall_width", "a*40+20", bays)
    wall_y = g.expression("wall_top", "-(a*56+30)/2", floors)
    wall_h = g.expression("wall_height", "a*56+86", floors)
    x = g.expression("window_left", "-a*20+(40-b)/2", bays, window)
    mid = g.expression("window_middle", "-a*20+20", bays)
    springing = g.expression("springing", "-(a*56+30)/2+22+b/2", floors, window)
    body_h = g.expression("window_body", "a-b/2", height, window)
    radius = g.expression("arch_radius", "a/2", window)
    lower = g.draw("window_box", "shape.rect", x=x, y=springing, width=window, height=body_h)
    arch = g.draw("window_arch", "shape.circle", cx=mid, cy=springing, r=radius)
    opening = g.draw("opening", "bool.union", a=lower, b=arch)
    bar_x = g.expression("bar_left", "a-1.25", mid)
    bar_top = g.expression("bar_top", "a-b/2", springing, window)
    bar_y = g.expression("transom_top", "a-1.25", springing)
    mullion = g.draw("mullion", "shape.rect", x=bar_x, y=bar_top, width=2.5, height=height)
    transom = g.draw("transom", "shape.rect", x=x, y=bar_y, width=window, height=2.5)
    bars = g.draw("bars", "bool.union", a=mullion, b=transom)
    pane = g.draw("pane", "bool.difference", a=opening, b=bars)
    openings = g.draw("openings", "array.grid", drawing=opening, columns=bays, rows=floors, dx=40, dy=56)
    panes = g.draw("panes", "array.grid", drawing=pane, columns=bays, rows=floors, dx=40, dy=56)
    sill_x = g.expression("sill_left", "a-3", x)
    sill_y = g.expression("sill_top", "a+b-c/2+2", springing, height, window)
    sill_w = g.expression("sill_width", "a+6", window)
    sill = g.draw("sill", "shape.rect", x=sill_x, y=sill_y, width=sill_w, height=4)
    sills = g.draw("sills", "array.grid", drawing=sill, columns=bays, rows=floors, dx=40, dy=56)
    door_x = g.expression("door_left", "-a*20+6", bays)
    door_mid = g.expression("door_middle", "-a*20+20", bays)
    door_y = g.expression("door_springing", "-(a*56+30)/2+a*56+50", floors)
    door_box = g.draw("door_box", "shape.rect", x=door_x, y=door_y, width=28, height=36)
    door_arch = g.draw("door_arch", "shape.circle", cx=door_mid, cy=door_y, r=14)
    door = g.draw("door", "bool.union", a=door_box, b=door_arch)
    doors = g.draw("doors", "array.linear", drawing=door, count=bays, dx=40, dy=0)
    block = g.draw("block", "shape.rect", x=wall_x, y=wall_y, width=wall_w, height=wall_h)
    holes = g.draw("holes", "group.merge", a=openings, b=doors)
    cut = g.draw("cut", "group.merge", a=holes, b=sills)
    wall = g.draw("wall", "bool.difference", a=block, b=cut)
    cornice_x = g.expression("cornice_left", "a-8", wall_x)
    cornice_w = g.expression("cornice_width", "a+16", wall_w)
    cornice_y = g.expression("cornice_top", "a-12", wall_y)
    plinth_y = g.expression("plinth_top", "a+b", wall_y, wall_h)
    cornice = g.draw("cornice", "shape.rect", x=cornice_x, y=cornice_y, width=cornice_w, height=12)
    plinth = g.draw("plinth", "shape.rect", x=cornice_x, y=plinth_y, width=cornice_w, height=10)
    cornices = g.draw("cornices", "group.merge", a=cornice, b=plinth)
    trim = g.draw("trim", "group.merge", a=cornices, b=sills)
    g.outputs = [
        stroke(g, "mortar", fill(g, "brick", wall, "c8694a"), "7a3524", 1.5),
        fill(g, "glass", panes, "3f6f99"),
        fill(g, "stone", trim, "4a3b36"),
        fill(g, "timber", doors, "2f4a3f"),
    ]
    return g


def mounting_plate():
    g = Graph()
    width = g.slider("width", "Width", 200, 140, 260)
    height = g.slider("height", "Height", 120, 90, 160)
    bolt = g.slider("hole_radius", "Hole Radius", 8, 4, 10)
    slot = g.slider("slot_length", "Slot Length", 56, 20, 70)
    corner = g.slider("corner_radius", "Corner Radius", 16, 0, 30)
    left = g.expression("left", "-a/2", width)
    right = g.expression("right", "a/2", width)
    top = g.expression("top", "-a/2", height)
    bottom = g.expression("bottom", "a/2", height)
    plate = g.draw("plate", "shape.roundedRect", x=left, y=top, width=width, height=height, radius=corner)
    hole_x = g.expression("hole_x", "-a/2+22", width)
    hole_y = g.expression("hole_y", "-a/2+22", height)
    pitch_x = g.expression("pitch_x", "a-44", width)
    pitch_y = g.expression("pitch_y", "a-44", height)
    hole = g.draw("hole", "shape.circle", cx=hole_x, cy=hole_y, r=bolt)
    holes = g.draw("holes", "array.grid", drawing=hole, columns=2, rows=2, dx=pitch_x, dy=pitch_y)
    start = g.expression("slot_start", "-a/2", slot)
    end = g.expression("slot_end", "a/2", slot)
    web = g.draw("slot_web", "shape.rect", x=start, y=-10, width=slot, height=20)
    first = g.draw("slot_first", "shape.circle", cx=start, cy=0, r=10)
    second = g.draw("slot_second", "shape.circle", cx=end, cy=0, r=10)
    ends = g.draw("slot_ends", "bool.union", a=first, b=second)
    groove = g.draw("slot", "bool.union", a=web, b=ends)
    cuts = g.draw("cuts", "group.merge", a=holes, b=groove)
    part = g.draw("part", "bool.difference", a=plate, b=cuts)
    bore_left = g.expression("bore_left", "a-b", hole_x, bolt)
    bore_right = g.expression("bore_right", "a+b", hole_x, bolt)
    bore_y = g.expression("bore_y", "a/2-22", height)
    label = dict(size=10, decimals=0)
    g.outputs = [
        stroke(g, "outline", fill(g, "sheet", part, "b9cbe0"), "23395b", 1.5),
        g.draw("width_dimension", "shape.dimension", x1=left, y1=top, x2=right, y2=top, offset=22, **label),
        g.draw("height_dimension", "shape.dimension", x1=right, y1=top, x2=right, y2=bottom, offset=22, **label),
        g.draw("hole_dimension", "shape.dimension", x1=bore_left, y1=bore_y, x2=bore_right, y2=bore_y, offset=-42, **label),
    ]
    return g


def sunset():
    g = Graph()
    radius = g.slider("radius", "Sun Radius", 90, 60, 120)
    stripes = g.slider("stripes", "Stripes", 6, 3, 10)
    gap = g.slider("gap", "Stripe Thickness", 5, 2, 8)
    waves = g.slider("waves", "Waves", 7, 3, 10)
    crown = g.expression("sun_top", "-20-a", radius)
    base = g.expression("sun_base", "-20+a", radius)
    horizon = g.expression("horizon", "-20+a+8", radius)
    step = g.expression("stripe_step", "a/b", radius, stripes)
    first = g.expression("first_stripe", "-20+a/(2*b)", radius, stripes)
    sun = g.draw("sun", "shape.circle", cx=0, cy=-20, r=radius)
    stripe = g.draw("stripe", "shape.rect", x=-130, y=first, width=260, height=gap)
    blinds = g.draw("blinds", "array.linear", drawing=stripe, count=stripes, dx=0, dy=step)
    disc = g.draw("disc", "bool.difference", a=sun, b=blinds)
    bar = g.draw("bar", "shape.rect", x=-160, y=horizon, width=320, height=5)
    bars = g.draw("bars", "array.linear", drawing=bar, count=waves, dx=0, dy=11)
    depth = g.expression("sea_depth", "a*11", waves)
    basin = g.draw("basin", "shape.ellipse", cx=0, cy=horizon, rx=160, ry=depth)
    sea = g.draw("sea", "bool.intersection", a=basin, b=bars)
    shore = g.expression("sea_end", "a+b*11", horizon, waves)
    g.outputs = [
        g.draw("sky_light", "gradient.linear", drawing=disc, x1=0, y1=crown, x2=0, y2=base, **rgb("start", "ffd23f"), **rgb("end", "d7267f")),
        g.draw("water_light", "gradient.linear", drawing=sea, x1=0, y1=horizon, x2=0, y2=shore, **rgb("start", "2bb3b1"), **rgb("end", "1b2a63")),
    ]
    return g


def badge():
    g = Graph()
    scallops = g.slider("scallops", "Scallops", 28, 14, 48)
    radius = g.slider("radius", "Badge Radius", 100, 70, 130)
    stars = g.slider("stars", "Stars", 12, 3, 16)
    year = g.slider("year", "Year", 2026, 2000, 2100)
    disc = g.draw("disc", "shape.circle", cx=0, cy=0, r=radius)
    bump_r = g.expression("bump_radius", "1.15*pi*a/b", radius, scallops)
    bump_y = g.expression("bump_offset", "-a", radius)
    bump = g.draw("bump", "shape.circle", cx=0, cy=bump_y, r=bump_r)
    bumps = g.draw("bumps", "array.polar", drawing=bump, count=scallops, cx=0, cy=0)
    outer = g.draw("outer", "bool.union", a=disc, b=bumps)
    inner = g.expression("inner_radius", "a*0.74", radius)
    hole = g.draw("centre", "shape.circle", cx=0, cy=0, r=inner)
    star_y = g.expression("star_offset", "-a*0.87", radius)
    star_r = g.expression("star_radius", "a*0.075", radius)
    star_i = g.expression("star_core", "a*0.032", radius)
    star = g.draw("star", "shape.star", cx=0, cy=star_y, outer=star_r, inner=star_i, count=5)
    crown = g.draw("crown", "array.polar", drawing=star, count=stars, cx=0, cy=0)
    voids = g.draw("voids", "group.merge", a=hole, b=crown)
    seal = g.draw("seal", "bool.difference", a=outer, b=voids)
    reach = g.expression("glow_radius", "a*1.15", radius)
    gold = g.draw("gold", "gradient.radial", drawing=seal, cx=0, cy=0, r=reach, **rgb("start", "ffeaa0"), **rgb("end", "b8770e"))
    ring_o = g.expression("ring_outer", "a*0.68", radius)
    ring_i = g.expression("ring_inner", "a*0.63", radius)
    band = g.draw("band", "shape.ring", cx=0, cy=0, outer=ring_o, inner=ring_i)
    size = g.expression("title_size", "a*0.3", radius)
    baseline = g.expression("title_baseline", "a*0.02", radius)
    title = g.draw("title", "text", x=0, y=baseline, text="semio", size=size, align="center")
    written = g.node("year_text", "text.fromNumber", "text", number=year, decimals=0)
    small = g.expression("year_size", "a*0.18", radius)
    under = g.expression("year_baseline", "a*0.32", radius)
    date = g.draw("date", "text", x=0, y=under, text=written, size=small, align="center")
    g.outputs = [stroke(g, "rim", gold, "8a5606", 1.5), fill(g, "navy", band, "1d2d50"), title, date]
    return g


def string_art():
    g = Graph()
    radius = g.slider("radius", "Radius", 130, 80, 150)
    nails = g.slider("nails", "Nails", 96, 48, 144)
    skip = g.slider("skip", "Thread Skip", 37, 11, 47)
    width = g.slider("thread", "Thread Width", 0.6, 0.2, 2, 0.1)
    hoop = g.draw("hoop", "shape.circle", cx=0, cy=0, r=radius)
    pins = g.node("pins", "draw.path.divide", "points", drawing=hoop, count=nails)
    turned = g.node("turned", "list.rotate", "rotated", list=pins, amount=skip)
    weave = g.node("weave", "list.interleave", "interleaved", _0=pins, _1=turned)
    thread = g.draw("thread_path", "path.polyline", points=weave)
    half = g.expression("second_skip", "floor(a/8)+1", nails)
    near = g.node("near", "list.rotate", "rotated", list=pins, amount=half)
    rim_weave = g.node("rim_weave", "list.interleave", "interleaved", _0=pins, _1=near)
    rim_thread = g.draw("rim_path", "path.polyline", points=rim_weave)
    outer = g.expression("frame_outer", "a+7", radius)
    inner = g.expression("frame_inner", "a+1", radius)
    frame = g.draw("frame", "shape.ring", cx=0, cy=0, outer=outer, inner=inner)
    g.outputs = [
        g.draw("blue_thread", "style.stroke", drawing=thread, width=width, **rgb("color", "3346a8", 0.8)),
        g.draw("coral_thread", "style.stroke", drawing=rim_thread, width=width, **rgb("color", "e4572e", 0.8)),
        fill(g, "wood", frame, "6b4a2f"),
    ]
    return g


EXAMPLES = [
    ("parametric-gear", "⚙️", "Parametric Gear", "Parametrisches Zahnrad", gear),
    ("arched-facade", "🏛️", "Arched Facade", "Bogenfassade", facade),
    ("mounting-plate", "🔩️", "Mounting Plate", "Montageplatte", mounting_plate),
    ("retro-sunset", "🌅️", "Retro Sunset", "Retro-Sonnenuntergang", sunset),
    ("seal-badge", "🏅️", "Seal Badge", "Siegelplakette", badge),
    ("string-art", "🕸️", "String Art", "Fadenbild", string_art),
]

RS = '''//! 📚️ Example `{id}`.

use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

pub const ID: &str = "{id}";
pub fn label() -> LocalizedLabel {{
    LocalizedLabel::native("{en}", "{de}")
}}
pub const ICON: &str = "file";
pub const PRIMARY_TEXT: &str = include_str!("🖼️assets/🗣️.dsl.semio");
pub fn source() -> ExampleSource {{
    ExampleSource::new(ID, label(), PRIMARY_TEXT, ICON)
}}
'''
TS = '''/** 📚️ Example `{id}`. */
export const id = "{id}";
export const label = {{ en: "{en}", de: "{de}" }} as const;
export const icon = "file";
'''

if __name__ == "__main__":
    for id, emoji, en, de, author in EXAMPLES:
        folder = SUBSET / f"{emoji}{id}"
        for name, content in (("🖼️assets/🗣️.dsl.semio", author().text()), ("🦀️.rs", RS.format(id=id, en=en, de=de)), ("🟦️.ts", TS.format(id=id, en=en, de=de))):
            (folder / name).parent.mkdir(parents=True, exist_ok=True)
            (folder / name).write_text(content, encoding="utf-8")
        print(folder.name, len(author().text()))
