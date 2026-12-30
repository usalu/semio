        let mut edges = Vec::new();
        for contour in contours {
            for index in 0..contour.len() {
                let ((x0, y0), (x1, y1)) = (contour[index], contour[(index + 1) % contour.len()]);
                if y0 == y1 { continue; }
                let (upper, lower, winding) = if y0 < y1 { (y0, y1, 1) } else { (y1, y0, -1) };
                let row_of = |y: f64| ((y - top as f64) * SUBROWS as f64 - 0.5).ceil().clamp(0.0, rows as f64) as usize;
                let (start, end) = (row_of(upper), row_of(lower));
                if start >= end { continue; }
                edges.try_reserve(1).map_err(|_| PageRasterError::Capacity)?;
                edges.push(CoverageEdge { start, end, order: edges.len(), x0, y0, x1, y1, winding });
            }
        }
        edges.sort_unstable_by_key(|edge| (edge.start, edge.order));
        let mut active: Vec<usize> = Vec::new();
        let mut found: Vec<(f64, i32)> = Vec::new();
        let mut next = 0;
        for row in 0..rows {
            let start = next;
            while next < edges.len() && edges[next].start == row {
                active.try_reserve(1).map_err(|_| PageRasterError::Capacity)?;
                active.push(next);
                next += 1;
            }
            if next != start { active.sort_unstable_by_key(|&index| edges[index].order); }
            found.clear();
            found.try_reserve(active.len()).map_err(|_| PageRasterError::Capacity)?;
            let y = top as f64 + (row as f64 + 0.5) / SUBROWS as f64;
            active.retain(|&index| {
                let edge = &edges[index];
                if edge.end <= row { return false; }
                found.push((edge.x0 + (y - edge.y0) / (edge.y1 - edge.y0) * (edge.x1 - edge.x0) - left as f64, edge.winding));
                true
            });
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
