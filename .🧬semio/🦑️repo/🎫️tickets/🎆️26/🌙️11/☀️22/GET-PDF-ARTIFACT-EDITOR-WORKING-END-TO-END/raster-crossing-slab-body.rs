        const SLAB_ROWS: usize = 128;
        let mut crossings: Vec<Vec<(f64, i32)>> = Vec::new();
        crossings.try_reserve_exact(rows.min(SLAB_ROWS)).map_err(|_| PageRasterError::Capacity)?;
        crossings.resize_with(rows.min(SLAB_ROWS), Vec::new);
        let mut slab_start = 0;
        while slab_start < rows {
            let slab_end = slab_start.saturating_add(SLAB_ROWS).min(rows);
            if slab_start != 0 { for found in &mut crossings { found.clear(); } }
            for contour in contours {
                for index in 0..contour.len() {
                    let ((x0, y0), (x1, y1)) = (contour[index], contour[(index + 1) % contour.len()]);
                    if y0 == y1 { continue; }
                    let (upper, lower, winding) = if y0 < y1 { (y0, y1, 1) } else { (y1, y0, -1) };
                    let row_of = |y: f64| ((y - top as f64) * SUBROWS as f64 - 0.5).ceil().clamp(0.0, rows as f64) as usize;
                    let start = row_of(upper).max(slab_start);
                    let end = row_of(lower).min(slab_end);
                    for row in start..end {
                        let found = &mut crossings[row - slab_start];
                        let y = top as f64 + (row as f64 + 0.5) / SUBROWS as f64;
                        found.try_reserve(1).map_err(|_| PageRasterError::Capacity)?;
                        found.push((x0 + (y - y0) / (y1 - y0) * (x1 - x0) - left as f64, winding));
                    }
                }
            }
            for row in slab_start..slab_end {
                let found = &mut crossings[row - slab_start];
                found.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
                let line = &mut values[row / SUBROWS * width..][..width];
                let mut winding = 0;
                for pair in found.windows(2) {
                    winding += pair[0].1;
                    if if even_odd { winding % 2 == 0 } else { winding == 0 } { continue; }
                    let (from, to) = (pair[0].0.clamp(0.0, width as f64), pair[1].0.clamp(0.0, width as f64));
                    for (column, covered) in line.iter_mut().enumerate().take(to.ceil() as usize).skip(from.floor() as usize) {
                        *covered += (to.min(column as f64 + 1.0) - from.max(column as f64)).max(0.0) / SUBROWS as f64;
                    }
                }
            }
            slab_start = slab_end;
        }
