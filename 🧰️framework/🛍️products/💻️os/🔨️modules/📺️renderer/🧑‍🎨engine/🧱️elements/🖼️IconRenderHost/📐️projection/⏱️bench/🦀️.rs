//! ⏱️ Index build, line classification and mesh topology of a tessellated sphere over a ground quad.

use semio_renderer_projected_linework::topology::{MeshTopology, MeshTopologyBuilder, Silhouettes};
use semio_renderer_projected_linework::visibility::{LineStep, Occluders};
use std::time::Instant;

/// 🌐️ A tilted sphere in screen units with its ground quad, `2 * longitudes * (latitudes - 1) + 2` triangles in mesh precision.
fn scene(latitudes: usize, longitudes: usize) -> Vec<[[f32; 3]; 3]> {
    let point = |latitude: usize, longitude: usize| {
        let theta = std::f64::consts::PI * latitude as f64 / latitudes as f64;
        let phi = std::f64::consts::TAU * (longitude % longitudes) as f64 / longitudes as f64;
        let [x, y, z] = if latitude == 0 { [0.0, 1.0, 0.0] } else if latitude == latitudes { [0.0, -1.0, 0.0] } else { [theta.sin() * phi.cos(), theta.cos(), theta.sin() * phi.sin()] };
        let (sine, cosine) = 0.4f64.sin_cos();
        let [y, z] = [cosine * y - sine * z, sine * y + cosine * z];
        let (sine, cosine) = 0.3f64.sin_cos();
        let [x, z] = [cosine * x + sine * z, cosine * z - sine * x];
        [x * 350.0, y * 350.0, z * 0.35]
    };
    let mut triangles = Vec::new();
    for latitude in 0..latitudes {
        for longitude in 0..longitudes {
            let [a, b, c, d] = [point(latitude, longitude), point(latitude, longitude + 1), point(latitude + 1, longitude), point(latitude + 1, longitude + 1)];
            if latitude > 0 {
                triangles.push([a, b, d]);
            }
            if latitude + 1 < latitudes {
                triangles.push([a, d, c]);
            }
        }
    }
    let ground = [[-480.0, -380.0, 0.6], [480.0, -380.0, 0.6], [480.0, 380.0, 0.6], [-480.0, 380.0, 0.6]];
    triangles.push([ground[0], ground[1], ground[2]]);
    triangles.push([ground[0], ground[2], ground[3]]);
    triangles.iter().map(|triangle| triangle.map(|point| point.map(|value| value as f32))).collect()
}

fn milliseconds(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1e3
}

fn topology(triangles: &[[[f32; 3]; 3]]) -> MeshTopology {
    let mut builder = MeshTopologyBuilder::with_capacity(triangles.len());
    for triangle in triangles {
        builder.add(*triangle, None);
    }
    loop {
        if let Some(topology) = builder.step(1024) {
            return topology;
        }
    }
}

fn main() {
    for (name, latitudes, longitudes) in [("10k", 51, 100), ("100k", 201, 250)] {
        let triangles = scene(latitudes, longitudes);
        let start = Instant::now();
        let mut occluders = Occluders::new((1000, 800));
        for triangle in &triangles {
            occluders.insert(*triangle);
        }
        let index = milliseconds(start);
        let start = Instant::now();
        let mesh = topology(&triangles);
        let build = milliseconds(start);
        let facing: Vec<f64> = triangles.iter().map(|[a, b, c]| f64::from(b[0] - a[0]) * f64::from(c[1] - a[1]) - f64::from(b[1] - a[1]) * f64::from(c[0] - a[0])).collect();
        let start = Instant::now();
        let counts = [mesh.creases(30.0).count(), mesh.boundaries().count(), mesh.silhouettes(Silhouettes::Edges { facing: &facing }).count()];
        let queries = milliseconds(start);
        let start = Instant::now();
        let (mut spans, mut length) = (0usize, 0.0f64);
        for edge in 0..mesh.edges() {
            let mut line = occluders.line(mesh.points(edge));
            loop {
                match line.next(&occluders) {
                    LineStep::Complete => break,
                    LineStep::Pending => {}
                    LineStep::Segment { points, hidden } => {
                        spans += 1;
                        if !hidden {
                            length += f64::from((points[1][0] - points[0][0]).hypot(points[1][1] - points[0][1]));
                        }
                    }
                }
            }
        }
        let classify = milliseconds(start);
        println!("rust {name} triangles={} index_ms={index:.1} classify_ms={classify:.1} topology_ms={build:.1} queries_ms={queries:.1} edges={} spans={spans} visible_px={length:.0} creases={} boundaries={} silhouettes={}", triangles.len(), mesh.edges(), counts[0], counts[1], counts[2]);
    }
}
