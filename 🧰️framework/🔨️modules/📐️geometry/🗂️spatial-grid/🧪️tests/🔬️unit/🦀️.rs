#[cfg(test)]
use super::*;
use crate::random::Rng;

fn scatter(count: usize, seed: u64, span: f64, reach: f64) -> Vec<Rect> {
    let mut rng = Rng::from_seed(seed);
    (0..count)
        .map(|_| {
            let (x, y) = (rng.next_f64() * span, rng.next_f64() * span);
            Rect::new(x, y, x + rng.next_f64() * reach, y + rng.next_f64() * reach)
        })
        .collect()
}

fn brute(bounds: &[Rect], window: Rect) -> Vec<u32> {
    (0..bounds.len() as u32).filter(|index| {
        let rect = bounds[*index as usize];
        rect.x0() <= window.x1() && rect.x1() >= window.x0() && rect.y0() <= window.y1() && rect.y1() >= window.y0()
    }).collect()
}

fn found(grid: &SpatialGrid, window: Rect) -> (Vec<u32>, QueryCost) {
    let mut out = Vec::new();
    let cost = grid.query(window, |index| out.push(index));
    out.sort_unstable();
    (out, cost)
}

#[test]
fn a_query_reports_exactly_the_items_a_brute_force_scan_finds_each_once() {
    for (count, span, reach, cell) in [(0, 10.0, 1.0, None), (1, 10.0, 1.0, None), (300, 50.0, 4.0, None), (300, 50.0, 4.0, Some(0.5)), (300, 50.0, 40.0, Some(2.0)), (200, 5.0, 0.0, None)] {
        let bounds = scatter(count, 7 + count as u64, span, reach);
        let grid = SpatialGrid::build(bounds.clone(), cell);
        let mut rng = Rng::from_seed(99);
        for _ in 0..200 {
            let (x, y, size) = (rng.next_f64() * span, rng.next_f64() * span, rng.next_f64() * span * 0.4);
            let window = Rect::new(x - size, y - size, x + size, y + size);
            let (items, cost) = found(&grid, window);
            assert_eq!(items, brute(&bounds, window), "count {count} cell {cell:?}");
            assert_eq!(cost.reported, items.len(), "no item is reported twice");
        }
    }
}

#[test]
fn the_cost_of_a_small_window_does_not_grow_with_the_number_of_items_far_from_it() {
    let costs: Vec<usize> = [50usize, 500, 5000].iter().map(|count| {
        let side = (*count as f64).sqrt().ceil() as usize;
        let bounds: Vec<Rect> = (0..*count).map(|index| {
            let (x, y) = ((index % side) as f64 * 3.0, (index / side) as f64 * 3.0);
            Rect::new(x, y, x + 2.0, y + 0.0)
        }).collect();
        let grid = SpatialGrid::build(bounds, Some(3.0));
        grid.query(Rect::new(1.0, 1.0, 1.1, 1.1), |_| {}).visited
    }).collect();
    assert!(costs.iter().all(|cost| *cost <= costs[0].max(4)), "{costs:?}");
}

#[test]
fn items_spanning_many_cells_are_found_by_every_window_that_overlaps_them() {
    let bounds = vec![Rect::new(-1000.0, 0.0, 1000.0, 0.0), Rect::new(5.0, 5.0, 5.5, 5.5)];
    let grid = SpatialGrid::build(bounds, Some(1.0));
    assert_eq!(found(&grid, Rect::new(900.0, -0.1, 900.1, 0.1)).0, vec![0]);
    assert_eq!(found(&grid, Rect::new(5.2, 0.0, 5.3, 6.0)).0, vec![0, 1]);
    assert_eq!(found(&grid, Rect::new(0.0, 1.0, 1.0, 2.0)).0, Vec::<u32>::new());
}

#[test]
fn a_grid_can_be_measured_and_indexed_over_budgeted_turns() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("turns.json")).unwrap();
    let rect = |value: &serde_json::Value| Rect::new(value[0].as_f64().unwrap(), value[1].as_f64().unwrap(), value[2].as_f64().unwrap(), value[3].as_f64().unwrap());
    let bounds = fixture["bounds"].as_array().unwrap().iter().map(rect).collect::<Vec<_>>();
    let budgets = fixture["budgets"].as_array().unwrap();
    for cell in [None, Some(1.0), Some(f64::NAN)] {
        let mut work = SpatialGridWork::new(bounds.clone(), cell);
        assert_eq!(work.remaining(), bounds.len() * if cell.is_some_and(f64::is_finite) { 1 } else { 2 });
        assert!(work.finish().is_none(), "a partial grid cannot be published");
        for budget in budgets.iter().cycle() {
            let budget = budget.as_u64().unwrap() as usize;
            let before = work.remaining();
            assert_eq!(work.advance(budget), budget.min(before));
            assert_eq!(work.remaining(), before.saturating_sub(budget));
            if work.remaining() == 0 { break; }
        }
        assert_eq!(work.advance(3), 0);
        let grid = work.finish().expect("complete grid");
        for window in fixture["windows"].as_array().unwrap() {
            let bounds = rect(&window["box"]);
            let expected = window["hits"].as_array().unwrap().iter().map(|id| id.as_u64().unwrap() as u32).collect::<Vec<_>>();
            assert_eq!(found(&grid, bounds).0, expected);
        }
    }
}
