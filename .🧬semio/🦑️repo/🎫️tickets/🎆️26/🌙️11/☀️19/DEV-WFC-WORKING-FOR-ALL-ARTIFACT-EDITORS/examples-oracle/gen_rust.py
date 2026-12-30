"""Writes the new examples' plugin files into a staging tree that mirrors `🗿️artifacts`."""

import json, os, sys

import engine, printers, problems
import design_bitmap, design_grid2d, design_grid3d, design_graph
from layout import FOLDER, examples_dir

OUT = sys.argv[1]


def write(path, content):
    path = os.path.join(OUT, path)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, "w", encoding="utf-8").write(content)


def q(value):
    return json.dumps(value, ensure_ascii=False)


def f(value):
    text = repr(float(value))
    assert "e" not in text, text
    return text


def snake(example_id):
    return example_id.replace("-", "_")


def common(e, doc, module):
    """The id, icon, seed and label block every example's Rust module opens with."""
    return f"""pub const ID: &str = {q(e['id'])};
pub const ICON: &str = {q(e['icon'])};
pub const SEED: u64 = {e['seed']};

pub fn label() -> LocalizedLabel {{
    LocalizedLabel::native({q(e['label'][0])}, {q(e['label'][1])})
}}
"""


def asset_source(folder):
    return f"""pub const PRIMARY_TEXT: &str = include_str!("🖼️assets/{folder}/🗣️.dsl.semio");

pub fn source() -> ExampleSource {{
    ExampleSource::new(ID, label(), PRIMARY_TEXT, ICON)
}}
"""


TESTS_HOOK = """
//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🧩️example/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
"""


def ts(e, emoji, asset_folder=None):
    out = f"""/** {emoji} Example `{e['id']}` — the TypeScript metadata twin of `🦀️.rs`, same id, label, icon and seed. */
export const id = {q(e['id'])};
export const label = {{ en: {q(e['label'][0])}, de: {q(e['label'][1])} }} as const;
export const icon = {q(e['icon'])};
export const seed = {e['seed']};
"""
    if asset_folder:
        out += f'export const dslPath = new URL("./🖼️assets/{asset_folder}/🗣️.dsl.semio", import.meta.url);\n'
    return out


#region bitmap
BITMAP_DOCS = {
    "brick-wall": ("🧱️", "a running-bond sample of bricks in three shades; the overlapping model keeps every course level and\n//! every joint one pixel wide while brick lengths and shades are free."),
    "city-skyline": ("🌃️", "a night skyline with lit windows and stars; the `ground` colour anchors the street to the bottom\n//! row of a non-periodic output, so towers of new heights grow from it."),
    "celtic-knots": ("🪢️", "a plait of two strand colours broken by walls; the overlapping model re-ties it into new knotwork\n//! on a periodic square."),
}


def bitmap_doc(e):
    return dict(seed=e["seed"], input_width=len(e["rows"][0]), input_height=len(e["rows"]), pixels=[c for row in e["index"] for c in row], width=e["width"], height=e["height"], periodic=e["periodic"], n=e["n"], symmetry=e["symmetry"], periodic_input=e.get("periodic_input", True),
                ground=None if e["ground"] is None else e["order"].index(e["ground"]), palette=[e["colors"][c] for c in e["order"]])


def bitmap():
    for e in design_bitmap.ALL:
        folder, doc = FOLDER[e["id"]], bitmap_doc(e)
        base = f"{examples_dir('bitmap')}/{folder}"
        emoji, about = BITMAP_DOCS[e["id"]]
        rows = "".join(f"    {q(row)},\n" for row in e["rows"])
        palette = ", ".join(f"BitmapColor::opaque({r}, {g}, {b})" for r, g, b in doc["palette"])
        ground = "None" if doc["ground"] is None else f"Some({doc['ground']})"
        write(f"{base}/🦀️.rs", f"""//! {emoji} Example `{e['id']}` — {about}

use crate::schema::snapshot::{{BitmapColor, BitmapInput, BitmapOutputSpec, BitmapOverlappingModel, BitmapSnapshot, BitmapSolver, WFC_BITMAP_DOCUMENT_SCHEMA}};
use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

{common(e, doc, 'bitmap')}
{asset_source(folder)}
/// 🔤️ The palette's keys, in index order.
pub const KEYS: &str = {q(e['order'])};

/// 🖼️ The hand-drawn sample, one character per pixel.
pub const ROWS: [&str; {len(e['rows'])}] = [
{rows}];

/// 🎨️ The sample's palette indices, row-major.
pub fn indices() -> Vec<u8> {{
    ROWS.iter().flat_map(|row| row.chars()).map(|key| KEYS.chars().position(|known| known == key).expect("every sample character names a palette key") as u8).collect()
}}

/// 🧩️ The authored problem spec; the committed `🗣️.dsl.semio` asset is its print.
pub fn snapshot() -> BitmapSnapshot {{
    BitmapSnapshot {{
        schema: WFC_BITMAP_DOCUMENT_SCHEMA.into(),
        seed: SEED,
        solver: BitmapSolver::default(),
        input: BitmapInput {{ width: {doc['input_width']}, height: {doc['input_height']}, palette: vec![{palette}], pixels: indices() }},
        output: BitmapOutputSpec {{ width: {e['width']}, height: {e['height']}, periodic: {str(e['periodic']).lower()} }},
        model: BitmapOverlappingModel {{ pattern_size: {e['n']}, symmetry: {e['symmetry']}, periodic_input: {str(doc['periodic_input']).lower()}, ground: {ground} }},
        pinned: Vec::new(),
        restricted: Vec::new(),
    }}
}}
{TESTS_HOOK}""")
        write(f"{base}/🟦️.ts", ts(e, emoji, folder))
        write(f"{base}/🖼️assets/{folder}/🗣️.dsl.semio", printers.bitmap(doc))
        write(f"{base}/🧪️tests/🧩️example/🦀️.rs", f"""//! 🧪️ `{e['id']}` — the committed asset is the print of the authored spec, and the sample is well formed.

use crate::examples::{snake(e['id'])}::{{indices, snapshot, KEYS, PRIMARY_TEXT, ROWS, SEED}};
use crate::standards::v1::subsets::any::io::text::snapshot::{{parse_dsl, print_dsl}};

#[test]
fn committed_asset_is_the_print_of_the_authored_spec() {{
    assert_eq!(print_dsl(&snapshot()), PRIMARY_TEXT, "🗣️.dsl.semio must be regenerated from the Rust builder, never hand-edited");
    assert_eq!(parse_dsl(PRIMARY_TEXT).expect("committed asset parses"), snapshot());
}}

#[test]
fn the_sample_is_rectangular_and_uses_its_whole_palette() {{
    assert!(ROWS.iter().all(|row| row.chars().count() == ROWS[0].chars().count()));
    let buffer = indices();
    assert!((0..KEYS.chars().count()).all(|color| buffer.contains(&(color as u8))));
    assert_eq!(snapshot().seed, SEED);
}}

#[test]
fn the_example_solves_without_contradiction() {{
    let commit = crate::inferences::solve_with_clock(&snapshot(), semio_framework_job::logical_now_us).expect("the job completes");
    assert!(!commit.contradiction, "a bundled example must be satisfiable");
}}
""")
#endregion bitmap


