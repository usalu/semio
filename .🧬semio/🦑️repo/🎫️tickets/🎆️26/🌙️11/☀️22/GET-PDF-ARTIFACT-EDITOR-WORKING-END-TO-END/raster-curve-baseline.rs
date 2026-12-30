fn previous_flatten(contour: &mut Contour, from: Point, controls: &[Point], to: Point, place: &dyn Fn(f64, f64) -> Point) {
    let pieces = if controls.is_empty() { 1 } else { CURVE_PIECES };
    for piece in 1..=pieces {
        let t = piece as f64 / pieces as f64;
        let mut points: Vec<Point> = std::iter::once(from).chain(controls.iter().copied()).chain(std::iter::once(to)).collect();
        while points.len() > 1 {
            points = points.windows(2).map(|pair| (pair[0].0 + (pair[1].0 - pair[0].0) * t, pair[0].1 + (pair[1].1 - pair[0].1) * t)).collect();
        }
        contour.push(place(points[0].0, points[0].1));
    }
}