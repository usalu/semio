//! 🧹️ Sweep of a line over a section: the area and first moments of the part beyond the line for falling positions, each in the time of the edges the line cuts instead of all edges of the outline. By Green's theorem an edge adds the integrals of `t`, `s t` and `t²/2` over `s`, with `s` along the normal of the line and `t` along the line; the cut itself has a constant `s` and adds nothing. See [`super`].

use super::*;

/// 📐️ One edge from its lower end `(s, t)` to its upper end, `sign` with the direction it is walked in and with a hole.
#[derive(Clone, Copy)]
struct Edge {
    low: (f64, f64),
    high: (f64, f64),
    sign: f64,
}

impl Edge {
    fn above(&self, c: f64) -> [f64; 3] {
        let (s0, t0) = if c <= self.low.0 { self.low } else { (c, self.low.1 + (c - self.low.0) / (self.high.0 - self.low.0) * (self.high.1 - self.low.1)) };
        let (s1, t1) = self.high;
        let share = self.sign * (s1 - s0) / 6.0;
        [3.0 * share * (t0 + t1), share * (s0 * (2.0 * t0 + t1) + s1 * (t0 + 2.0 * t1)), share * (t0 * t0 + t0 * t1 + t1 * t1)]
    }
}

fn plus(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|k| a[k] + b[k])
}

/// 🧹️ The state of one sweep: the edges still below the line, sorted by their upper end, those it cuts, and the sum of those entirely beyond it.
pub(super) struct Sweep {
    normal: (f64, f64),
    waiting: Vec<Edge>,
    cut: Vec<Edge>,
    passed: [f64; 3],
}

impl Sweep {
    pub(super) fn of(loops: &[Loop], normal: (f64, f64)) -> Self {
        let place = |p: (f64, f64)| (p.0 * normal.0 + p.1 * normal.1, p.1 * normal.0 - p.0 * normal.1);
        let mut waiting: Vec<Edge> = loops
            .iter()
            .flat_map(|l| {
                let turned = if l.hole != (signed_area(&l.pts).0 < 0.0) { -1.0 } else { 1.0 };
                (0..l.pts.len()).filter_map(move |i| {
                    let (a, b) = (place(l.pts[i]), place(l.pts[(i + 1) % l.pts.len()]));
                    if a.0 < b.0 {
                        Some(Edge { low: a, high: b, sign: -turned })
                    } else if a.0 > b.0 {
                        Some(Edge { low: b, high: a, sign: turned })
                    } else {
                        None
                    }
                })
            })
            .collect();
        waiting.sort_by(|a, b| a.high.0.total_cmp(&b.high.0));
        Self { normal, waiting, cut: Vec::new(), passed: [0.0; 3] }
    }

    /// ✂️ Area and first moments about the origin of the part with `y n_y + z n_z ≥ c`; `c` must not rise from call to call.
    pub(super) fn beyond(&mut self, c: f64) -> (f64, f64, f64) {
        while let Some(edge) = self.waiting.pop_if(|edge| edge.high.0 > c) {
            self.cut.push(edge);
        }
        let passed = &mut self.passed;
        self.cut.retain(|edge| {
            let kept = edge.low.0 < c;
            if !kept {
                *passed = plus(*passed, edge.above(c));
            }
            kept
        });
        let [area, along, across] = self.cut.iter().fold(self.passed, |sum, edge| plus(sum, edge.above(c)));
        (area, along * self.normal.0 - across * self.normal.1, along * self.normal.1 + across * self.normal.0)
    }
}
