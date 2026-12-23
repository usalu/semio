//! 🧪️ Times the model card on generated meshes: first shaded partial, finished drawing and longest single turn.

use semio_s_artifact_layout_card::*;
use std::time::Instant;

struct Nothing;
impl CardServices for Nothing {
    fn outline(&self, _: &str, _: &str, _: f64) -> Option<CardOutline> {
        None
    }
}

fn torus(columns: usize, rows: usize, noise: f32) -> Vec<u8> {
    let point = |i: usize, j: usize| {
        let (i, j) = (i % columns, j % rows);
        let (a, b) = (i as f32 / columns as f32 * std::f32::consts::TAU, j as f32 / rows as f32 * std::f32::consts::TAU);
        let bump = 1.0 + noise * ((i * 7919 + j * 104_729) % 101) as f32 / 101.0;
        let r = 1.0 + 0.4 * b.cos() * bump;
        [r * a.cos(), 0.4 * b.sin() * bump, r * a.sin()]
    };
    let mut bytes = vec![0; 80];
    bytes.extend(((columns * rows * 2) as u32).to_le_bytes());
    for i in 0..columns {
        for j in 0..rows {
            let [a, b, c, d] = [point(i, j), point(i, j + 1), point(i + 1, j + 1), point(i + 1, j)];
            for triangle in [[a, b, c], [a, c, d]] {
                bytes.extend([0; 12]);
                triangle.iter().flatten().for_each(|value| bytes.extend(value.to_le_bytes()));
                bytes.extend([0; 2]);
            }
        }
    }
    bytes
}

fn main() {
    for (name, columns, rows, noise) in [("smooth 10k", 100, 50, 0.0), ("smooth 100k", 316, 158, 0.0), ("smooth 500k", 707, 354, 0.0), ("noisy 100k", 316, 158, 0.3)] {
        let bytes = torus(columns, rows, noise);
        for style in ["shaded-lines", "lines"] {
            let content = CardContent::parse(&format!("{{\"style\":\"{style}\"}}")).unwrap();
            let input = CardInput { size: [480.0, 360.0], content, asset: Some(CardAsset { mime: "model/stl".into(), bytes: bytes.clone() }), fidelity: CardFidelity::Preview { pixels_per_unit: 2.0 } };
            let start = Instant::now();
            let mut job = (model::ENTRY.open)(input);
            let (mut first, mut longest, mut turns) = (None, 0.0f64, 0);
            loop {
                let turn = Instant::now();
                let result = job.step(CardBudget { units: 256 }, &Nothing);
                longest = longest.max(turn.elapsed().as_secs_f64());
                turns += 1;
                match result {
                    CardTurn::Pending { partial, .. } => first = first.or(partial.map(|_| start.elapsed().as_secs_f64())),
                    CardTurn::Ready { .. } => break,
                    CardTurn::Refused { issue } => panic!("{}", issue.en),
                }
            }
            println!("{name:12} {style:13} first {:>6.0} ms  done {:>6.0} ms  longest turn {:>5.1} ms  turns {turns}", first.unwrap_or(0.0) * 1e3, start.elapsed().as_secs_f64() * 1e3, longest * 1e3);
        }
    }
}
