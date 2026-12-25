# 🧬️ Values ready (2026-12-23)

Written in `~/.frz/features1223`, not compiled. `S` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema`.

| Package | Folder | Import path (`…::standards::v1::subsets::any::schema::snapshot::values`) |
| --- | --- | --- |
| `semio-s-artifact-bim-model-drawing-values` | `S/📸️snapshot/🖊️drawing-values/📦️packages/🦀️rust` | `semio_s_artifact_bim_model_drawing_values` |
| `semio-s-artifact-bim-model-site-values` | `S/📸️snapshot/🏔️site-values/📦️packages/🦀️rust` | `semio_s_artifact_bim_model_site_values` |

Both are re-exported by `semio_s_artifact_bim_model_schema::…::snapshot::values` (crate `values`), so consumers need no new dependency.

## drawing-values
- `DimensionKind {Linear (default), Angular, Radial, Diameter}`, `is_linear()`
- `SpotKind {Elevation, Coordinate, Slope}`, `SlopeFormat {Percent (default), Ratio, Degrees}`
- `DetailParameter {name, value: String}`
- `DetailShape`: `Line{path: Vec<Vertex>, closed}`, `Region{boundary, holes: Vec<Vec<Vertex>>, pattern: Option<String>, colour: Option<Rgb>}`, `Insulation{start, end: Point2, width}`, `Break{start, end, size}`, `Component{family, position, rotation, mirrored, parameters}`, `Callout{min, max: Point2, view}`
- `CalloutMark {head: Point2, corner_radius}`
- `GraphicOverride {hidden, halftone: Option<bool>, line_weight: Option<u8>, line_style: Option<String>, colour: Option<Rgb>, pattern: Option<String>}`, `is_empty()`, `under(&above)`
- `CloudHost {View{view}, Sheet{sheet}}`, `view()`, `sheet()`, `id()`
- `LengthUnit {Metre, Centimetre, Millimetre, FootInch}`, `AreaUnit {SquareMetre, SquareFoot}`, `VolumeUnit {CubicMetre, Litre, CubicFoot}`, `AngleUnit {Degree, Radian}`
- `ProjectUnits {length, area, volume, angle, slope: SlopeFormat, length_precision, area_precision, volume_precision, angle_precision: u32}`, `Default` (2 decimals), `is_default()`, `problem()`; `DEFAULT_UNIT_PRECISION`, `MAX_UNIT_PRECISION`
- `Georeference {crs, description, geodetic_datum, vertical_datum, map_projection, map_zone: String, eastings, northings, height, rotation, scale: f64}`, `problem()`

## site-values
- `FoundationSupport {Wall{wall, offset}, Line{axis: Axis}, Point{position: Point2, rotation}, Column{column}}`, `host() -> Option<&str>`, `is_linear()`

## Also in `values` (changed for the inference crates)
- `RoofShape` + `Barrel{rise, ridge_direction}`, `Butterfly{pitch, ridge_direction}`, `Gambrel{lower_pitch, upper_pitch, break_run, ridge_direction}`, `PerEdge{edges: Vec<RoofEdge{slope: Option<f64>}>}`
- `Project` + `number, client, address, status, issue_date: String, units: ProjectUnits, pen_widths: Vec<f64>`, `problem()`, `pen_width(pen)`; `PEN_COUNT`, `ISO_PEN_WIDTHS`, `is_calendar_date`
- `ViewCategory` + `Foundations, Terrain, Details, Ceilings, Ramps, Components, Mep`; `ViewCategory::{ALL, name, parse}`
- `ViewKind::Drafting`, `DimensionUnit::FootInch`, `TagCategory::Keynote`, `FamilyCategory::Detail`

## Records (crate `snapshot::entities`, also already written)
`Stair.winders: u32` (`MAX_WINDERS` = 8), `Site.georeference: Option<Georeference>`, `Material.cut_hatch / surface_hatch: Option<String>`; `FoundationType {name, width, depth, length, material}`, `Foundation {storey, foundation_type, support, top_offset, phase, name}`, `Terrain {site, name, points: Vec<Point3>, boundary: Vec<Point2>, material, contour_interval}`, `BuildingPad {terrain, name, boundary: Vec<Vertex>, elevation, thickness, batter, material}`; snapshot maps `foundation_types, foundations, terrains, building_pads`. `SolidFamily::{Foundation, Terrain, Pad}` exists in `element-solids` with empty arms in `model-graph` compute (no plan steps yet).
