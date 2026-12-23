//! ✂️ Feature edges and exact hidden-line removal. An edge is drawn when it bounds the surface, folds by more than the
//! crease angle or is a silhouette; each triangle that lies in front removes the exact parameter interval it covers.

use crate::view::Projected;
use std::collections::HashMap;

const SHORTEST: f64 = 0.05;

/// 🪢️ One welded edge and the far corner of its first two triangles.
#[derive(Clone, Copy, Debug)]
pub struct Edge {
    pub ends: [u32; 2],
    pub opposite: [u32; 2],
    pub faces: u32,
}

/// 🪢️ The edges of a soup in first-seen order.
#[derive(Default)]
pub struct Edges {
    pub list: Vec<Edge>,
    found: HashMap<[u32; 2], u32>,
}

impl Edges {
    /// 🔺️ Adds the three edges of one triangle.
    pub fn add(&mut self, corners: [u32; 3]) {
        for index in 0..3 {
            let (a, b, far) = (corners[index], corners[(index + 1) % 3], corners[(index + 2) % 3]);
            let ends = [a.min(b), a.max(b)];
            let next = self.list.len() as u32;
            let at = *self.found.entry(ends).or_insert(next);
            if at == next {
                self.list.push(Edge { ends, opposite: [far, far], faces: 1 });
            } else {
                let edge = &mut self.list[at as usize];
                edge.opposite[1] = far;
                edge.faces += 1;
            }
        }
    }
}