#region grid2d
TILE_ART = """//! 🖊️ Shared authoring of the drawn grid2d examples: a tile is a base drawing with one connector
//! character per side, placed in quarter turns; two tiles may be neighbours exactly when the facing
//! connectors agree.

use crate::schema::snapshot::{WfcAdjacencyRule2d, WfcColor, WfcDirection2d, WfcPathSegment, WfcPoint2, WfcTile2d, WfcTileMedia2d, WfcVectorPath};

/// 🖍️ One mark of a drawing, in unit tile space.
pub enum Mark {
    Fill(WfcColor, &'static [(f64, f64)]),
    Line(WfcColor, f64, &'static [(f64, f64)]),
    Disc(WfcColor, f64, f64, f64),
}

/// 🧩️ A drawing and its connectors in north, east, south, west order.
pub struct Base {
    pub sockets: &'static str,
    pub marks: &'static [Mark],
}

/// 🀄️ One authored tile: a base placed after `turns` clockwise quarter turns.
pub struct Tile {
    pub id: &'static str,
    pub label: &'static str,
    pub weight: f64,
    pub base: &'static Base,
    pub turns: u8,
}

/// 🔌️ The tile's connectors after its turns, in north, east, south, west order.
pub fn sockets(tile: &Tile) -> [u8; 4] {
    let base = tile.base.sockets.as_bytes();
    std::array::from_fn(|side| base[(side + 4 - usize::from(tile.turns % 4)) % 4])
}

fn turned((mut x, mut y): (f64, f64), turns: u8) -> WfcPoint2 {
    for _ in 0..turns {
        (x, y) = (1.0 - y, x);
    }
    WfcPoint2 { x, y }
}

fn polyline(points: &[(f64, f64)], turns: u8) -> Vec<WfcPathSegment> {
    points.iter().enumerate().map(|(index, &point)| if index == 0 { WfcPathSegment::MoveTo { to: turned(point, turns) } } else { WfcPathSegment::LineTo { to: turned(point, turns) } }).collect()
}

/// ⭕️ A circle as four cubic arcs.
fn circle(centre: WfcPoint2, radius: f64) -> Vec<WfcPathSegment> {
    const KAPPA: f64 = 0.552_284_749_8;
    let at = |x: f64, y: f64| WfcPoint2 { x: centre.x + x * radius, y: centre.y + y * radius };
    let arc = |ax: f64, ay: f64, bx: f64, by: f64, x: f64, y: f64| WfcPathSegment::CubicTo { ctrl1: at(ax, ay), ctrl2: at(bx, by), to: at(x, y) };
    vec![
        WfcPathSegment::MoveTo { to: at(1.0, 0.0) },
        arc(1.0, KAPPA, KAPPA, 1.0, 0.0, 1.0),
        arc(-KAPPA, 1.0, -1.0, KAPPA, -1.0, 0.0),
        arc(-1.0, -KAPPA, -KAPPA, -1.0, 0.0, -1.0),
        arc(KAPPA, -1.0, 1.0, -KAPPA, 1.0, 0.0),
        WfcPathSegment::Close,
    ]
}

fn path(mark: &Mark, turns: u8) -> WfcVectorPath {
    match *mark {
        Mark::Fill(color, points) => {
            let mut segments = polyline(points, turns);
            segments.push(WfcPathSegment::Close);
            WfcVectorPath { segments, fill: Some(color), stroke: None, stroke_width: 0.0 }
        }
        Mark::Line(color, width, points) => WfcVectorPath { segments: polyline(points, turns), fill: None, stroke: Some(color), stroke_width: width },
        Mark::Disc(color, x, y, radius) => WfcVectorPath { segments: circle(turned((x, y), turns), radius), fill: Some(color), stroke: None, stroke_width: 0.0 },
    }
}

/// 🀄️ The document's tiles, sorted by id.
pub fn tiles(authored: &[Tile]) -> Vec<WfcTile2d> {
    let mut tiles: Vec<WfcTile2d> = authored
        .iter()
        .map(|tile| WfcTile2d { id: tile.id.into(), label: Some(tile.label.into()), weight: tile.weight, media: WfcTileMedia2d::Vector { paths: tile.base.marks.iter().map(|mark| path(mark, tile.turns)).collect() }, symmetry: Default::default() })
        .collect();
    tiles.sort_by(|left, right| left.id.cmp(&right.id));
    tiles
}

/// ⛓️ Every ordered pair whose facing connectors agree, in the two canonical directions, sorted by id.
pub fn rules(authored: &[Tile]) -> Vec<WfcAdjacencyRule2d> {
    let mut rules = Vec::new();
    for a in authored {
        for b in authored {
            let (first, second) = (sockets(a), sockets(b));
            for (agree, direction, slug) in [(first[1] == second[3], WfcDirection2d::Right, "right"), (first[2] == second[0], WfcDirection2d::Bottom, "bottom")] {
                if agree {
                    rules.push(WfcAdjacencyRule2d { id: format!("rule-{slug}-{}-{}", a.id, b.id), tile_a_id: a.id.into(), tile_b_id: b.id.into(), direction, allowed: true });
                }
            }
        }
    }
    rules.sort_by(|left, right| left.id.cmp(&right.id));
    rules
}
"""

GRID2D_DOCS = {
    "circuit-board": ("🔌️", "a printed circuit board that wraps on both axes: traces, bends, junctions, pads, resistors and\n//! four-tile chips whose inner connectors only fit each other."),
    "castle-plan": ("🏰️", "a castle floor plan from corner-matched tiles: every tile states which of its corners are hall,\n//! so walls, turrets, windows and gates always close; the border cells are restricted to open grounds."),
    "rail-tracks": ("🚂️", "a railway across a landscape: straights, curves, switches, crossings, stations and buffer stops\n//! that never leave a rail end dangling inside the grid."),
}


def mark_rust(mark):
    points = lambda ps: "&[" + ", ".join(f"({f(x)}, {f(y)})" for x, y in ps) + "]"
    if mark[0] == "fill":
        return f"Mark::Fill({mark[1]}, {points(mark[2])})"
    if mark[0] == "line":
        return f"Mark::Line({mark[1]}, {f(mark[2])}, {points(mark[3])})"
    return f"Mark::Disc({mark[1]}, {f(mark[2])}, {f(mark[3])}, {f(mark[4])})"


def constant(name):
    return name.upper().replace("-", "_")


