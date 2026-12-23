//! 🧲️ Free placement of the DAG model: the nearest position where a node overlaps no other, and the column pass that keeps an automatic layout free of overlaps. See [`super`].

use super::*;

/// 📏️ Least distance between two placed nodes.
pub const DAG_PLACEMENT_GAP: f64 = ui_styling::metrics::dag::PLACEMENT_GAP;

fn collides(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)) -> bool {
    (a.0 - b.0).abs() < (a.2 + b.2) * 0.5 + DAG_PLACEMENT_GAP - 1e-6 && (a.1 - b.1).abs() < (a.3 + b.3) * 0.5 + DAG_PLACEMENT_GAP - 1e-6
}

/// 📍️ The centre nearest to `(x, y)` at which a `width` by `height` node keeps [`DAG_PLACEMENT_GAP`] to every obstacle of `(x, y, width, height)`.
pub fn dag_nearest_free_position(obstacles: &[(f64, f64, f64, f64)], x: f64, y: f64, width: f64, height: f64) -> (f64, f64) {
    let free = |cx: f64, cy: f64| obstacles.iter().all(|other| !collides((cx, cy, width, height), *other));
    if free(x, y) {
        return (x, y);
    }
    let mut reach = width.max(height) + DAG_PLACEMENT_GAP;
    loop {
        let near: Vec<(f64, f64, f64, f64)> = obstacles.iter().copied().filter(|o| (o.0 - x).abs() <= reach + (o.2 + width) * 0.5 && (o.1 - y).abs() <= reach + (o.3 + height) * 0.5).collect();
        let mut xs = vec![x];
        let mut ys = vec![y];
        for o in &near {
            let dx = (o.2 + width) * 0.5 + DAG_PLACEMENT_GAP;
            let dy = (o.3 + height) * 0.5 + DAG_PLACEMENT_GAP;
            xs.extend([o.0 - dx, o.0 + dx]);
            ys.extend([o.1 - dy, o.1 + dy]);
        }
        xs.sort_by(|a, b| (a - x).abs().total_cmp(&(b - x).abs()));
        ys.sort_by(|a, b| (a - y).abs().total_cmp(&(b - y).abs()));
        xs.dedup();
        ys.dedup();
        let mut best: Option<(f64, f64, f64)> = None;
        for &cx in &xs {
            let dx2 = (cx - x) * (cx - x);
            if best.is_some_and(|found| dx2 >= found.0) {
                break;
            }
            for &cy in &ys {
                let distance = dx2 + (cy - y) * (cy - y);
                if best.is_some_and(|found| distance >= found.0) {
                    break;
                }
                if free(cx, cy) {
                    best = Some((distance, cx, cy));
                    break;
                }
            }
        }
        match best {
            Some((distance, cx, cy)) if distance <= reach * reach || near.len() == obstacles.len() => return (cx, cy),
            _ => reach *= 2.0,
        }
    }
}

/// 🏛️ Spreads the columns of a layered layout by their widest node and stacks each column without overlap; the order of the columns and the order inside each column stay.
pub fn dag_spread_columns(nodes: &mut [(f64, f64, f64, f64)], column_gap: f64) {
    if nodes.is_empty() {
        return;
    }
    let middle = |nodes: &[(f64, f64, f64, f64)]| {
        let fold = |values: &mut dyn Iterator<Item = f64>| {
            let (low, high) = values.fold((f64::INFINITY, f64::NEG_INFINITY), |found, value| (found.0.min(value), found.1.max(value)));
            (low + high) * 0.5
        };
        (fold(&mut nodes.iter().map(|node| node.0)), fold(&mut nodes.iter().map(|node| node.1)))
    };
    let before = middle(nodes);
    let mut order: Vec<usize> = (0..nodes.len()).collect();
    order.sort_by(|a, b| nodes[*a].0.total_cmp(&nodes[*b].0).then(nodes[*a].1.total_cmp(&nodes[*b].1)).then(a.cmp(b)));
    let mut columns: Vec<Vec<usize>> = Vec::new();
    let mut previous = f64::NAN;
    for index in order {
        if columns.is_empty() || (nodes[index].0 - previous).abs() > 1e-6 {
            columns.push(Vec::new());
        }
        previous = nodes[index].0;
        if let Some(column) = columns.last_mut() {
            column.push(index);
        }
    }
    let mut left = nodes[columns[0][0]].0 - columns[0].iter().map(|i| nodes[*i].2).fold(0.0, f64::max) * 0.5;
    for column in &columns {
        let width = column.iter().map(|i| nodes[*i].2).fold(0.0, f64::max);
        let mut floor = f64::NEG_INFINITY;
        for &index in column {
            let height = nodes[index].3;
            let y = nodes[index].1.max(floor + height * 0.5);
            nodes[index].0 = left + width * 0.5;
            nodes[index].1 = y;
            floor = y + height * 0.5 + DAG_PLACEMENT_GAP;
        }
        left += width + column_gap.max(DAG_PLACEMENT_GAP);
    }
    let after = middle(nodes);
    for node in nodes.iter_mut() {
        node.0 += before.0 - after.0;
        node.1 += before.1 - after.1;
    }
}
