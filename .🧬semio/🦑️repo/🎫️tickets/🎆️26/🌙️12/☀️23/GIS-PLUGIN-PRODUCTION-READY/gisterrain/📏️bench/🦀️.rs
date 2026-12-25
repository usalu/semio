//! 📏️ Times the extracted terrain kernels at the largest grid and prints their outputs for comparison.

use std::time::Instant;

pub const SIDE: usize = 65;

mod stubs {
    #[derive(Debug)]
    pub struct ValueError { pub message: std::borrow::Cow<'static, str> }
    impl std::fmt::Display for ValueError { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(&self.message) } }
    pub enum ValueRefusalKind { InvalidValue }
    impl ValueError {
        pub fn literal(_: ValueRefusalKind, message: &'static str) -> Self { Self { message: message.into() } }
    }
    #[derive(Debug)]
    pub struct Fault(pub String);
    impl From<&str> for Fault { fn from(value: &str) -> Self { Self(value.into()) } }
    impl From<String> for Fault { fn from(value: String) -> Self { Self(value) } }
    #[derive(Clone, Debug)]
    pub enum DslValue { Text(String), Number(f64), Bool(bool), Array(Vec<DslValue>), Object(Vec<(String, DslValue)>) }
    impl DslValue {
        pub fn object<const N: usize>(members: [(String, DslValue); N]) -> Self { Self::Object(members.into()) }
        pub fn get(&self, name: &str) -> Option<&Self> { match self { Self::Object(members) => members.iter().find(|(key, _)| key == name).map(|(_, value)| value), _ => None } }
        pub fn as_str(&self) -> Option<&str> { match self { Self::Text(value) => Some(value), _ => None } }
        pub fn as_f64(&self) -> Option<f64> { match self { Self::Number(value) => Some(*value), _ => None } }
        pub fn as_array(&self) -> Option<&[Self]> { match self { Self::Array(values) => Some(values), _ => None } }
        pub fn json(&self) -> String {
            match self {
                Self::Text(value) => format!("\"{value}\""),
                Self::Number(value) => format!("{value:?}"),
                Self::Bool(value) => value.to_string(),
                Self::Array(values) => format!("[{}]", values.iter().map(Self::json).collect::<Vec<_>>().join(",")),
                Self::Object(members) => format!("{{{}}}", members.iter().map(|(key, value)| format!("\"{key}\":{}", value.json())).collect::<Vec<_>>().join(",")),
            }
        }
    }
    pub trait ToValue { fn to_value(&self) -> DslValue; }
    impl ToValue for String { fn to_value(&self) -> DslValue { DslValue::Text(self.clone()) } }
    impl ToValue for bool { fn to_value(&self) -> DslValue { DslValue::Bool(*self) } }
    impl ToValue for f64 { fn to_value(&self) -> DslValue { DslValue::Number(*self) } }
    impl ToValue for Vec<[f64; 2]> {
        fn to_value(&self) -> DslValue { DslValue::Array(self.iter().map(|p| DslValue::Array(vec![DslValue::Number(p[0]), DslValue::Number(p[1])])).collect()) }
    }
}

mod schema {
    pub mod snapshot {
        use crate::stubs::ValueError;
        pub const ELEVATION_MAX_SIDE: usize = crate::SIDE;
        #[derive(Clone, PartialEq, Debug)]
        pub struct ElevationSource {
            pub bounds: [f64; 4],
            pub rows_millimetres: Vec<Vec<i32>>,
            pub missing_samples: Option<String>,
        }
        impl ElevationSource {
            pub fn dimensions(&self) -> Option<(usize, usize)> { Some((self.rows_millimetres.first()?.len(), self.rows_millimetres.len())) }
            pub fn is_valid(&self) -> bool {
                let Some((width, height)) = self.dimensions() else { return false };
                self.rows_millimetres.iter().all(|row| row.len() == width)
                    && crate::terrain::missing_samples::is_valid(self.missing_samples.as_deref(), width * height, self.rows_millimetres.iter().flatten().copied())
            }
            pub fn validate(&self) -> Result<(), ValueError> {
                if self.is_valid() { Ok(()) } else { Err(ValueError { message: "invalid".into() }) }
            }
        }
    }
}

mod terrain {
    pub mod missing_samples {
//@MISSING@
    }
    mod grid_topology {
        use super::missing_samples;
//@TOPOLOGY@
    }
    pub use grid_topology::{TerrainGridFace, TerrainGridTopology};
//@PROJECTION@
    mod grid_projection {
//@GRID_PROJECTION@
    }
    pub use grid_projection::TerrainGridMeshProjection;
    #[derive(Clone)]
    pub struct TerrainTileMeshJson { pub positions: Vec<f32>, pub normals: Vec<f32>, pub indices: Vec<u32>, pub uvs: Vec<f32> }
//@MESH@
    pub struct TerrainElevationGrid { pub bounds: [f64; 4], pub rows_millimetres: Vec<Vec<i32>>, pub missing_samples: Option<String> }
    impl TerrainElevationGrid {
        pub fn dimensions(&self) -> Option<[u32; 2]> { Some([self.rows_millimetres.first()?.len() as u32, self.rows_millimetres.len() as u32]) }
    }
    const ELEVATION_GRID_TILE: (u32, u32, u32) = (0, 0, 0);
    pub struct TerrainSessionCore { pub origin_lon: f64, pub origin_lat: f64, pub exaggeration: f64, pub elevation_grid: Option<TerrainElevationGrid>, pub mesh: Option<TerrainTileMeshJson> }
    impl TerrainSessionCore {
        pub fn new(grid: TerrainElevationGrid, origin: [f64; 2], exaggeration: f64) -> Self {
            let dimensions = grid.dimensions().unwrap();
            let heights = grid.rows_millimetres.iter().rev().flatten().map(|&s| f64::from(s) / 1000.0).collect::<Vec<_>>();
            let mesh = build_terrain_grid_mesh(&heights, grid.bounds, origin, exaggeration, dimensions, grid.missing_samples.as_deref());
            Self { origin_lon: origin[0], origin_lat: origin[1], exaggeration, elevation_grid: Some(grid), mesh: Some(mesh) }
        }
        fn tile_mesh(&self, _: u32, _: u32, _: u32) -> Option<&TerrainTileMeshJson> { self.mesh.as_ref() }
    }
    #[cfg(test)]
    impl Default for TerrainSessionCore {
        fn default() -> Self { Self { origin_lon: 0.0, origin_lat: 0.0, exaggeration: 1.0, elevation_grid: None, mesh: None } }
    }
    #[cfg(test)]
    impl TerrainSessionCore {
        pub fn set_project_origin(&mut self, lon: f64, lat: f64) { [self.origin_lon, self.origin_lat] = [lon, lat]; }
        pub fn set_exaggeration(&mut self, exaggeration: f64) { self.exaggeration = exaggeration; }
        pub fn set_elevation_grid(&mut self, grid: Option<TerrainElevationGrid>) -> bool {
            *self = Self::new(grid.unwrap(), [self.origin_lon, self.origin_lat], self.exaggeration);
            true
        }
        pub fn terrain_tile_mesh(&self, _: u32, _: u32, _: u32) -> Option<TerrainTileMeshJson> { self.mesh.clone() }
    }
    pub mod pick {
//@PICK@
    }
}

mod edit {
//@EDIT@
}

mod geometry {
    #[derive(Clone, Copy)]
    pub struct Point { pub x: f64, pub y: f64 }
    impl Point { pub fn new(x: f64, y: f64) -> Self { Self { x, y } } }
    #[derive(Clone, Copy)]
    pub struct WorldBox { pub min_x: f64, pub min_y: f64, pub max_x: f64, pub max_y: f64 }
//@GEOMETRY@
}

mod grade {
    use crate::geometry::*;
    use crate::schema::snapshot::ElevationSource;
    use crate::stubs::Fault;
    enum Refusal { ElevationRejected, GradingRegionSize, GradingRegionInvalid }
    impl Refusal { fn fault(&self) -> Fault { Fault(String::new()) } }
    impl Fault { fn with_param(self, _: &str, _: String) -> Fault { self } }
    pub struct TerrainRegionData { pub id: String, pub name: String, pub rings: Vec<Vec<[f64; 2]>> }
    const MAX_REGION_VERTICES: usize = 512;
    const BOUNDARY_REACH: f64 = 1e-9;
//@GRADE@
//@GRADE_TESTS@
    pub fn run(source: &ElevationSource, rings: &[Vec<[f64; 2]>], height: i32) -> ElevationSource {
        apply(source, &TerrainRegionData { id: String::new(), name: String::new(), rings: rings.to_vec() }, height).unwrap()
    }
}

mod contour {
    use crate::schema::snapshot::ElevationSource;
    use crate::stubs::{DslValue, Fault, ToValue};
    use crate::terrain::TerrainGridTopology;
    use std::collections::{BTreeMap, BTreeSet};
    const MAXIMUM_LEVELS: i64 = 64;
    const MAXIMUM_SEGMENTS: usize = 4_096;
    const MAXIMUM_ROUTES: usize = 512;
    #[allow(dead_code)]
    const CHUNK_FACES: usize = 2_048;
    const ID_PREFIX: &str = "terrain-contour-";
    const SOURCE_FIELD: &str = "semioTerrainContour";
    const ELEVATION_FIELD: &str = "elevationMetres";
    enum ContourFault { InvalidSource, Density, Canceled }
    impl ContourFault { fn fault(&self) -> Fault { Fault(match self { Self::InvalidSource => "invalid", Self::Density => "density", Self::Canceled => "canceled" }.into()) } }
//@CONTOURS@
//@CONTOUR_TESTS@
    pub fn run(source: &ElevationSource, interval: f64) -> Result<Vec<DslValue>, Fault> { contours(source, interval, || false) }
}

#[cfg(test)]
pub use terrain::TerrainElevationGrid;
use edit::{ElevationEdit, ElevationEditMode as Mode};
use schema::snapshot::ElevationSource;

fn noise(row: usize, column: usize) -> i32 {
    ((row * 37 + column * 91 + row * column * 13) % 4001) as i32 - 2000
}

fn hills(width: usize, height: usize, bounds: [f64; 4], masked: bool) -> ElevationSource {
    let mut mask = terrain::missing_samples::MissingSamples::new(width * height).unwrap();
    let rows = (0..height).map(|row| (0..width).map(|column| {
        if masked && (row * 7 + column * 3) % 23 == 0 { mask.mark_missing(row * width + column); return 0; }
        let (x, y) = (column as f64 / (width - 1) as f64, row as f64 / (height - 1) as f64);
        ((400_000.0 * (x * 9.0).sin() * (y * 7.0).cos() + 150_000.0 * y) as i32 / 1000) * 1000 + noise(row, column)
    }).collect()).collect();
    ElevationSource { bounds, rows_millimetres: rows, missing_samples: mask.encode() }
}

fn rows_json(rows: &[Vec<i32>]) -> String {
    format!("[{}]", rows.iter().map(|row| format!("[{}]", row.iter().map(i32::to_string).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join(",\n      "))
}

fn source_json(source: &ElevationSource) -> String {
    let mask = source.missing_samples.as_deref().map_or_else(|| "null".into(), |mask| format!("\"{mask}\""));
    format!("{{\"bounds\":{:?},\"missingSamples\":{mask},\"rowsMillimetres\":{}}}", source.bounds, rows_json(&source.rows_millimetres))
}

fn golden_edit() -> String {
    let source = hills(13, 9, [5.0, 50.0, 6.0, 51.0], true);
    let smooth = hills(13, 9, [5.0, 50.0, 6.0, 51.0], false);
    let cases: [(&str, bool, u32, u32, u32, i32, &[[u32; 2]]); 12] = [
        ("set-sample", false, 3, 4, 0, 12_345, &[]),
        ("raise-lower", true, 0, 0, 3, 25_000, &[]),
        ("raise-lower", true, 12, 8, 2, -7_001, &[]),
        ("flatten", true, 6, 4, 4, 100_000, &[]),
        ("smooth", true, 6, 4, 3, 100, &[]),
        ("smooth", false, 0, 8, 20, 55, &[]),
        ("offset", true, 0, 0, 0, -1_500, &[]),
        ("fill-missing", true, 6, 4, 5, 42_000, &[]),
        ("raise-lower", true, 1, 1, 2, 9_000, &[[1, 1], [8, 5], [3, 7]]),
        ("smooth", true, 2, 2, 2, 80, &[[2, 2], [9, 2], [9, 6], [2, 6]]),
        ("smooth", false, 0, 0, 1, 100, &[[0, 0], [12, 8]]),
        ("raise-lower", false, 5, 5, 0, 1_000, &[[5, 5], [5, 5], [7, 6]]),
    ];
    let cases = cases.iter().map(|&(operation, masked, column, row, radius, value, stroke)| {
        let mode = match operation { "set-sample" => Mode::SetSample, "raise-lower" => Mode::RaiseLower, "flatten" => Mode::Flatten, "smooth" => Mode::Smooth, "offset" => Mode::Offset, _ => Mode::FillMissing };
        let edit = ElevationEdit { mode, column, row, radius, value };
        let input = if masked { &source } else { &smooth };
        let result = if stroke.is_empty() { edit.apply(input) } else { edit.apply_stroke(input, stroke) }.unwrap();
        let mask = result.missing_samples.as_deref().map_or_else(|| "null".into(), |mask| format!("\"{mask}\""));
        let path = if stroke.is_empty() { String::new() } else { format!(",\"stroke\":{stroke:?}") };
        format!("{{\"operation\":\"{operation}\",\"source\":\"{}\",\"column\":{column},\"row\":{row},\"radius\":{radius},\"value\":{value}{path},\n     \"expected\":{{\"missingSamples\":{mask},\"rowsMillimetres\":{}}}}}", if masked { "masked" } else { "complete" }, rows_json(&result.rows_millimetres))
    }).collect::<Vec<_>>().join(",\n    ");
    format!("{{\n  \"sources\":{{\n    \"masked\":{},\n    \"complete\":{}\n  }},\n  \"cases\":[\n    {cases}\n  ]\n}}\n", source_json(&source), source_json(&smooth))
}

fn regions() -> Vec<(&'static str, Vec<Vec<[f64; 2]>>)> {
    vec![
        ("square with hole", vec![vec![[2.0, 2.0], [10.0, 2.0], [10.0, 10.0], [2.0, 10.0]], vec![[4.0, 4.0], [4.0, 8.0], [8.0, 8.0], [8.0, 4.0]]]),
        ("diagonal edges through samples", vec![vec![[0.0, 0.0], [12.0, 12.0], [0.0, 12.0]]]),
        ("concave star", vec![vec![[8.0, 0.5], [9.7, 5.9], [15.5, 6.2], [11.0, 9.6], [12.6, 15.2], [8.0, 11.9], [3.4, 15.2], [5.0, 9.6], [0.5, 6.2], [6.3, 5.9]]]),
        ("self crossing", vec![vec![[1.0, 1.0], [14.0, 13.0], [14.0, 1.0], [1.0, 13.0]]]),
        ("outside the grid", vec![vec![[-9.0, -9.0], [7.25, -9.0], [7.25, 6.75], [-9.0, 6.75]]]),
        ("thin sliver", vec![vec![[0.0, 3.0], [16.0, 3.0], [16.0, 3.0000000001], [0.0, 3.0000000001]]]),
        ("overlapping holes", vec![vec![[0.0, 0.0], [16.0, 0.0], [16.0, 16.0], [0.0, 16.0]], vec![[3.0, 3.0], [9.0, 3.0], [9.0, 9.0], [3.0, 9.0]], vec![[6.0, 6.0], [13.0, 7.5], [7.5, 13.0]]]),
        ("two vertices", vec![vec![[0.0, 0.0], [16.0, 16.0]]]),
    ]
}

fn golden_grade() -> String {
    let source = hills(17, 17, [0.0, 0.0, 16.0, 16.0], true);
    let cases = regions().into_iter().map(|(name, rings)| {
        let result = grade::run(&source, &rings, 77_000);
        let graded = result.rows_millimetres.iter().map(|row| format!("\"{}\"", row.iter().map(|&h| if h == 77_000 { '#' } else { '.' }).collect::<String>())).collect::<Vec<_>>().join(",");
        format!("{{\"name\":\"{name}\",\"rings\":{rings:?},\n     \"graded\":[{graded}]}}")
    }).collect::<Vec<_>>().join(",\n    ");
    format!("{{\n  \"heightMillimetres\":77000,\n  \"source\":{},\n  \"cases\":[\n    {cases}\n  ]\n}}\n", source_json(&source))
}

fn golden_contours() -> String {
    let bounds = [5.0, 50.0, 6.0, 51.0];
    let mut plateau = hills(9, 7, bounds, false);
    for (row, values) in plateau.rows_millimetres.iter_mut().enumerate() {
        for (column, value) in values.iter_mut().enumerate() { *value = ((row + column) / 3) as i32 * 10_000; }
    }
    let sources = [("complete", hills(13, 9, bounds, false), 100.0), ("masked", hills(13, 9, bounds, true), 75.0), ("plateau", plateau, 10.0), ("fine", hills(7, 5, bounds, false), 33.3)];
    let cases = sources.into_iter().map(|(name, source, interval)| {
        let routes = contour::run(&source, interval).unwrap();
        format!("{{\"name\":\"{name}\",\"intervalMetres\":{interval:?},\n     \"source\":{},\n     \"routes\":[\n       {}\n     ]}}", source_json(&source), routes.iter().map(stubs::DslValue::json).collect::<Vec<_>>().join(",\n       "))
    }).collect::<Vec<_>>().join(",\n    ");
    format!("{{\n  \"cases\":[\n    {cases}\n  ]\n}}\n")
}

fn session(source: &ElevationSource) -> terrain::TerrainSessionCore {
    let grid = terrain::TerrainElevationGrid { bounds: source.bounds, rows_millimetres: source.rows_millimetres.clone(), missing_samples: source.missing_samples.clone() };
    terrain::TerrainSessionCore::new(grid, [5.5, 50.5], 1.5)
}

fn rays(count: usize, span: [f64; 2]) -> Vec<([f64; 3], [f64; 3])> {
    let mut state = 0x2545_f491_4f6c_dd1d_u64;
    let mut next = move || { state ^= state << 13; state ^= state >> 7; state ^= state << 17; (state >> 11) as f64 / (1u64 << 53) as f64 };
    (0..count).map(|index| {
        let target = [(next() - 0.5) * span[0] * 1.1, (next() - 0.5) * span[1] * 1.1, (next() - 0.5) * 800.0];
        let origin = match index % 3 {
            0 => [target[0], target[1], 20_000.0],
            1 => [(next() - 0.5) * span[0] * 2.0, (next() - 0.5) * span[1] * 2.0, 2_000.0 + next() * 30_000.0],
            _ => [(next() - 0.5) * span[0] * 3.0, (next() - 0.5) * span[1] * 3.0, 700.0 + next() * 600.0],
        };
        (origin, std::array::from_fn(|axis| target[axis] - origin[axis]))
    }).collect()
}

const SPAN: [f64; 2] = [70_800.0, 111_320.0];

fn golden_pick() -> String {
    let bounds = [5.0, 50.0, 6.0, 51.0];
    let cases = [("complete", hills(9, 7, bounds, false)), ("masked", hills(9, 7, bounds, true))].into_iter().map(|(name, source)| {
        let session = session(&source);
        let mut all = rays(48, SPAN);
        let mesh = session.mesh.as_ref().unwrap();
        for vertex in [0usize, 4, 10, 31, 62] {
            let [x, y] = [f64::from(mesh.positions[vertex * 3]), f64::from(mesh.positions[vertex * 3 + 1])];
            all.push(([x, y, 20_000.0], [0.0, 0.0, -1.0]));
        }
        let rows = all.into_iter().map(|(origin, direction)| {
            let hit = session.pick_elevation_grid(origin, direction).map_or_else(|| "null".into(), |hit| format!("{{\"position\":{:?},\"coordinates\":{:?},\"sample\":{:?}}}", hit.position, hit.coordinates, hit.sample));
            format!("{{\"origin\":{origin:?},\"direction\":{direction:?},\"hit\":{hit}}}")
        }).collect::<Vec<_>>().join(",\n       ");
        format!("{{\"name\":\"{name}\",\"source\":{},\n     \"rays\":[\n       {rows}\n     ]}}", source_json(&source))
    }).collect::<Vec<_>>().join(",\n    ");
    format!("{{\n  \"origin\":[5.5,50.5],\n  \"exaggeration\":1.5,\n  \"cases\":[\n    {cases}\n  ]\n}}\n")
}

fn time<T>(label: &str, repeats: usize, mut work: impl FnMut() -> T) {
    let mut samples = (0..repeats).map(|_| {
        let start = Instant::now();
        std::hint::black_box(work());
        start.elapsed().as_secs_f64() * 1e6
    }).collect::<Vec<_>>();
    samples.sort_by(f64::total_cmp);
    println!("{label}\t{:.1}", samples[repeats / 2]);
}

fn bench() {
    let side = SIDE as u32;
    let bounds = [5.0, 50.0, 6.0, 51.0];
    let source = hills(SIDE, SIDE, bounds, false);
    println!("grid\t{SIDE}x{SIDE}\nkernel\tmedian_us");
    let stroke = |radius: u32| {
        let spacing = ((radius + 1) / 2).max(1);
        let samples = (0..64).scan((0u32, 1i32), |(column, step), index| {
            let point = [*column, side / 2 + index % 2 * spacing];
            if *column as i32 + *step * spacing as i32 >= side as i32 || (*column as i32 + *step * (spacing as i32)) < 0 { *step = -*step; }
            *column = (*column as i32 + *step * spacing as i32) as u32;
            Some(point)
        }).take(if spacing == 1 { 64 } else { 40 }).collect::<Vec<_>>();
        samples
    };
    for (label, mode, value, radius) in [("edit raise stroke r4", Mode::RaiseLower, 1_000, 4), ("edit smooth stroke r4", Mode::Smooth, 80, 4), ("edit smooth stroke r64", Mode::Smooth, 80, 64)] {
        let mut samples = stroke(radius);
        if radius >= side / 2 { samples = (0..64).map(|i| [i % 2 * (side - 1), side / 2]).take(if SIDE == 65 { 32 } else { 8 }).collect(); }
        let edit = ElevationEdit { mode, column: samples[0][0], row: samples[0][1], radius, value };
        match edit.validate_stroke(&samples) {
            Ok(stamps) => { println!("# {label}: {stamps} stamps"); time(label, 21, || edit.apply_stroke(&source, &samples).unwrap()); }
            Err(error) => println!("# {label}: {}", error.message),
        }
    }
    let single = ElevationEdit { mode: Mode::RaiseLower, column: side / 2, row: side / 2, radius: 4, value: 1_000 };
    time("edit single stamp r4", 101, || single.apply(&source).unwrap());
    for (label, interval) in [("contours 50 m", 50.0), ("contours 200 m", 200.0)] {
        match contour::run(&source, interval) {
            Ok(routes) => { println!("# {label}: {} routes", routes.len()); time(label, 21, || contour::run(&source, interval).unwrap()); }
            Err(error) => { println!("# {label}: refused {}", error.0); time(label, 21, || contour::run(&source, interval).is_err()); }
        }
    }
    let circle = |count: usize| vec![(0..count).map(|i| { let a = i as f64 / count as f64 * std::f64::consts::TAU; [5.5 + 0.45 * a.cos(), 50.5 + 0.45 * a.sin()] }).collect::<Vec<_>>()];
    for (label, rings) in [("grade 4 vertices", circle(4)), ("grade 512 vertices", circle(512))] {
        time(label, 21, || grade::run(&source, &rings, 100_000));
    }
    let session = session(&source);
    let all = rays(300, SPAN);
    let hits = all.iter().filter(|(o, d)| session.pick_elevation_grid(*o, *d).is_some()).count();
    println!("# pick: {hits} of {} rays hit", all.len());
    let start = Instant::now();
    for _ in 0..5 { for (origin, direction) in &all { std::hint::black_box(session.pick_elevation_grid(*origin, *direction)); } }
    println!("pick (mean per ray)\t{:.2}", start.elapsed().as_secs_f64() * 1e6 / (5 * all.len()) as f64);
}

fn main() {
    let arguments = std::env::args().collect::<Vec<_>>();
    if arguments[1] == "bench" { return bench(); }
    let out = std::path::Path::new(&arguments[2]);
    for (name, body) in [("edit.json", golden_edit()), ("grade.json", golden_grade()), ("contours.json", golden_contours()), ("pick.json", golden_pick())] {
        std::fs::write(out.join(name), body).unwrap();
    }
}