def grid2d():
    base = examples_dir("grid2d")
    write(f"{base}/🖊️tile-art/🦀️.rs", TILE_ART)
    for e in design_grid2d.ALL:
        folder = f"{base}/{FOLDER[e['id']]}"
        emoji, about = GRID2D_DOCS[e["id"]]
        used = [name for name in e["bases"] if any(t["base"] == name for t in e["tiles"])]
        inks = sorted({m[1] for name in used for m in e["bases"][name][1]})
        ink_rust = "".join(f"const {ink}: WfcColor = WfcColor {{ r: {e['inks'][ink][0]}, g: {e['inks'][ink][1]}, b: {e['inks'][ink][2]}, a: 255 }};\n" for ink in inks)
        bases = "".join(f"const {constant(name)}_BASE: Base = Base {{ sockets: {q(e['bases'][name][0])}, marks: &[{', '.join(mark_rust(m) for m in e['bases'][name][1])}] }};\n" for name in used)
        tiles = "".join(f"    Tile {{ id: {q(t['id'])}, label: {q(t['label'])}, weight: {f(t['weight'])}, base: &{constant(t['base'])}_BASE, turns: {t['turns']} }},\n" for t in e["tiles"])
        pins = ", ".join(f"WfcPinnedCell2d {{ x: {x}, y: {y}, tile_id: {q(t)}.into() }}" for x, y, t in sorted(e["pinned"], key=lambda c: (c[1], c[0])))
        imports = "WfcColor, WfcPinnedCell2d, WfcSolver2d, Grid2dSnapshot, WFC_GRID2D_DOCUMENT_SCHEMA"
        restricted_fn, restricted = "", "Vec::new()"
        if e["restricted"]:
            imports += ", WfcRestrictedCell2d"
            restricted = "open_border()"
            restricted_fn = """/// 🌿️ Every border cell only takes tiles whose outward connectors are open grounds.
fn open_border() -> Vec<WfcRestrictedCell2d> {
    let mut cells = Vec::new();
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let outward: Vec<usize> = [y == 0, x + 1 == WIDTH, y + 1 == HEIGHT, x == 0].into_iter().enumerate().filter_map(|(side, edge)| edge.then_some(side)).collect();
            if outward.is_empty() {
                continue;
            }
            let mut tile_ids: Vec<String> = TILES.iter().filter(|tile| outward.iter().all(|&side| sockets(tile)[side] == b'.')).map(|tile| tile.id.to_string()).collect();
            tile_ids.sort();
            cells.push(WfcRestrictedCell2d { x, y, tile_ids });
        }
    }
    cells
}

"""
        art = "rules, tiles, sockets, Base, Mark, Tile" if e["restricted"] else "rules, tiles, Base, Mark, Tile"
        periodic = str(e["periodic"]).lower()
        write(f"{folder}/🦀️.rs", f"""//! {emoji} Example `{e['id']}` — {about}

use super::tile_art::{{{art}}};
use crate::schema::snapshot::{{{imports}}};
use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

{common(e, None, 'grid2d')}
pub const WIDTH: u32 = {e['width']};
pub const HEIGHT: u32 = {e['height']};

{ink_rust}
{bases}
/// 🀄️ The authored tile roster.
pub const TILES: [Tile; {len(e['tiles'])}] = [
{tiles}];

{restricted_fn}/// {emoji} The authored problem spec; the DSL text an example picker loads is a print of it.
pub fn document() -> Grid2dSnapshot {{
    Grid2dSnapshot {{
        schema: WFC_GRID2D_DOCUMENT_SCHEMA.into(),
        seed: SEED,
        solver: WfcSolver2d::default(),
        width: WIDTH,
        height: HEIGHT,
        cell_width: 32.0,
        cell_height: 32.0,
        periodic_x: {periodic},
        periodic_y: {periodic},
        tiles: tiles(&TILES),
        rules: rules(&TILES),
        pinned: vec![{pins}],
        masked: Vec::new(),
        restricted: {restricted},
    }}
}}

pub fn source() -> ExampleSource {{
    ExampleSource::new(ID, label(), pack::snapshot::ArtifactDsl::print_dsl(&document()), ICON)
}}
""")
        write(f"{folder}/🟦️.ts", ts(e, emoji))
        write(f"{folder}/🧪️tests/🧩️example/🦀️.rs", f"""//! 🧪️ The `{e['id']}` example is a solvable, canonically ordered document.

use crate::examples::grid2d::{snake(e['id'])}::*;
use crate::schema::snapshot::Grid2dSnapshot;

#[test]
fn the_tiles_and_rules_are_canonically_ordered() {{
    let document = document();
    assert_eq!(document.tiles.len(), TILES.len());
    assert!(document.tiles.windows(2).all(|pair| pair[0].id < pair[1].id), "tiles are kept sorted by id");
    assert!(document.rules.windows(2).all(|pair| pair[0].id < pair[1].id), "rules are kept sorted by id");
}}

#[test]
fn the_example_source_prints_the_document_it_states() {{
    let source = source();
    assert_eq!(source.id(), ID);
    let parsed = <Grid2dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&source.document()).expect("the printed example parses back");
    assert_eq!(parsed, document());
}}

#[test]
fn the_example_solves_deterministically() {{
    let commit = crate::host::inferences::solve_with_clock(&document(), semio_framework_job::logical_now_us).expect("the bundled example solves");
    assert!(!commit.contradiction, "a bundled example must be satisfiable");
    assert_eq!(commit.assignments.len(), (WIDTH * HEIGHT) as usize);
    let again = crate::host::inferences::solve_with_clock(&document(), semio_framework_job::logical_now_us).expect("the solve repeats");
    assert_eq!(commit.assignments, again.assignments);
}}
""")
#endregion grid2d


#region grid3d
GRID3D_DOCS = {
    "town-houses": ("🏘️", "a small town on a 9×5×9 grid: the bottom layer fixes streets and lots, storeys of one colour\n//! stack on lawns, every house ends in a roof, and trees and lamps take the gaps."),
    "rice-terraces": ("🌾️", "a terraced hillside on a 10×5×8 grid: restrictions give each column a height band, the rules\n//! keep the ground stepping downhill towards +x, and water never spills over an open edge."),
}


def mesh_rust(name, tiles, channel="u32"):
    out = []
    for t in tiles:
        positions = ", ".join(f(v) for v in t["positions"])
        indices = ", ".join(str(i) for i in t["indices"])
        r, g, b, a = t["color"]
        out.append(f"    ({q(t['id'])}, {q(t['label'])}, {f(t['weight'])}, [{r}, {g}, {b}, {a}], &[{positions}], &[{indices}]),\n")
    return "/// 🧱️ `(id, label, weight, colour, corner positions in the unit cell, triangle corners)`.\n" + f"pub const TILES: [(&str, &str, f64, [{channel}; 4], &[f64], &[u32]); {len(tiles)}] = [\n{''.join(out)}];\n"


def grid3d_doc(e):
    return dict(seed=e["seed"], width=e["width"], height=e["height"], depth=e["depth"], periodic=[False] * 3, sizes_x=e["sizes_x"], sizes_y=e["sizes_y"], sizes_z=e["sizes_z"], tiles=e["tiles"],
                rules=[(i, a, b, d, True) for i, a, b, d in e["rules"]], pinned=e["pinned"], masked=[], restricted=e["restricted"])


