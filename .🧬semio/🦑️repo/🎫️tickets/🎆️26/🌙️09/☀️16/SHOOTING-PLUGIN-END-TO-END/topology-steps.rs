//! ⏱️ Longest single step of the Rust topology build; link against the library `projection-bench-isolation.py` leaves in `🗑️generated/speed`.
use semio_renderer_projected_linework::topology::MeshTopologyBuilder;
use std::time::Instant;

fn sphere(welded: bool) -> Vec<[[f32; 3]; 3]> {
    let (rows, columns) = (201, 250);
    let vertex = |i: usize, j: usize| -> [f32; 3] {
        let polar = std::f32::consts::PI * i as f32 / rows as f32;
        let around = std::f32::consts::TAU * (if welded { j % columns } else { j }) as f32 / columns as f32;
        if welded && (i == 0 || i == rows) {
            return [0.0, 10.0 * polar.cos(), 0.0];
        }
        [10.0 * polar.sin() * around.cos(), 10.0 * polar.cos(), 10.0 * polar.sin() * around.sin()]
    };
    let mut triangles = Vec::new();
    for i in 0..rows {
        for j in 0..columns {
            let [a, b, c, d] = [vertex(i, j), vertex(i, j + 1), vertex(i + 1, j), vertex(i + 1, j + 1)];
            if i > 0 {
                triangles.push([a, b, d]);
            }
            if i + 1 < rows {
                triangles.push([a, d, c]);
            }
        }
    }
    triangles
}

fn main() {
    let quad = [[[-20.0, -20.0, -12.0], [20.0, -20.0, -12.0], [20.0, 20.0, -12.0]], [[-20.0, -20.0, -12.0], [20.0, 20.0, -12.0], [-20.0, 20.0, -12.0]]];
    let terrain: Vec<[[f32; 3]; 3]> = (0..224 * 224).flat_map(|cell| {
        let at = |x: usize, y: usize| [x as f32 * 0.45, y as f32 * 0.45, 0.0];
        let (x, y) = (cell % 224, cell / 224);
        [[at(x, y), at(x + 1, y), at(x + 1, y + 1)], [at(x, y), at(x + 1, y + 1), at(x, y + 1)]]
    }).collect();
    for (name, triangles) in [("closed sphere", sphere(true)), ("sphere with open seam", sphere(false)), ("closed sphere over an open quad", sphere(true).into_iter().chain(quad).collect()), ("open terrain", terrain)] {
        let mut builder = MeshTopologyBuilder::with_capacity(triangles.len());
        for triangle in &triangles {
            builder.add(*triangle, None);
        }
        let (mut total, mut longest) = (0.0f64, 0.0f64);
        let edges = loop {
            let start = Instant::now();
            let topology = builder.step(1024);
            let spent = start.elapsed().as_secs_f64() * 1e3;
            total += spent;
            longest = longest.max(spent);
            if let Some(topology) = topology {
                break topology.edges();
            }
        };
        println!("{name} triangles {} edges {edges} total_ms {total:.1} longest_step_ms {longest:.2}", triangles.len());
    }
}
