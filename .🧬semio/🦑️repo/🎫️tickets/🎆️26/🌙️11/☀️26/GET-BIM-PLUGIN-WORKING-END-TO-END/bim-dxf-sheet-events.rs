        let strokes = self.strokes.entry(viewport.viewport.clone()).or_default();
        let pending = &mut self.pending_stroke;
        let mut emit = |event: underlays::ReplayEvent<'_>| match event {
            underlays::ReplayEvent::Begin { style, text, closed, .. } => {
                let paint = underlays::paint(styles.get(style as usize), reference.underlay.opacity, scale, text);
                *pending = Some(PendingStroke { points: underlays::ReadyPoints(Vec::new()), low: [f64::INFINITY; 2], high: [f64::NEG_INFINITY; 2], closed, colour: paint.colour, dashed: !paint.dashes.is_empty(), discarding: false });
            }
            underlays::ReplayEvent::Point(point) => {
                let stroke = pending.as_mut().expect("path starts before its points");
                stroke.low = [stroke.low[0].min(point[0]), stroke.low[1].min(point[1])];
                stroke.high = [stroke.high[0].max(point[0]), stroke.high[1].max(point[1])];
                let (x, y) = underlays::on_paper(&reference.placement, point, &map);
                stroke.points.0.push([x, y]);
            }
            underlays::ReplayEvent::End => {
                let mut stroke = pending.take().expect("path starts before it ends");
                if reach.meets_bounds(stroke.low, stroke.high) {
                    strokes.push(VectorStroke { points: stroke.points.0, closed: stroke.closed, colour: stroke.colour, dashed: stroke.dashed });
                } else {
                    stroke.discarding = true;
                    *pending = Some(stroke);
                }
            }
            underlays::ReplayEvent::Stroke(line) => {
                if !reach.meets(line.points) { return; }
                let paint = underlays::paint(styles.get(line.style as usize), reference.underlay.opacity, scale, line.text);
                let points = line.points.iter().map(|point| {
                    let (x, y) = underlays::on_paper(&reference.placement, *point, &map);
                    [x, y]
                }).collect();
                strokes.push(VectorStroke { points, closed: line.closed, colour: paint.colour, dashed: !paint.dashes.is_empty() });
            }
        };