GRID3D_LAW = {
    "town-houses": """const WALLS: [&str; 3] = ["wall-brick", "wall-cream", "wall-sky"];
const ROOFS: [&str; 2] = ["roof-red", "roof-slate"];

/// ⛓️ Anything stands beside anything; vertically a lot carries a storey, a tree or air, a street carries a lamp or air, a storey carries its own colour or a roof.
pub fn admits(direction: Grid3dDirection, a: &str, b: &str) -> bool {
    if direction != Grid3dDirection::Top {
        return true;
    }
    match a {
        "lawn" => WALLS.contains(&b) || b == "air" || b == "tree",
        "street" => b == "air" || b == "lamp",
        wall if WALLS.contains(&wall) => b == wall || ROOFS.contains(&b),
        _ => b == "air",
    }
}

/// 🗺️ The tiles a cell is narrowed to: streets and lots on the ground, roofs or air at the top.
fn narrowed(x: u32, y: u32, z: u32) -> Option<Vec<&'static str>> {
    match y {
        0 => Some(if x == 4 || z == 2 || z == 6 { vec!["street"] } else { vec!["lawn"] }),
        4 => Some(vec!["air", ROOFS[0], ROOFS[1]]),
        _ => None,
    }
}
""",
    "rice-terraces": """const SOIL: [&str; 2] = ["earth", "stone"];
/// ⛰️ The lowest surface height of each column, uphill at `x = 0`.
const LOW: [u32; 10] = [3, 3, 3, 2, 2, 1, 1, 1, 0, 0];

/// ⛓️ Soil always carries something, surfaces carry only air, air stays air towards +x and a paddy never ends at open air.
pub fn admits(direction: Grid3dDirection, a: &str, b: &str) -> bool {
    match direction {
        Grid3dDirection::Top => {
            if SOIL.contains(&a) {
                b != "air"
            } else {
                b == "air"
            }
        }
        Grid3dDirection::Right => {
            if a == "air" {
                b == "air"
            } else {
                !(a == "paddy" && b == "air")
            }
        }
        _ => true,
    }
}

/// 🗺️ The height band of each column: soil below it, one or two surface layers, air above.
fn narrowed(x: u32, y: u32, _z: u32) -> Option<Vec<&'static str>> {
    let low = LOW[x as usize];
    let ids = TILES.iter().map(|tile| tile.0);
    Some(if y < low {
        SOIL.to_vec()
    } else if y == low {
        ids.filter(|id| *id != "air").collect()
    } else if y == low + 1 {
        ids.filter(|id| !SOIL.contains(id)).collect()
    } else {
        vec!["air"]
    })
}
""",
}


def grid3d():
    for e in design_grid3d.ALL:
        folder, doc = FOLDER[e["id"]], grid3d_doc(e)
        base = f"{examples_dir('grid3d')}/{folder}"
        emoji, about = GRID3D_DOCS[e["id"]]
        sizes = lambda v: "vec![" + ", ".join(f(x) for x in v) + "]"
        write(f"{base}/🦀️.rs", f"""//! {emoji} Example `{e['id']}` — {about}

use crate::schema::snapshot::{{Grid3dColor, Grid3dDirection, Grid3dMesh, Grid3dRestrictedCell, Grid3dRule, Grid3dSnapshot, Grid3dSolver, Grid3dTile, Grid3dTileMedia, WFC_GRID3D_DOCUMENT_SCHEMA}};
use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

{common(e, doc, 'grid3d')}
{asset_source(folder)}
pub const WIDTH: u32 = {e['width']};
pub const HEIGHT: u32 = {e['height']};
pub const DEPTH: u32 = {e['depth']};

{mesh_rust(e['id'], e['tiles'])}
{GRID3D_LAW[e['id']]}
fn tiles() -> Vec<Grid3dTile> {{
    TILES
        .iter()
        .map(|&(id, label, weight, [r, g, b, a], positions, indices)| Grid3dTile {{
            id: id.to_string(),
            label: Some(label.to_string()),
            weight,
            media: Grid3dTileMedia::Mesh {{ mesh: Grid3dMesh {{ positions: positions.to_vec(), indices: indices.to_vec(), color: Some(Grid3dColor {{ r, g, b, a }}) }} }},
        }})
        .collect()
}}

/// ⛓️ Every admitted pair along `right`, `back` and `top`, sorted by id.
pub fn rules() -> Vec<Grid3dRule> {{
    let mut rules = Vec::new();
    for (direction, tag) in [(Grid3dDirection::Right, "right"), (Grid3dDirection::Back, "back"), (Grid3dDirection::Top, "top")] {{
        for (a, ..) in TILES {{
            for (b, ..) in TILES {{
                if admits(direction, a, b) {{
                    rules.push(Grid3dRule {{ id: format!("r-{{tag}}-{{a}}-{{b}}"), tile_a_id: a.to_string(), tile_b_id: b.to_string(), direction, allowed: true }});
                }}
            }}
        }}
    }}
    rules.sort_by(|left, right| left.id.cmp(&right.id));
    rules
}}

fn restricted() -> Vec<Grid3dRestrictedCell> {{
    let mut cells = Vec::new();
    for z in 0..DEPTH {{
        for y in 0..HEIGHT {{
            for x in 0..WIDTH {{
                if let Some(ids) = narrowed(x, y, z) {{
                    cells.push(Grid3dRestrictedCell {{ x, y, z, tile_ids: ids.into_iter().map(str::to_string).collect() }});
                }}
            }}
        }}
    }}
    cells
}}

/// {emoji} The authored problem spec; the committed `🗣️.dsl.semio` asset is its print.
pub fn snapshot() -> Grid3dSnapshot {{
    Grid3dSnapshot {{
        schema: WFC_GRID3D_DOCUMENT_SCHEMA.into(),
        seed: SEED,
        width: WIDTH,
        height: HEIGHT,
        depth: DEPTH,
        cell_sizes_x: {sizes(e['sizes_x'])},
        cell_sizes_y: {sizes(e['sizes_y'])},
        cell_sizes_z: {sizes(e['sizes_z'])},
        periodic_x: false,
        periodic_y: false,
        periodic_z: false,
        tiles: tiles(),
        rules: rules(),
        pinned: Vec::new(),
        masked: Vec::new(),
        restricted: restricted(),
        solver: Grid3dSolver::default(),
    }}
}}
""")
        write(f"{base}/🟦️.ts", ts(e, emoji, folder))
        write(f"{base}/🖼️assets/{folder}/🗣️.dsl.semio", printers.grid3d(doc))
        problem, tile_ids = problems.grid3d_problem(design_grid3d.document(e))
        result, _ = engine.solve(seed=e["seed"], **problem)
        fixture = dict(schema="s.wfc.grid3d.example-outcome/v1", example=e["id"], seed=e["seed"], width=e["width"], height=e["height"], depth=e["depth"], tiles=len(e["tiles"]), rules=len(e["rules"]), pinned=0, masked=0, satisfiable=True, assigned=len(result),
                       rationale=GRID3D_DOCS[e["id"]][1].replace("\n//! ", " "))
        write(f"{base}/🧪️tests/🧫️fixtures/🧩️example/🔣️.json", json.dumps(fixture, ensure_ascii=False, indent=2) + "\n")
        path = f"crate::standards::v1::subsets::any::examples::{snake(e['id'])}"
        write(f"{base}/🧪️tests/🧩️example/🦀️.rs", f"""//! 🧩️ `{e['id']}` round-trips through its document codecs and stays internally consistent.

use crate::schema::snapshot::Grid3dSnapshot;
use pack::snapshot::ArtifactPack;

#[test]
fn committed_asset_is_the_print_of_the_authored_spec() {{
    let snapshot = {path}::snapshot();
    assert_eq!(crate::standards::v1::subsets::any::io::text::snapshot::print_dsl(&snapshot), {path}::PRIMARY_TEXT);
    assert_eq!(crate::standards::v1::subsets::any::io::text::snapshot::parse_dsl({path}::PRIMARY_TEXT).expect("dsl"), snapshot);
    let pack = ArtifactPack::encode_pack(&snapshot);
    assert_eq!(<Grid3dSnapshot as ArtifactPack>::decode_pack(&pack).expect("pack"), snapshot);
}}

#[test]
fn the_collections_are_in_canonical_order_and_name_declared_tiles() {{
    let snapshot = {path}::snapshot();
    assert!(snapshot.tiles.windows(2).all(|pair| pair[0].id < pair[1].id), "tiles must be sorted by id");
    assert!(snapshot.rules.windows(2).all(|pair| pair[0].id < pair[1].id), "rules must be sorted by id");
    for cell in &snapshot.restricted {{
        assert!(crate::schema::snapshot::cell_in_grid(&snapshot, cell.x, cell.y, cell.z));
        assert!(cell.tile_ids.iter().all(|id| snapshot.tiles.iter().any(|tile| &tile.id == id)));
    }}
}}
""")
#endregion grid3d


