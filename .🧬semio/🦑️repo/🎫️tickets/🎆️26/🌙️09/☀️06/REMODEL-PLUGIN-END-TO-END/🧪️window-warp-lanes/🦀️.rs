#[path = "warp.rs"]
mod warp;
use warp::*;

fn next(state: &mut u64) -> f64 {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (*state >> 11) as f64 / (1u64 << 53) as f64
}

/// Runs `count` hypotheses on a 320×240 scene and folds every sample bit (and every miss) into one hash.
#[unsafe(no_mangle)]
pub extern "C" fn run(path: u32, lensed: u32, count: u32, wild: u32) -> u64 {
    let (width, height) = (320u32, 240u32);
    let mut state = 7u64;
    let data: Vec<f32> = (0..width * height).map(|_| (next(&mut state) * 255.0) as f32).collect();
    let image = Raster { data: &data, width, height };
    let (focal, stride) = (960.0, width as usize + 8);
    let rays: Vec<[f32; 2]> = (0..stride * (height as usize + 8)).map(|i| [(((i % stride) as f64 - 4.0 - 160.0) / focal) as f32, (((i / stride) as f64 - 4.0 - 120.0) / focal) as f32]).collect();
    let steps: Vec<isize> = (-3isize..=3).flat_map(|dy| (-3isize..=3).filter(move |dx| (dx + dy) % 2 == 0).map(move |dx| dy * stride as isize + dx)).collect();
    let lens = BrownLens { fx: focal as f32, fy: focal as f32, cx: 160.0, cy: 120.0, skew: 0.3, k1: -0.05, k2: 0.01, k3: 0.002, p1: 0.001, p2: -0.001 };
    let mut hash = 0xcbf29ce484222325u64;
    let scale = if wild == 1 { 1.0 } else { 0.05 };
    for index in 0..count {
        let (x, y) = (index as usize * 37 % width as usize, index as usize * 53 % height as usize);
        let normal = [(next(&mut state) - 0.5) * scale, (next(&mut state) - 0.5) * scale, -1.0];
        let offset = -(2.0 + 4.0 * next(&mut state));
        let tx = (next(&mut state) - 0.5) * 20.0 * scale;
        let mut rows = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        rows[0][2] = tx / -offset;
        rows[1][2] = (next(&mut state) - 0.5) * scale;
        rows[2][0] = (next(&mut state) - 0.5) * scale * 8.0;
        rows[2][2] = 1.0 + (next(&mut state) - 0.7) * scale * 2.0;
        if lensed == 0 {
            for column in 0..3 {
                rows[0][column] = focal * rows[0][column] + 160.0 * rows[2][column];
                rows[1][column] = focal * rows[1][column] + 120.0 * rows[2][column];
            }
        }
        let cast = Cast { rays: &rays, steps: &steps, center: ((y + 4) * stride + x + 4) as isize, normal: normal.map(|v| v as f32), offset: offset as f32, rows: rows.map(|r| r.map(|v| v as f32)) };
        let mut values = [0.0f32; 25];
        let through = (lensed == 1).then_some(&lens);
        let found = match path {
            0 => match through {
                Some(lens) => sample_scalar(&cast, image, &mut values, |x, y| Some(lens.project(x, y))),
                None => sample_scalar(&cast, image, &mut values, |x, y| Some([x, y])),
            },
            _ => sample_window(&cast, image, &mut values, through),
        };
        let mut fold = |word: u64| hash = (hash ^ word).wrapping_mul(0x100000001b3);
        match found {
            Some(()) => values.iter().for_each(|value| fold(u64::from(value.to_bits()))),
            None => fold(u64::MAX),
        }
    }
    hash
}
