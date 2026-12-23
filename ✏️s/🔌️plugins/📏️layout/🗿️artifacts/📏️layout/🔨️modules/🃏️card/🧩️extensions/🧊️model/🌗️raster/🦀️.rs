//! 🌗️ A deterministic software z-buffer with smoothed two-sided shading.

use crate::view::Projected;

const LIGHT: [f64; 3] = [-0.37, 0.56, 0.74];
const CLUSTERS: usize = 16;

/// 🌗️ Brightness of a surface with camera normal `normal`, seen from `towards`.
pub fn brightness(normal: [f64; 3], towards: [f64; 3]) -> f64 {
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let length = dot(normal, normal).sqrt();
    if length == 0.0 {
        return 0.35;
    }
    let side = if dot(normal, towards) < 0.0 { -1.0 } else { 1.0 };
    0.35 + 0.65 * (side * dot(normal, LIGHT) / length).max(0.0)
}

/// 🧶️ The normals of one vertex, grouped so that faces within the crease angle shade as one surface.
#[derive(Clone, Default)]
pub struct Clusters(Vec<([f64; 3], [f64; 3])>);

impl Clusters {
    /// ➕️ Adds the area-weighted normal of one face; returns its group, or `None` when the face shades flat.
    pub fn add(&mut self, normal: [f64; 3], cosine: f64) -> Option<usize> {
        let unit = normalized(normal);
        for (index, (first, sum)) in self.0.iter_mut().enumerate() {
            let dot = first[0] * unit[0] + first[1] * unit[1] + first[2] * unit[2];
            if dot.abs() >= cosine {
                (0..3).for_each(|axis| sum[axis] += normal[axis] * dot.signum());
                return Some(index);
            }
        }
        (self.0.len() < CLUSTERS).then(|| {
            self.0.push((unit, normal));
            self.0.len() - 1
        })
    }

    /// 🧭️ The smoothed normal of a group.
    pub fn normal(&self, group: usize) -> [f64; 3] {
        self.0[group].1
    }
}

fn normalized(vector: [f64; 3]) -> [f64; 3] {
    let length = (vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]).sqrt();
    vector.map(|value| value / length)
}

/// 🖼️ A depth and brightness buffer with `samples`² samples per pixel.
#[derive(Default)]
pub struct Raster {
    pub columns: u32,
    pub rows: u32,
    samples: usize,
    scale: [f64; 2],
    depth: Vec<f32>,
    shade: Vec<u8>,
}

impl Raster {
    /// 🐘️ Heap bytes of the depth and shade samples.
    pub fn bytes(&self) -> usize {
        self.depth.capacity() * size_of::<f32>() + self.shade.capacity()
    }

    /// 🖼️ Covers `size` at about `density` pixels per unit, with at most `limit` pixels.
    pub fn new(size: [f64; 2], density: f64, limit: usize, samples: usize) -> Self {
        let wanted = size[0] * size[1] * density * density;
        let density = if wanted > limit as f64 { density * (limit as f64 / wanted).sqrt() } else { density };
        let columns = ((size[0] * density).floor() as u32).clamp(1, 8192);
        let rows = ((size[1] * density).floor() as u32).clamp(1, 8192);
        let count = columns as usize * rows as usize * samples * samples;
        let scale = [f64::from(columns) * samples as f64 / size[0], f64::from(rows) * samples as f64 / size[1]];
        Self { columns, rows, samples, scale, depth: vec![f32::NEG_INFINITY; count], shade: vec![0; count] }
    }

    /// 🔺️ Draws one triangle with a brightness per corner; returns the samples visited.
    pub fn triangle(&mut self, corners: [Projected; 3], light: [f64; 3]) -> usize {
        let at = corners.map(|corner| [corner.at[0] * self.scale[0], corner.at[1] * self.scale[1]]);
        let edge = |a: [f64; 2], b: [f64; 2], p: [f64; 2]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
        let area = edge(at[0], at[1], at[2]);
        if area.abs() < 1e-12 {
            return 0;
        }
        let width = self.columns as usize * self.samples;
        let range = |axis: usize, limit: usize| {
            let low = at[0][axis].min(at[1][axis]).min(at[2][axis]);
            let high = at[0][axis].max(at[1][axis]).max(at[2][axis]);
            ((low - 0.5).ceil().max(0.0) as usize)..((high - 0.5).floor() + 1.0).clamp(0.0, limit as f64) as usize
        };
        let (columns, rows) = (range(0, width), range(1, self.rows as usize * self.samples));
        let visited = columns.len() * rows.len();
        for row in rows {
            for column in columns.clone() {
                let point = [column as f64 + 0.5, row as f64 + 0.5];
                let weights = [edge(at[1], at[2], point) / area, edge(at[2], at[0], point) / area, edge(at[0], at[1], point) / area];
                if weights.iter().any(|weight| *weight < -1e-9) {
                    continue;
                }
                let near = (weights[0] * corners[0].near + weights[1] * corners[1].near + weights[2] * corners[2].near) as f32;
                let index = row * width + column;
                if near > self.depth[index] {
                    self.depth[index] = near;
                    let light = weights[0] * light[0] + weights[1] * light[1] + weights[2] * light[2];
                    self.shade[index] = (light.clamp(0.0, 1.0) * 255.0).round() as u8;
                }
            }
        }
        visited
    }

    /// 🎨️ Resolves the samples into straight-alpha RGBA8 tinted with `color`.
    pub fn pixels(&self, color: [f32; 4]) -> Vec<u8> {
        let width = self.columns as usize * self.samples;
        let mut out = Vec::with_capacity(self.columns as usize * self.rows as usize * 4);
        for row in 0..self.rows as usize {
            for column in 0..self.columns as usize {
                let (mut covered, mut sum) = (0u32, 0u32);
                for down in 0..self.samples {
                    for right in 0..self.samples {
                        let index = (row * self.samples + down) * width + column * self.samples + right;
                        if self.depth[index] > f32::NEG_INFINITY {
                            covered += 1;
                            sum += u32::from(self.shade[index]);
                        }
                    }
                }
                if covered == 0 {
                    out.extend([0; 4]);
                    continue;
                }
                let light = sum as f32 / covered as f32 / 255.0;
                out.extend([0, 1, 2].map(|channel| (color[channel] * light * 255.0).round() as u8));
                out.push((color[3] * covered as f32 / (self.samples * self.samples) as f32 * 255.0).round() as u8);
            }
        }
        out
    }
}