#region wfc2d
def island_rust(e):
    """The island's drawings and graph as Rust; the graph is stated by the same closed forms the design uses."""
    inks = design_graph.ISLAND_INKS

    def mark(m):
        points = lambda ps: "HEX" if ps == design_graph.HEX else "&[" + ", ".join(f"({f(x)}, {f(y)})" for x, y in ps) + "]"
        if m[0] == "fill":
            return f"Mark::Fill({m[1]}, {points(m[2])})"
        if m[0] == "line":
            return f"Mark::Line({m[1]}, {f(m[2])}, {points(m[3])})"
        return f"Mark::Disc({m[1]}, {f(m[2])}, {f(m[3])}, {f(m[4])})"

    used = sorted({m[1] for t in e["tiles"] for m in t["marks"]})
    ink_rust = "".join(f"const {i}: Wfc2dColor = Wfc2dColor {{ r: {inks[i][0]}, g: {inks[i][1]}, b: {inks[i][2]}, a: 255 }};\n" for i in used)
    tiles = "".join(f"    ({q(t['id'])}, {q(t['label'])}, {f(t['weight'])}, {t['level']}, &[{', '.join(mark(m) for m in t['marks'])}]),\n" for t in e["tiles"])
    denied = ", ".join(f"({q(a)}, {q(b)})" for a, b in design_graph.DENIED)
    return ink_rust, tiles, denied