/// 📐️ How far the surface folds at an edge, in degrees, whatever the winding.
pub fn fold(a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3]) -> f64 {
    let sub = |p: [f64; 3], q: [f64; 3]| [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
    let dot = |p: [f64; 3], q: [f64; 3]| p[0] * q[0] + p[1] * q[1] + p[2] * q[2];
    let along = sub(b, a);
    let across = |p: [f64; 3]| {
        let from = sub(p, a);
        let share = dot(from, along) / dot(along, along);
        [from[0] - along[0] * share, from[1] - along[1] * share, from[2] - along[2] * share]
    };
    let (u, v) = (across(c), across(d));
    let lengths = (dot(u, u) * dot(v, v)).sqrt();
    if lengths > 0.0 { 180.0 - (dot(u, v) / lengths).clamp(-1.0, 1.0).acos().to_degrees() } else { 0.0 }
}

/// 🌓️ Whether both far corners fall on one side of the projected edge, so the surface turns away there.
pub fn silhouette(ends: [[f64; 2]; 2], c: [f64; 2], d: [f64; 2]) -> bool {
    let [a, b] = ends;
    let along = [b[0] - a[0], b[1] - a[1]];
    let length = along[0].hypot(along[1]);
    let side = |p: [f64; 2]| (along[0] * (p[1] - a[1]) - along[1] * (p[0] - a[0])) / length;
    let (c, d) = (side(c), side(d));
    const EPSILON: f64 = 1e-7;
    length > 0.0 && ((c.max(d) > EPSILON && c.min(d) > -EPSILON) || (c.min(d) < -EPSILON && c.max(d) < EPSILON))
}

/// 🧮️ A uniform grid over the projected triangles.
#[derive(Default)]
pub struct Occluders {
    origin: [f64; 2],
    cell: [f64; 2],
    across: usize,
    cells: Vec<Vec<u32>>,
    stamps: Vec<u32>,
    stamp: u32,
}

impl Occluders {
    /// 🧮️ An empty grid over `bounds` for `count` triangles.
    pub fn new(bounds: [f64; 4], count: usize) -> Self {
        let across = ((count as f64 / 2.0).sqrt() as usize).clamp(1, 192);
        let cell = [((bounds[2] - bounds[0]) / across as f64).max(1e-9), ((bounds[3] - bounds[1]) / across as f64).max(1e-9)];
        Self { origin: [bounds[0], bounds[1]], cell, across, cells: vec![Vec::new(); across * across], stamps: vec![0; count], stamp: 0 }
    }

    fn column(&self, value: f64, axis: usize) -> usize {
        (((value - self.origin[axis]) / self.cell[axis]).floor().max(0.0) as usize).min(self.across - 1)
    }

    /// 🔺️ Files one triangle; returns the cells it touches.
    pub fn add(&mut self, index: u32, corners: [Projected; 3]) -> usize {
        let range = |axis: usize| {
            let values = corners.map(|corner| corner.at[axis]);
            self.column(values[0].min(values[1]).min(values[2]) - 1e-6, axis)..=self.column(values[0].max(values[1]).max(values[2]) + 1e-6, axis)
        };
        let (columns, rows) = (range(0), range(1));
        let mut count = 0;
        for row in rows {
            for column in columns.clone() {
                self.cells[row * self.across + column].push(index);
                count += 1;
            }
        }
        count
    }

    /// ✂️ The parameter intervals of the edge that stay visible, and the number of triangles tried.
    pub fn visible(&mut self, from: Projected, to: Projected, tolerance: f64, corners: impl Fn(u32) -> [Projected; 3]) -> (Vec<[f64; 2]>, usize) {
        self.stamp += 1;
        let (a, b) = (from.at, to.at);
        let length = (b[0] - a[0]).hypot(b[1] - a[1]);
        let mut hidden: Vec<[f64; 2]> = Vec::new();
        let mut tried = 0;
        let columns = self.column(a[0].min(b[0]), 0)..=self.column(a[0].max(b[0]), 0);
        'columns: for column in columns {
            let (mut low, mut high) = (a[1].min(b[1]), a[1].max(b[1]));
            if (b[0] - a[0]).abs() > 1e-9 {
                let height = |x: f64| a[1] + (b[1] - a[1]) * ((x - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
                let left = self.origin[0] + column as f64 * self.cell[0];
                let (p, q) = (height(left), height(left + self.cell[0]));
                (low, high) = (p.min(q), p.max(q));
            }
            for row in self.column(low - 1e-6, 1)..=self.column(high + 1e-6, 1) {
                for &index in &self.cells[row * self.across + column] {
                    if std::mem::replace(&mut self.stamps[index as usize], self.stamp) == self.stamp {
                        continue;
                    }
                    tried += 1;
                    if let Some(interval) = covered(from, to, corners(index), tolerance) {
                        hidden.push(interval);
                        if interval[0] <= 0.0 && interval[1] >= 1.0 {
                            break 'columns;
                        }
                    }
                }
            }
        }
        hidden.sort_unstable_by(|x, y| x[0].total_cmp(&y[0]));
        let mut visible = Vec::new();
        let mut reached = 0.0f64;
        for [start, end] in hidden.into_iter().chain([[1.0, 1.0]]) {
            if (start - reached) * length > SHORTEST {
                visible.push([reached, start]);
            }
            reached = reached.max(end);
        }
        (visible, tried)
    }
}

fn covered(from: Projected, to: Projected, mut corners: [Projected; 3], tolerance: f64) -> Option<[f64; 2]> {
    let cross = |o: [f64; 2], p: [f64; 2], q: [f64; 2]| (p[0] - o[0]) * (q[1] - o[1]) - (p[1] - o[1]) * (q[0] - o[0]);
    let mut area = cross(corners[0].at, corners[1].at, corners[2].at);
    if area.abs() < 1e-9 {
        return None;
    }
    if area < 0.0 {
        corners.swap(1, 2);
        area = -area;
    }
    let mut range = [0.0f64, 1.0f64];
    let mut keep = |at_start: f64, at_end: f64| {
        if at_start < 0.0 && at_end < 0.0 {
            range = [1.0, 0.0];
        } else if at_start < 0.0 {
            range[0] = range[0].max(at_start / (at_start - at_end));
        } else if at_end < 0.0 {
            range[1] = range[1].min(at_start / (at_start - at_end));
        }
    };
    let [a, b, c] = corners;
    for (p, q) in [(a, b), (b, c), (c, a)] {
        let slack = (q.at[0] - p.at[0]).hypot(q.at[1] - p.at[1]) * 1e-7;
        keep(cross(p.at, q.at, from.at) + slack, cross(p.at, q.at, to.at) + slack);
    }
    let surface = |point: [f64; 2]| (cross(b.at, c.at, point) * a.near + cross(c.at, a.at, point) * b.near + cross(a.at, b.at, point) * c.near) / area;
    keep(surface(from.at) - from.near - tolerance, surface(to.at) - to.near - tolerance);
    (range[1] > range[0]).then_some(range)
}

/// 🔗️ Joins segments that share an end into polylines, in a stable order.
pub fn chain(segments: &[[[f64; 2]; 2]]) -> Vec<Vec<[f64; 2]>> {
    let key = |point: [f64; 2]| point.map(|value| (value * 1e6).round() as i64);
    let mut ends: HashMap<[i64; 2], Vec<usize>> = HashMap::new();
    for (index, segment) in segments.iter().enumerate() {
        ends.entry(key(segment[0])).or_default().push(index);
        ends.entry(key(segment[1])).or_default().push(index);
    }
    let mut used = vec![false; segments.len()];
    let mut lines = Vec::new();
    for start in 0..segments.len() {
        if std::mem::replace(&mut used[start], true) {
            continue;
        }
        let mut line = segments[start].to_vec();
        for _ in 0..2 {
            loop {
                let tip = key(line[line.len() - 1]);
                let Some(list) = ends.get_mut(&tip) else { break };
                let Some(next) = list.pop() else { break };
                if std::mem::replace(&mut used[next], true) {
                    continue;
                }
                let [p, q] = segments[next];
                line.push(if key(p) == tip { q } else { p });
            }
            line.reverse();
        }
        lines.push(line);
    }
    lines
}