def wfc2d():
    e = design_graph.ISLAND
    folder = f"{examples_dir('wfc2d')}/{FOLDER[e['id']]}"
    ink_rust, tiles, denied = island_rust(e)
    write(f"{folder}/🦀️.rs", f"""//! 🏝️ Example `hex-island` — an island on 61 hexagonal slots: every tile has a height from open sea
//! to snow peak and neighbours differ by at most one step, so coasts, woods and hills ring the pinned
//! peak in a new shape for every seed; the outer ring is restricted to water.

use crate::schema::snapshot::{{Wfc2dColor, Wfc2dPathSegment, Wfc2dRule, Wfc2dSegmentCubic, Wfc2dSegmentTo, Wfc2dSlot, Wfc2dSlotEdge, Wfc2dSnapshot, Wfc2dTile, Wfc2dTileMedia, Wfc2dVectorMedia, Wfc2dVectorPath, WFC_2D_DOCUMENT_SCHEMA}};
use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

{common(e, None, 'wfc2d')}
/// 🔗️ The single adjacency class between neighbouring hexagons.
pub const RELATION_COAST: &str = "coast";
/// ⬡️ Rings around the peak.
pub const RADIUS: i32 = {design_graph.RADIUS};
const SLOT_WIDTH: f64 = {f(design_graph.SIZE[0])};
const SLOT_HEIGHT: f64 = {f(design_graph.SIZE[1])};
/// ⬡️ The pointy-top hexagon in unit tile space.
const HEX: &[(f64, f64)] = &[{', '.join(f'({f(x)}, {f(y)})' for x, y in design_graph.HEX)}];

{ink_rust}
/// 🖍️ One mark of a drawing, in unit tile space.
pub enum Mark {{
    Fill(Wfc2dColor, &'static [(f64, f64)]),
    Line(Wfc2dColor, f64, &'static [(f64, f64)]),
    Disc(Wfc2dColor, f64, f64, f64),
}}

/// 🀄️ `(id, label, weight, height step, drawing)`.
pub const TILES: [(&str, &str, f64, u32, &[Mark]); {len(e['tiles'])}] = [
{tiles}];

/// 🚫️ Pairs that never touch although their heights would allow it.
pub const DENIED: [(&str, &str); {len(design_graph.DENIED)}] = [{denied}];

/// 🌊️ What the outermost ring may hold.
const WATER: [&str; 4] = ["deep", "reef", "sail", "shallows"];

fn polyline(points: &[(f64, f64)]) -> Vec<Wfc2dPathSegment> {{
    points.iter().enumerate().map(|(index, &(x, y))| if index == 0 {{ Wfc2dPathSegment::Move(Wfc2dSegmentTo {{ to: [x, y] }}) }} else {{ Wfc2dPathSegment::Line(Wfc2dSegmentTo {{ to: [x, y] }}) }}).collect()
}}

/// ⭕️ A circle as four cubic arcs.
fn circle(x: f64, y: f64, radius: f64) -> Vec<Wfc2dPathSegment> {{
    const KAPPA: f64 = 0.552_284_749_8;
    let at = |dx: f64, dy: f64| [x + dx * radius, y + dy * radius];
    let arc = |ax: f64, ay: f64, bx: f64, by: f64, tx: f64, ty: f64| Wfc2dPathSegment::Cubic(Wfc2dSegmentCubic {{ ctrl1: at(ax, ay), ctrl2: at(bx, by), to: at(tx, ty) }});
    vec![
        Wfc2dPathSegment::Move(Wfc2dSegmentTo {{ to: at(1.0, 0.0) }}),
        arc(1.0, KAPPA, KAPPA, 1.0, 0.0, 1.0),
        arc(-KAPPA, 1.0, -1.0, KAPPA, -1.0, 0.0),
        arc(-1.0, -KAPPA, -KAPPA, -1.0, 0.0, -1.0),
        arc(KAPPA, -1.0, 1.0, -KAPPA, 1.0, 0.0),
        Wfc2dPathSegment::Close,
    ]
}}

fn path(mark: &Mark) -> Wfc2dVectorPath {{
    let filled = |mut segments: Vec<Wfc2dPathSegment>, color| {{
        segments.push(Wfc2dPathSegment::Close);
        Wfc2dVectorPath {{ segments, fill: Some(color), stroke: None, stroke_width: 0.0 }}
    }};
    match *mark {{
        Mark::Fill(color, points) => filled(polyline(points), color),
        Mark::Line(color, width, points) => Wfc2dVectorPath {{ segments: polyline(points), fill: None, stroke: Some(color), stroke_width: width }},
        Mark::Disc(color, x, y, radius) => Wfc2dVectorPath {{ segments: circle(x, y, radius), fill: Some(color), stroke: None, stroke_width: 0.0 }},
    }}
}}

fn tiles() -> Vec<Wfc2dTile> {{
    TILES
        .iter()
        .map(|&(id, label, weight, _, marks)| Wfc2dTile {{ id: id.into(), label: Some(label.into()), weight, media: Wfc2dTileMedia::Vector(Wfc2dVectorMedia {{ paths: marks.iter().map(path).collect() }}) }})
        .collect()
}}

/// ⬡️ The axial coordinates of every hexagon within `RADIUS` rings.
fn cells() -> Vec<(i32, i32)> {{
    (-RADIUS..=RADIUS).flat_map(|r| ((-RADIUS).max(-RADIUS - r)..=RADIUS.min(RADIUS - r)).map(move |q| (q, r))).collect()
}}

fn ring((q, r): (i32, i32)) -> i32 {{
    q.abs().max(r.abs()).max((q + r).abs())
}}

fn slot_id((q, r): (i32, i32)) -> String {{
    format!("hex-{{}}-{{}}", r + RADIUS, q + RADIUS)
}}

fn slots() -> Vec<Wfc2dSlot> {{
    let round = |value: f64| (value * 10_000.0).round() / 10_000.0;
    let mut slots: Vec<Wfc2dSlot> = cells()
        .into_iter()
        .map(|cell| Wfc2dSlot {{
            id: slot_id(cell),
            x: round(SLOT_WIDTH * (f64::from(cell.0) + f64::from(cell.1) / 2.0)),
            y: round(SLOT_HEIGHT * 0.75 * f64::from(cell.1)),
            width: SLOT_WIDTH,
            height: SLOT_HEIGHT,
            pinned_tile_id: (ring(cell) == 0).then(|| "peak".to_string()),
            allowed_tile_ids: if ring(cell) == RADIUS {{ WATER.iter().map(|id| id.to_string()).collect() }} else {{ Vec::new() }},
        }})
        .collect();
    slots.sort_by(|left, right| left.id.cmp(&right.id));
    slots
}}

fn edges() -> Vec<Wfc2dSlotEdge> {{
    let mut edges = Vec::new();
    for (q, r) in cells() {{
        for (dq, dr) in [(1, 0), (0, 1), (-1, 1)] {{
            let next = (q + dq, r + dr);
            if ring(next) <= RADIUS {{
                let (from, to) = (slot_id((q, r)), slot_id(next));
                edges.push(Wfc2dSlotEdge {{ id: format!("edge-{{from}}-{{to}}"), from_slot_id: from, to_slot_id: to, relation: RELATION_COAST.into() }});
            }}
        }}
    }}
    edges.sort_by(|left, right| left.id.cmp(&right.id));
    edges
}}

fn rules() -> Vec<Wfc2dRule> {{
    let mut rules = Vec::new();
    for (index, &(a, _, _, low, _)) in TILES.iter().enumerate() {{
        for &(b, _, _, high, _) in &TILES[index..] {{
            if low.abs_diff(high) <= 1 && !DENIED.contains(&(a, b)) {{
                rules.push(Wfc2dRule {{ id: format!("rule-{{a}}-{{b}}"), tile_a_id: a.into(), tile_b_id: b.into(), relation: None, allowed: true }});
            }}
        }}
    }}
    rules.sort_by(|left, right| left.id.cmp(&right.id));
    rules
}}

/// 🏝️ The authored problem spec; every collection comes out in ascending `id` order.
pub fn document() -> Wfc2dSnapshot {{
    Wfc2dSnapshot {{ schema: WFC_2D_DOCUMENT_SCHEMA.into(), seed: SEED, solver: Default::default(), slots: slots(), edges: edges(), tiles: tiles(), rules: rules() }}
}}

pub fn source() -> ExampleSource {{
    ExampleSource::new(ID, label(), pack::snapshot::ArtifactDsl::print_dsl(&document()), ICON)
}}
""")
    inks = design_graph.ISLAND_INKS
    color = lambda i: f"{{ r: {inks[i][0]}, g: {inks[i][1]}, b: {inks[i][2]}, a: 255 }}"
    pts = lambda ps: "[" + ", ".join(f"[{x}, {y}]" for x, y in ps) + "]"

    def ts_mark(m):
        if m[0] == "fill":
            return f'fill({m[1]}, {"HEX" if m[2] == design_graph.HEX else pts(m[2])})'
        if m[0] == "line":
            return f'line({m[1]}, {m[2]}, {pts(m[3])})'
        return f"disc({m[1]}, {m[2]}, {m[3]}, {m[4]})"

    used = sorted({m[1] for t in e["tiles"] for m in t["marks"]})
    ink_ts = "".join(f"const {i}: Wfc2dColor = {color(i)};\n" for i in used)
    tiles_ts = "".join(f"  [{q(t['id'])}, {q(t['label'])}, {t['weight']}, {t['level']}, [{', '.join(ts_mark(m) for m in t['marks'])}]],\n" for t in e["tiles"])
    denied_ts = ", ".join(f'"{a}:{b}"' for a, b in design_graph.DENIED)
    write(f"{folder}/🟦️.ts", f"""import {{binary64}} from "@semio-tech/framework/value/ieee754";
// 🏝️ Example `hex-island` — the TypeScript twin of `🦀️.rs`'s builder: same ids, order and drawings.

import type {{ Wfc2dColor, Wfc2dPathSegment, Wfc2dSlot, Wfc2dSlotEdge, Wfc2dSnapshot, Wfc2dVectorPath }} from "../../🧬️schema/📸️snapshot/🟦️.ts";
import {{ WFC_2D_DOCUMENT_SCHEMA, defaultWfc2dSolver }} from "../../🧬️schema/📸️snapshot/🟦️.ts";

export const ID = {q(e['id'])};
export const SEED = {e['seed']};
export const RELATION_COAST = "coast";
export const RADIUS = {design_graph.RADIUS};
const SLOT_WIDTH = {design_graph.SIZE[0]};
const SLOT_HEIGHT = {design_graph.SIZE[1]};
const KAPPA = 0.5522847498;

{ink_ts}
type Point = readonly [number, number];

const HEX: readonly Point[] = {pts(design_graph.HEX)};
const WATER = ["deep", "reef", "sail", "shallows"];
const DENIED = [{denied_ts}];

const point = (x: number, y: number) => [binary64(x), binary64(y)] as const;
const polyline = (points: readonly Point[]): Wfc2dPathSegment[] => points.map(([x, y], index) => (index === 0 ? {{ Move: {{ to: point(x, y) }} }} : {{ Line: {{ to: point(x, y) }} }}));
const fill = (color: Wfc2dColor, points: readonly Point[]): Wfc2dVectorPath => ({{ segments: [...polyline(points), "Close"], fill: color, strokeWidth: binary64(0) }});
const line = (color: Wfc2dColor, width: number, points: readonly Point[]): Wfc2dVectorPath => ({{ segments: polyline(points), stroke: color, strokeWidth: binary64(width) }});

function disc(color: Wfc2dColor, x: number, y: number, radius: number): Wfc2dVectorPath {{
  const at = (dx: number, dy: number) => point(x + dx * radius, y + dy * radius);
  const arc = (ax: number, ay: number, bx: number, by: number, tx: number, ty: number): Wfc2dPathSegment => ({{ Cubic: {{ ctrl1: at(ax, ay), ctrl2: at(bx, by), to: at(tx, ty) }} }});
  return {{ segments: [{{ Move: {{ to: at(1, 0) }} }}, arc(1, KAPPA, KAPPA, 1, 0, 1), arc(-KAPPA, 1, -1, KAPPA, -1, 0), arc(-1, -KAPPA, -KAPPA, -1, 0, -1), arc(KAPPA, -1, 1, -KAPPA, 1, 0), "Close"], fill: color, strokeWidth: binary64(0) }};
}}

const TILES: readonly (readonly [string, string, number, number, Wfc2dVectorPath[]])[] = [
{tiles_ts}];

const cells = (): Point[] => {{
  const out: Point[] = [];
  for (let r = -RADIUS; r <= RADIUS; r += 1) for (let q = Math.max(-RADIUS, -RADIUS - r); q <= Math.min(RADIUS, RADIUS - r); q += 1) out.push([q, r]);
  return out;
}};
const ring = ([q, r]: Point): number => Math.max(Math.abs(q), Math.abs(r), Math.abs(q + r));
const slotId = ([q, r]: Point): string => `hex-${{r + RADIUS}}-${{q + RADIUS}}`;
const byId = <T extends {{ id: string }}>(rows: T[]): T[] => rows.sort((left, right) => (left.id < right.id ? -1 : 1));
const round = (value: number): number => Math.round(value * 10000) / 10000 + 0;

function slot(cell: Point): Wfc2dSlot {{
  const [q, r] = cell;
  return {{
    id: slotId(cell),
    x: binary64(round(SLOT_WIDTH * (q + r / 2))),
    y: binary64(round(SLOT_HEIGHT * 0.75 * r)),
    width: binary64(SLOT_WIDTH),
    height: binary64(SLOT_HEIGHT),
    ...(ring(cell) === 0 ? {{ pinnedTileId: "peak" }} : {{}}),
    ...(ring(cell) === RADIUS ? {{ allowedTileIds: [...WATER] }} : {{}}),
  }};
}}

function edges(): Wfc2dSlotEdge[] {{
  const out: Wfc2dSlotEdge[] = [];
  for (const [q, r] of cells()) {{
    for (const [dq, dr] of [[1, 0], [0, 1], [-1, 1]] as const) {{
      const next: Point = [q + dq, r + dr];
      if (ring(next) > RADIUS) continue;
      const from = slotId([q, r]);
      const to = slotId(next);
      out.push({{ id: `edge-${{from}}-${{to}}`, fromSlotId: from, toSlotId: to, relation: RELATION_COAST }});
    }}
  }}
  return byId(out);
}}

/** 🏝️ The authored problem spec, in canonical ascending `id` order. */
export function document(): Wfc2dSnapshot {{
  const rules = TILES.flatMap(([a, , , low], index) =>
    TILES.slice(index)
      .filter(([b, , , high]) => Math.abs(low - high) <= 1 && !DENIED.includes(`${{a}}:${{b}}`))
      .map(([b]) => ({{ id: `rule-${{a}}-${{b}}`, tileAId: a, tileBId: b, allowed: true }})),
  );
  return {{
    schema: WFC_2D_DOCUMENT_SCHEMA,
    seed: BigInt(SEED),
    solver: defaultWfc2dSolver(),
    slots: byId(cells().map(slot)),
    edges: edges(),
    tiles: TILES.map(([id, label, weight, , marks]) => ({{ id, label, weight: binary64(weight), media: {{ Vector: {{ paths: marks }} }} }})),
    rules: byId(rules),
  }};
}}
""")
    write(f"{folder}/🧪️tests/🧩️example/🦀️.rs", """//! 🧪️ Example round trip — the printed document parses back to the Rust authority it came from, and the island solves.

#[test]
fn printed_text_parses_back_to_the_authored_document() {
    let document = crate::examples::hex_island::document();
    let text = pack::snapshot::ArtifactDsl::print_dsl(&document);
    let parsed: crate::Wfc2dSnapshot = <crate::Wfc2dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&text).expect("the printed example parses");
    assert_eq!(parsed, document, "the printed text is not the document it was printed from");
}

#[test]
fn the_island_solves_with_its_peak_in_the_middle() {
    let document = crate::examples::hex_island::document();
    assert_eq!(document.slots.len(), 61);
    let commit = crate::host::inferences::solve_with_clock(&document, semio_framework_job::logical_now_us).expect("the island solves");
    assert!(!commit.contradiction);
    assert_eq!(commit.assignments.len(), document.slots.len());
}
""")
    write(f"{folder}/🧪️tests/🧩️example/🟦️.ts", """// 🧪️ Example `hex-island` — the laws every bundled problem keeps, asserted against the TypeScript twin.

import { describe, expect, it } from "bun:test";

import { document, ID } from "../../🟦️.ts";

describe("hex-island", () => {
  it("is the 61-slot island with a stable id", () => {
    const board = document();
    expect(ID).toBe("hex-island");
    expect(board.schema).toBe("s.wfc.wfc2d");
    expect(board.slots).toHaveLength(61);
    expect(board.tiles).toHaveLength(11);
  });

  it("keeps every collection in canonical ascending id order", () => {
    const board = document();
    for (const rows of [board.slots, board.edges, board.tiles, board.rules]) {
      const ids = rows.map((row) => row.id);
      expect(ids).toEqual([...ids].sort());
    }
  });

  it("names only slots and tiles it declares", () => {
    const board = document();
    const slots = new Set(board.slots.map((slot) => slot.id));
    const tiles = new Set(board.tiles.map((tile) => tile.id));
    for (const edge of board.edges) {
      expect(slots.has(edge.fromSlotId) && slots.has(edge.toSlotId)).toBe(true);
    }
    for (const rule of board.rules) {
      expect(tiles.has(rule.tileAId) && tiles.has(rule.tileBId)).toBe(true);
    }
  });
});
""")
#endregion wfc2d


#region wfc3d
def wfc3d_doc(e):
    return dict(seed=e["seed"], slots=e["slots"], edges=e["edges"], tiles=e["tiles"], rules=e["rules"])


def wfc3d():
    e = design_graph.KEEP
    folder = FOLDER[e["id"]]
    base = f"{examples_dir('wfc3d')}/{folder}"
    doc = wfc3d_doc(e)
    meshes = mesh_rust(e["id"], e["tiles"], "u8")
    names = lambda column: "[" + ", ".join("&[" + ", ".join(q(n) for n in sorted(set(level))) + "]" for level in column) + "]"
    refused = sorted((a, b, r) for _, a, b, r, ok in e["rules"] if not ok)
    refused_rust = "".join(f"    ({q(a)}, {q(b)}, {q(r)}),\n" for a, b, r in refused)
    write(f"{base}/🦀️.rs", f"""//! 🏯️ Example `walled-keep` — a castle as a slot graph of {len(e['slots'])} boxes: four corner towers, a crenellated
//! wall between them and a keep in the courtyard. Every slot is restricted to the tiles its place in
//! the building can hold, `above` and `beside` edges carry the refusals, and two doors are pinned.

use crate::schema::snapshot::{{Color, GraphRule, Slot3d, SlotEdge, Tile, TileMedia3d, Wfc3dSnapshot, WFC3D_DOCUMENT_SCHEMA}};
use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

{common(e, doc, 'wfc3d')}
{asset_source(folder)}
{meshes}
/// 🏰️ The footprint's edge length in slots.
const SIDE: u32 = 7;
/// 🗼️ What each storey of a corner tower may hold, bottom first.
const TOWER: [&[&str]; 4] = {names(design_graph.TOWER)};
/// 🧱️ What each storey of a curtain wall may hold.
const WALL: [&[&str]; 2] = {names(design_graph.WALL)};
/// 🏠️ What each storey of the keep may hold.
const HOUSE: [&[&str]; 4] = {names(design_graph.HOUSE)};

/// 🚫️ The pairs an edge of one relation never joins.
pub const REFUSED: [(&str, &str, &str); {len(refused)}] = [
{refused_rust}];

/// 🏗️ The storeys standing on one footprint square; empty in the courtyard.
fn column(x: u32, y: u32) -> &'static [&'static [&'static str]] {{
    let outer = |v: u32| v == 0 || v == SIDE - 1;
    if outer(x) && outer(y) {{
        &TOWER
    }} else if outer(x) || outer(y) {{
        &WALL
    }} else if (2..=4).contains(&x) && (2..=4).contains(&y) {{
        &HOUSE
    }} else {{
        &[]
    }}
}}

fn cells() -> Vec<(u32, u32, u32)> {{
    let mut cells = Vec::new();
    for x in 0..SIDE {{
        for y in 0..SIDE {{
            cells.extend((0..column(x, y).len() as u32).map(|z| (x, y, z)));
        }}
    }}
    cells
}}

fn slot_id((x, y, z): (u32, u32, u32)) -> String {{
    format!("slot-{{x}}-{{y}}-{{z}}")
}}

fn slots() -> Vec<Slot3d> {{
    let mut slots: Vec<Slot3d> = cells()
        .into_iter()
        .map(|(x, y, z)| {{
            let door = (x, y, z) == (3, 0, 0) || (x, y, z) == (3, 2, 0);
            Slot3d {{
                id: slot_id((x, y, z)),
                x: f64::from(x),
                y: f64::from(y),
                z: f64::from(z),
                width: 1.0,
                height: 1.0,
                depth: 1.0,
                pinned_tile_id: door.then(|| "door".to_string()),
                restricted_tile_ids: if door {{ Vec::new() }} else {{ column(x, y)[z as usize].iter().map(|id| id.to_string()).collect() }},
            }}
        }})
        .collect();
    slots.sort_by(|left, right| left.id.cmp(&right.id));
    slots
}}

fn edges() -> Vec<SlotEdge> {{
    let cells = cells();
    let mut edges = Vec::new();
    for &(x, y, z) in &cells {{
        for (next, relation) in [((x, y, z + 1), "above"), ((x + 1, y, z), "beside"), ((x, y + 1, z), "beside")] {{
            if cells.contains(&next) {{
                let (from, to) = (slot_id((x, y, z)), slot_id(next));
                edges.push(SlotEdge {{ id: format!("edge-{{from}}-{{to}}"), from_slot_id: from, to_slot_id: to, relation: relation.into() }});
            }}
        }}
    }}
    edges.sort_by(|left, right| left.id.cmp(&right.id));
    edges
}}

fn tiles() -> Vec<Tile> {{
    TILES
        .iter()
        .map(|&(id, label, weight, [r, g, b, a], positions, indices)| Tile {{ id: id.into(), label: Some(label.into()), weight, media: TileMedia3d::Mesh {{ positions: positions.to_vec(), indices: indices.to_vec(), color: Some(Color {{ r, g, b, a }}) }} }})
        .collect()
}}

/// ⛓️ Every pair may meet, except the refused ones.
fn rules() -> Vec<GraphRule> {{
    let mut rules = Vec::new();
    for (index, &(a, ..)) in TILES.iter().enumerate() {{
        for &(b, ..) in &TILES[index..] {{
            rules.push(GraphRule {{ id: format!("rule-{{a}}-{{b}}"), tile_a_id: a.into(), tile_b_id: b.into(), relation: None, allowed: true }});
        }}
    }}
    rules.extend(REFUSED.iter().map(|&(a, b, relation)| GraphRule {{ id: format!("rule-{{a}}-{{b}}-{{relation}}"), tile_a_id: a.into(), tile_b_id: b.into(), relation: Some(relation.into()), allowed: false }}));
    rules.sort_by(|left, right| left.id.cmp(&right.id));
    rules
}}

/// 🏯️ The authored problem spec — the authority its `🗣️.dsl.semio` asset is printed from.
pub fn snapshot() -> Wfc3dSnapshot {{
    Wfc3dSnapshot {{ schema: WFC3D_DOCUMENT_SCHEMA.into(), seed: SEED, solver: Default::default(), slots: slots(), edges: edges(), tiles: tiles(), rules: rules() }}
}}
""")
    write(f"{base}/🟦️.ts", f"""/** 🏯️ Example `walled-keep` — towers, curtain walls and a keep as a slot graph. */
export const id = {q(e['id'])};
export const label = {{ en: {q(e['label'][0])}, de: {q(e['label'][1])} }} as const;
export const icon = {q(e['icon'])};
export const seed = {e['seed']};
""")
    write(f"{base}/🖼️assets/{folder}/🗣️.dsl.semio", printers.wfc3d(doc))
    problem, slots, tiles = problems.graph_problem(design_graph.document(e), "wfc3d")
    result, _ = engine.solve(seed=e["seed"], **problem)
    fixture = dict(assignments={s: tiles[p] for s, p in zip(slots, result)}, edges=len(e["edges"]), example=e["id"], rules=len(e["rules"]), satisfiable=True, schema="s.wfc.wfc3d.example-outcome/v1", seed=e["seed"], slots=len(slots), tiles=tiles)
    write(f"{base}/🧪️tests/🧫️fixtures/🧩️example/🔣️.json", json.dumps(fixture, ensure_ascii=False, indent=2, sort_keys=True))
    write(f"{base}/🧪️tests/🧩️example/🦀️.rs", """//! 🧪️ The committed asset IS the print of the authored spec, and nothing else.

use crate::standards::v1::subsets::any::examples::walled_keep::{snapshot, PRIMARY_TEXT, SEED};
use crate::standards::v1::subsets::any::io::text::snapshot::{parse_dsl, print_dsl};

#[test]
fn committed_asset_is_the_print_of_the_authored_spec() {
    assert_eq!(print_dsl(&snapshot()), PRIMARY_TEXT, "🗣️.dsl.semio must be regenerated from the Rust builder, never hand-edited");
    assert_eq!(parse_dsl(PRIMARY_TEXT).expect("committed asset parses"), snapshot());
    assert_eq!(snapshot().seed, SEED);
}

#[test]
fn every_collection_is_sorted_by_id() {
    let snapshot = snapshot();
    let sorted = |ids: Vec<&String>| ids.windows(2).all(|pair| pair[0] < pair[1]);
    assert!(sorted(snapshot.slots.iter().map(|slot| &slot.id).collect()));
    assert!(sorted(snapshot.edges.iter().map(|edge| &edge.id).collect()));
    assert!(sorted(snapshot.tiles.iter().map(|tile| &tile.id).collect()));
    assert!(sorted(snapshot.rules.iter().map(|rule| &rule.id).collect()));
}
""")
    write(f"{base}/🧪️tests/🧩️example/🟦️.ts", """// 🧪️ Example `walled-keep` — the committed outcome fixture is coherent on its own.

import { describe, expect, it } from "bun:test";

import outcome from "../🧫️fixtures/🧩️example/🔣️.json";

describe("walled-keep", () => {
  it("is this example's own committed outcome", () => {
    expect(outcome.schema).toBe("s.wfc.wfc3d.example-outcome/v1");
    expect(outcome.example).toBe("walled-keep");
  });

  it("assigns exactly its own slots, and only tiles it declares", () => {
    const assigned = Object.entries(outcome.assignments as Record<string, string>);
    expect(assigned).toHaveLength(outcome.slots);
    for (const [slot, tile] of assigned) {
      expect(outcome.tiles, `slot ${slot} is assigned an undeclared tile ${tile}`).toContain(tile);
    }
  });
});
""")
#endregion wfc3d


for part in (bitmap, grid2d, grid3d, wfc2d, wfc3d):
    part()
